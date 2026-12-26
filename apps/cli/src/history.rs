//! `tl history`: what slowed this PC down, and what was measured then. The app writes the history;
//! this command opens its file for one question and closes it at once.

mod json;
mod text;

use crate::{files, output};
use anyhow::{Context, bail};
use std::{
    process::ExitCode,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tasklumen_core::history::{
    AppUse, HistoryRead, LookBack, Metric, Resource, Series, StoredVerdict, TimeRange,
};
use tasklumen_history::{SqliteReader, StoreError};
use tasklumen_i18n::Texts;
use tasklumen_ipc::names::file;

pub(crate) struct Options {
    pub(crate) last: Last,
    /// One reading over time, instead of what was found.
    pub(crate) metric: Option<Metric>,
    pub(crate) json: bool,
}

const MINUTE: i64 = 60;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

/// How far back the question goes, with the same choices as on the page Look back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Last {
    pub(crate) name: &'static str,
    span_s: i64,
    /// The message that says how often something was found.
    title: &'static str,
    /// The time of one line for people, and of one point for a script.
    line_s: i64,
    point_s: i64,
}

impl Last {
    /// What is asked for if nobody says anything.
    pub(crate) const DAY: Self = Self::ALL[1];

    pub(crate) const ALL: [Self; 4] = [
        Self {
            name: "1h",
            span_s: HOUR,
            title: "look-title-hour",
            line_s: 5 * MINUTE,
            point_s: MINUTE,
        },
        Self {
            name: "24h",
            span_s: DAY,
            title: "look-title-day",
            line_s: HOUR,
            point_s: 5 * MINUTE,
        },
        Self {
            name: "7d",
            span_s: 7 * DAY,
            title: "look-title-week",
            line_s: 6 * HOUR,
            point_s: 30 * MINUTE,
        },
        Self {
            name: "30d",
            span_s: 30 * DAY,
            title: "look-title-month",
            line_s: DAY,
            point_s: 2 * HOUR,
        },
    ];

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|last| last.name == name)
    }
}

/// So many apps are named for each resource.
const APPS: u8 = 5;

/// What the history says about a time.
struct Past {
    last: Last,
    /// The time asked for. It ends now.
    range: TimeRange,
    utc_offset_s: i64,
    seen: LookBack,
    /// Since when there is data, in seconds since 1970, UTC.
    since: Option<i64>,
    /// The apps that used the most of the processor, and of the memory.
    processor: Vec<AppUse>,
    memory: Vec<AppUse>,
}

impl Past {
    /// `seen` is what the store says about [`last_until`].
    fn new(
        store: &impl HistoryRead,
        last: Last,
        now: i64,
        utc_offset_s: i64,
        seen: LookBack,
        since: Option<i64>,
    ) -> Self {
        let range = last_until(last, now);
        let top = |by| store.top_apps(range, by, APPS);
        Self {
            last,
            range,
            utc_offset_s,
            seen,
            since,
            processor: top(Resource::Cpu),
            memory: top(Resource::Memory),
        }
    }

    /// The findings that began in this time, the oldest first.
    fn findings(&self) -> impl Iterator<Item = &StoredVerdict> {
        let began = |verdict: &&StoredVerdict| self.range.contains(verdict.t_start);
        self.seen.verdicts.iter().filter(began)
    }
}

/// One reading over a time.
struct Reading {
    metric: Metric,
    series: Series,
    utc_offset_s: i64,
    now: i64,
    until: Option<i64>,
}

impl Reading {
    /// One value for each `step_s` seconds. They begin at whole steps of UTC, so the last one is
    /// not over yet.
    fn new(
        store: &impl HistoryRead,
        metric: Metric,
        last: Last,
        step_s: i64,
        now: i64,
        utc_offset_s: i64,
    ) -> Self {
        let end = (now.div_euclid(step_s) + 1) * step_s;
        let range = TimeRange {
            start: end - last.span_s,
            end,
        };
        let points = u32::try_from(last.span_s / step_s).unwrap_or(u32::MAX);
        let mut series = store.series(metric, range, points);
        // What comes after now is no gap.
        series.points.retain(|(time, _)| *time <= now);
        Self {
            metric,
            series,
            utc_offset_s,
            now,
            until: store.recorded_until(),
        }
    }
}

fn last_until(last: Last, now: i64) -> TimeRange {
    TimeRange {
        start: now - last.span_s,
        end: now,
    }
}

pub(crate) fn run(options: &Options) -> anyhow::Result<ExitCode> {
    let Options { last, metric, json } = *options;
    let texts = output::texts(json);
    let words = match look(last, metric, if json { last.point_s } else { last.line_s })? {
        Seen::Past(past) if json => json::past(&past, &texts)?,
        Seen::Past(past) => text::past(&past, &texts, output::width()),
        Seen::Reading(reading) if json => json::reading(&reading)?,
        Seen::Reading(reading) => text::reading(&reading, &texts),
    };
    output::print(&words).context("The answer could not be written")?;
    Ok(ExitCode::SUCCESS)
}

/// The answer for an assistant: the fields of `--json`, with long names cut, and with as few points as
/// the table for people has lines.
pub(crate) fn answer(last: Last, metric: Option<Metric>) -> anyhow::Result<String> {
    Ok(match look(last, metric, last.line_s)? {
        Seen::Past(past) => json::past(&past, &Texts::english())?,
        Seen::Reading(reading) => json::reading(&reading)?,
    })
}

enum Seen {
    Past(Past),
    Reading(Reading),
}

/// Nobody can delete the file while it is open, so it is closed before anything is written.
fn look(last: Last, metric: Option<Metric>, step_s: i64) -> anyhow::Result<Seen> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let now = now.unwrap_or(Duration::ZERO).as_secs();
    let now = i64::try_from(now).context("The clock of this PC is wrong")?;
    let utc_offset_s = tasklumen_probe::utc_offset();
    let store = open()?;
    Ok(if let Some(metric) = metric {
        Seen::Reading(Reading::new(
            &store,
            metric,
            last,
            step_s,
            now,
            utc_offset_s,
        ))
    } else {
        let seen = store.look_back(last_until(last, now));
        let since = store.recorded_since();
        Seen::Past(Past::new(&store, last, now, utc_offset_s, seen, since))
    })
}

fn open() -> anyhow::Result<SqliteReader> {
    let file =
        files::find(file::HISTORY).context("Windows did not say where programs keep their data")?;
    match SqliteReader::open(&file) {
        Err(StoreError::NoFile) => bail!(
            "There is no history on this PC. Tasklumen keeps one while it runs, unless it is turned \
             off in Settings."
        ),
        store => store.context("The history could not be read"),
    }
}

#[cfg(test)]
mod tests;

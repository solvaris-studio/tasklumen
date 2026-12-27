//! "Save a copy" (`system-surfaces.md` 2.3, `rules.md` 8): what the history keeps, as one file that
//! goes only where the user saves it. A name that ends in `.json` gets everything, for a program.
//! Any other name gets a table (CSV): one row for each minute of the last 7 days and for each 5
//! minutes before, with what was measured and what Tasklumen found then. In both, names are whole.
//!
//! Everything here only reads and writes text. The file is written by the app.

use serde_json::{Value as Json, json};
use std::{collections::BTreeMap, fmt::Write as _, path::Path};
use tasklumen_core::history::{
    AppHistory, AppTotal, Bucket, Gap, HistoryControl, LookBack, Metric, StoredVerdict, TimeRange,
};
use tasklumen_core::shown;
use tasklumen_i18n::{Texts, clock, date};

const MINUTE: i64 = 60;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;
/// So long the history keeps minutes; before that, 5 minutes.
const MINUTES_KEPT: i64 = 7 * DAY;
const FIVE_MINUTES: i64 = 5 * MINUTE;

/// What kind of file the name asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
    /// CSV, for a table.
    Table,
    /// JSON, for a program.
    Program,
}

impl Format {
    pub(crate) fn of(path: &Path) -> Self {
        let json = path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("json"));
        if json { Self::Program } else { Self::Table }
    }
}

/// Everything the history keeps.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Kept {
    /// The 5 minutes, then the minutes: each part in its own steps.
    pub(crate) parts: Vec<LookBack>,
    /// What every app used on each day, the oldest first. Days begin at midnight UTC, as the
    /// history keeps them.
    pub(crate) days: Vec<(i64, AppHistory)>,
}

impl Kept {
    /// Each finding once, the oldest first. One that crosses from one part to the next is in both.
    fn findings(&self) -> Vec<(&StoredVerdict, i64)> {
        let mut seen = BTreeMap::new();
        for part in &self.parts {
            for verdict in &part.verdicts {
                let key = (verdict.t_start, verdict.variant.short().name());
                let end = part.end_of(verdict);
                seen.entry(key)
                    .and_modify(|(_, known): &mut (&StoredVerdict, i64)| *known = (*known).max(end))
                    .or_insert((verdict, end));
            }
        }
        seen.into_values().collect()
    }

    /// Each gap once, the oldest first; the two halves of one that crosses the parts as one.
    fn gaps(&self) -> Vec<Gap> {
        let mut all: Vec<Gap> = self
            .parts
            .iter()
            .flat_map(|part| part.gaps.iter().cloned())
            .collect();
        all.sort_by_key(|gap| (gap.range.start, gap.range.end));
        let mut gaps: Vec<Gap> = Vec::with_capacity(all.len());
        for gap in all {
            match gaps.last_mut() {
                Some(last) if last.why == gap.why && gap.range.start <= last.range.end => {
                    last.range.end = last.range.end.max(gap.range.end);
                }
                _ => gaps.push(gap),
            }
        }
        gaps
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.days.is_empty() && self.parts.iter().all(|part| part.buckets.is_empty())
    }
}

/// Reads all of it. It takes a moment: never on the thread of the window. Nothing while the
/// history is off.
pub(crate) fn read(history: &dyn HistoryControl, now: i64) -> Kept {
    let state = history.state();
    if !state.keep {
        return Kept::default();
    }
    let start = now - i64::from(state.keep_days) * DAY;
    // The minutes begin where whole 5 minutes end, so that no bucket is cut.
    let minutes_from = ((now - MINUTES_KEPT).div_euclid(FIVE_MINUTES) + 1) * FIVE_MINUTES;
    let minutes_from = minutes_from.max(start);
    let mut parts = Vec::with_capacity(2);
    if start < minutes_from {
        parts.push(history.look_back(TimeRange {
            start,
            end: minutes_from,
        }));
    }
    parts.push(history.look_back(TimeRange {
        start: minutes_from,
        end: now,
    }));
    let days = (start.div_euclid(DAY)..=now.div_euclid(DAY))
        .filter_map(|day| {
            let range = TimeRange {
                start: day * DAY,
                end: (day + 1) * DAY,
            };
            let apps = history.apps(range);
            (!apps.apps.is_empty()).then_some((day * DAY, apps))
        })
        .collect();
    Kept { parts, days }
}

/// What the dialog suggests: "Tasklumen history 2026-12-19.csv".
pub(crate) fn suggested_name(now: i64, utc_offset_s: i64) -> String {
    format!("Tasklumen history {}.csv", iso_date(now, utc_offset_s))
}

fn iso_date(unix_s: i64, utc_offset_s: i64) -> String {
    let (year, month, day) = date(unix_s, utc_offset_s);
    format!("{year}-{month:02}-{day:02}")
}

/// A field of text. A table program must not take a part of it for a formula: the name of an app
/// comes from the program itself. Where the comma is the decimal mark, such a program splits at
/// semicolons and tabs, and then a cell begins after each of them.
fn field(raw: &str) -> String {
    let mut text = String::with_capacity(raw.len() + 1);
    let mut begins = true;
    for letter in raw.chars() {
        let full_width = matches!(letter, '\u{FF1D}' | '\u{FF0B}' | '\u{FF0D}' | '\u{FF20}');
        if begins && (matches!(letter, '=' | '+' | '-' | '@') || full_width) {
            text.push('\'');
        }
        // Spaces and quotes at the start of a cell are left out.
        begins = matches!(letter, ';' | '\t' | '\r' | '\n')
            || begins && (letter == '"' || letter.is_whitespace());
        text.push(letter);
    }
    if text.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text
    }
}

/// The table: a row for each bucket, the oldest first.
pub(crate) fn table(kept: &Kept, utc_offset_s: i64, texts: &Texts) -> String {
    let texts = texts.with_whole_names();
    let findings = kept.findings();
    let mut out = String::from("time,seconds since 1970 (UTC),length (s),measured (s)");
    for metric in Metric::ALL {
        let _ = write!(out, ",{} ({})", metric.name(), metric.unit());
    }
    out.push_str(",found\r\n");
    for part in &kept.parts {
        let step = i64::from(part.step_s);
        for bucket in &part.buckets {
            let _ = write!(
                out,
                "{} {},{},{},{}",
                iso_date(bucket.t, utc_offset_s),
                clock(bucket.t, utc_offset_s),
                bucket.t,
                step,
                bucket.cov_s
            );
            for metric in Metric::ALL {
                out.push(',');
                if let Some(value) = bucket.get(*metric) {
                    let _ = write!(out, "{value}");
                }
            }
            let found: Vec<String> = findings
                .iter()
                .filter(|(verdict, end)| verdict.t_start < bucket.t + step && *end > bucket.t)
                .map(|(verdict, _)| texts.short_title(verdict))
                .collect();
            let _ = write!(out, ",{}\r\n", field(&found.join(" / ")));
        }
    }
    out
}

fn readings(bucket: &Bucket) -> Json {
    let mut values = serde_json::Map::new();
    values.insert("t".into(), bucket.t.into());
    values.insert("measured_s".into(), bucket.cov_s.into());
    for (metric, value) in &bucket.values {
        values.insert(metric.name().into(), f64::from(*value).into());
    }
    Json::Object(values)
}

/// Everything, for a program. The times are seconds since 1970, UTC.
pub(crate) fn program(kept: &Kept, now: i64, utc_offset_s: i64, texts: &Texts) -> String {
    let texts = texts.with_whole_names();
    let units: serde_json::Map<String, Json> = Metric::ALL
        .iter()
        .map(|metric| (metric.name().to_owned(), metric.unit().into()))
        .collect();
    let readings: Vec<Json> = kept
        .parts
        .iter()
        .map(|part| {
            json!({
                "step_s": part.step_s,
                "buckets": part.buckets.iter().map(readings).collect::<Vec<_>>(),
            })
        })
        .collect();
    let findings: Vec<Json> = kept
        .findings()
        .into_iter()
        .map(|(verdict, end)| {
            json!({
                "start": verdict.t_start,
                "end": end,
                "rule": verdict.rule,
                "variant": verdict.variant,
                "app": verdict.app.as_ref().map(|(_, name)| texts.name(name)),
                "score": verdict.score,
                "user": verdict.user,
                "title": texts.short_title(verdict),
                "said": texts.sentence(verdict.variant, &verdict.args_with_app()).plain(),
            })
        })
        .collect();
    let gaps: Vec<Json> = kept
        .gaps()
        .iter()
        .map(|gap| {
            json!({
                "start": gap.range.start,
                "end": gap.range.end,
                "why": gap.why.name(),
            })
        })
        .collect();
    let days: Vec<Json> = kept
        .days
        .iter()
        .map(|(start, apps)| {
            // The key stays as it is, so that another program can tell two apps apart.
            let apps = apps.apps.iter().map(|app| AppTotal {
                name: texts.name(&app.name).into_owned().into(),
                publisher: app
                    .publisher
                    .as_deref()
                    .map(shown::line)
                    .filter(|name| !name.is_empty())
                    .map(|name| name.into_owned().into()),
                ..app.clone()
            });
            json!({
                "day": iso_date(*start, 0),
                "start": start,
                "apps": apps.collect::<Vec<_>>(),
            })
        })
        .collect();
    let all = json!({
        "format": "tasklumen-history",
        "version": 1,
        "saved": now,
        "utc_offset_s": utc_offset_s,
        "units": units,
        "readings": readings,
        "findings": findings,
        "gaps": gaps,
        "days": days,
    });
    serde_json::to_string_pretty(&all).unwrap_or_default()
}

#[cfg(test)]
mod tests;

//! What the page Look back shows (`system-surfaces.md` 2.2, `proof.md` 7 and 8): how close the PC
//! came to slow in each part of a time, what slowed it down then, and what Tasklumen said about the
//! finding that is chosen. All of it is made again from what the history stored, in the language of
//! today. Only whether the app of a finding still runs is known from now.

use tasklumen_core::{
    history::{
        Bucket, Choices, Erasing, GapKind, HistoryState, LookBack, StoredVerdict, TimeRange,
    },
    model::{GroupId, Snapshot},
    rules::{Args, RuleId, Thresholds},
};
use tasklumen_i18n::{Sentence, Texts, Value, clock};

const MINUTE: i64 = 60;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

/// The top of the picture: a higher strain is cut there. The line is at 1 (`proof.md` 7).
pub(crate) const TOP: f32 = 1.25;

/// From this length on, a gap is also a row of the list.
const LISTED_GAP_S: i64 = 5 * MINUTE;

/// One choice of time, with the length of one column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Range {
    pub(crate) span_s: i64,
    pub(crate) column_s: i64,
    /// The title for it.
    title: &'static str,
    /// The distance of the ticks under the picture, in the time of this PC.
    tick_s: i64,
}

pub(crate) const RANGES: [Range; 4] = [
    Range {
        span_s: HOUR,
        column_s: MINUTE,
        title: "look-title-hour",
        tick_s: 15 * MINUTE,
    },
    Range {
        span_s: DAY,
        column_s: 20 * MINUTE,
        title: "look-title-day",
        tick_s: 6 * HOUR,
    },
    Range {
        span_s: 7 * DAY,
        column_s: 2 * HOUR,
        title: "look-title-week",
        tick_s: DAY,
    },
    Range {
        span_s: 30 * DAY,
        column_s: 8 * HOUR,
        title: "look-title-month",
        tick_s: 7 * DAY,
    },
];

/// 24 hours, as the page opens.
const FIRST_RANGE: usize = 1;

impl Range {
    pub(crate) fn columns(self) -> usize {
        (self.span_s / self.column_s) as usize
    }

    /// The time of the picture, in whole columns of the time of this PC. The newest column holds
    /// the last whole minute.
    pub(crate) fn time(self, now: i64, utc_offset_s: i64) -> TimeRange {
        let local = now - MINUTE + utc_offset_s;
        let end = local.div_euclid(self.column_s) * self.column_s + self.column_s - utc_offset_s;
        TimeRange {
            start: end - self.span_s,
            end,
        }
    }
}

/// The question for the page, and what came back.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Asked {
    /// One of [`RANGES`].
    pub(crate) range: usize,
    /// A question is due, as soon as the time of the PC is known.
    pub(crate) wanted: bool,
    /// Counts the questions, so that an old answer is not taken for the newest.
    pub(crate) asked: u64,
    /// When the last question was asked, by the clock of the source.
    pub(crate) asked_at: Option<i64>,
    /// The time that the newest answer is about, and the answer. `None` until it comes.
    pub(crate) answer: Option<(TimeRange, LookBack)>,
    /// How the last deletion stood at the last question: when it is done, the page asks again.
    pub(crate) erasing: Erasing,
    /// The chosen finding, by its beginning. `None`: the newest.
    pub(crate) chosen: Option<i64>,
}

impl Default for Asked {
    fn default() -> Self {
        Self {
            range: FIRST_RANGE,
            wanted: false,
            asked: 0,
            asked_at: None,
            answer: None,
            erasing: Erasing::None,
            chosen: None,
        }
    }
}

/// One column of the picture.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Column {
    /// From 0 to 1 of the picture, whose top is [`TOP`]. `None`: nothing was measured.
    pub(crate) height: Option<f32>,
    /// At or above the line: drawn in `column`, the others in `column-2`.
    pub(crate) above: bool,
    /// The newest finding that began in it, by its beginning: a click chooses it.
    pub(crate) finding: Option<i64>,
}

/// Columns in a row without anything measured, with the words for them.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Hole {
    pub(crate) first: usize,
    pub(crate) count: usize,
    pub(crate) words: String,
    /// For the screen reader, if it is long enough to be told: "Yesterday 23:18 to Today 7:52", and
    /// why.
    pub(crate) heard: Option<(String, String)>,
}

/// A row of the list, the newest first.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Row {
    /// "Today", "Yesterday" or a date.
    Day(String),
    Finding {
        /// Its beginning, so that a click can choose it.
        at: i64,
        time: String,
        title: String,
        length: String,
        chosen: bool,
    },
    /// A quiet row: "23:18 to 7:52", "The PC was off", "8 h 34 min".
    Gap {
        times: String,
        words: String,
        length: String,
    },
}

/// What Tasklumen said about the chosen finding.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Said {
    /// "What Tasklumen said at 14:05".
    pub(crate) heading: String,
    pub(crate) sentence: Sentence,
    /// "From 14:05 to 14:08, 3 minutes."
    pub(crate) when: String,
    /// The app of the finding: a link to it if it runs, else words that say that it does not.
    pub(crate) app: Option<AppNow>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum AppNow {
    /// "Show Harbor Sync in Processes", and the app as it runs now.
    Runs(String, GroupId),
    /// "Harbor Sync is not running now."
    Gone(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Shown {
    /// Instead of everything else: the history is off, or nobody knows whether it is.
    pub(crate) off: bool,
    /// Settings can turn it on.
    pub(crate) opens_settings: bool,
    pub(crate) title: Sentence,
    /// The ranges, with their names and whether each is chosen and can be chosen.
    pub(crate) ranges: Vec<(String, bool, bool)>,
    /// Empty while the answer is on its way.
    pub(crate) columns: Vec<Column>,
    pub(crate) holes: Vec<Hole>,
    /// The column with the chosen finding.
    pub(crate) chosen_column: Option<usize>,
    /// The beginnings of the findings, the oldest first, and the chosen one: the arrow keys go from
    /// one to the next in time.
    pub(crate) findings: Vec<i64>,
    pub(crate) chosen: Option<i64>,
    /// The newest finding as one line, for the last hour on Now: its beginning, and "14:05 Disk
    /// busy: Harbor Sync, 3 minutes".
    pub(crate) newest: Option<(i64, String)>,
    /// Under the picture: the time at its start, and at its end.
    pub(crate) from: String,
    pub(crate) to: String,
    /// Ticks in between, at whole hours or days: the column at which each stands, from 0, and its
    /// words.
    pub(crate) ticks: Vec<(f32, String)>,
    pub(crate) rows: Vec<Row>,
    pub(crate) said: Option<Said>,
}

impl Shown {
    /// How often the picture goes above the line: columns side by side are one time.
    pub(crate) fn times_above(&self) -> usize {
        let runs = self.columns.chunk_by(|one, next| one.above == next.above);
        runs.filter(|run| run[0].above).count()
    }
}

fn text(texts: &Texts, id: &str, args: &[(&str, Value)]) -> String {
    texts.text(id, args).unwrap_or_else(|| id.to_owned())
}

fn number(value: i64) -> Value {
    Value::Number(value as f64)
}

/// Whether stored findings about memory, processor, disk or heat cover more than half of a bucket.
/// Then it counts as at least at the line (`proof.md` 7).
fn found(bucket: &Bucket, step_s: i64, answer: &LookBack) -> bool {
    let rules = [RuleId::R01, RuleId::R02, RuleId::R03, RuleId::R04];
    let end = bucket.t + step_s;
    let covered: i64 = answer
        .verdicts
        .iter()
        .filter(|verdict| verdict.rule.is_some_and(|rule| rules.contains(&rule)))
        .map(|verdict| {
            let from = verdict.t_start.max(bucket.t);
            let to = answer.end_of(verdict).min(end);
            (to - from).max(0)
        })
        .sum();
    covered * 2 > step_s
}

/// The words for columns without anything measured: what covers the most of them.
fn hole_words(time: TimeRange, answer: &LookBack, texts: &Texts) -> String {
    let mut best: Option<(i64, GapKind)> = None;
    for gap in &answer.gaps {
        let covered = gap.range.end.min(time.end) - gap.range.start.max(time.start);
        if covered > best.map_or(0, |(most, _)| most) {
            best = Some((covered, gap.why));
        }
    }
    let length = time.end - time.start;
    let why = best.filter(|(covered, _)| covered * 2 >= length);
    texts.gap(why.map(|(_, why)| why))
}

/// The page as it is with these settings. While they cannot be read, nobody knows whether the history
/// is off, so it says that, and Settings could change nothing.
pub(crate) fn page_with(
    asked: &Asked,
    state: &HistoryState,
    utc_offset_s: i64,
    snapshot: &Snapshot,
    texts: &Texts,
) -> Shown {
    let (keep, days) = (state.keep, state.keep_days);
    let mut shown = page(asked, keep, days, utc_offset_s, snapshot, texts);
    if state.choices == Choices::Unknown {
        shown.title = texts.marked("settings-unreadable", &Args::default());
        shown.opens_settings = false;
    }
    shown
}

/// Everything the page shows. The snapshot gives the time, how much memory there is, and which apps
/// run.
pub(crate) fn page(
    asked: &Asked,
    keep: bool,
    keep_days: u32,
    utc_offset_s: i64,
    snapshot: &Snapshot,
    texts: &Texts,
) -> Shown {
    let now = snapshot.unix_s;
    let range = RANGES[asked.range.min(RANGES.len() - 1)];
    let names = [
        text(texts, "range-hour", &[]),
        text(texts, "range-day", &[]),
        text(texts, "settings-days", &[("days", number(7))]),
        text(texts, "settings-days", &[("days", number(30))]),
    ];
    let kept_s = i64::from(keep_days) * DAY;
    let ranges = RANGES.iter().zip(names).enumerate();
    let ranges = ranges.map(|(at, (one, name))| (name, at == asked.range, one.span_s <= kept_s));
    let mut shown = Shown {
        ranges: ranges.collect(),
        ..Shown::default()
    };
    if !keep {
        shown.off = true;
        shown.opens_settings = true;
        shown.title = texts.marked("look-off", &Args::default());
        return shown;
    }
    // Until the answer for the time of now comes, the last one of the same length stays.
    let answer = asked
        .answer
        .as_ref()
        .filter(|(at, _)| at.end - at.start == range.span_s);
    let time = answer.map_or_else(|| range.time(now, utc_offset_s), |(at, _)| *at);
    let day = |unix_s: i64| (unix_s + utc_offset_s).div_euclid(DAY);
    let at = clock(time.start, utc_offset_s);
    shown.from = if (time.start + utc_offset_s).rem_euclid(DAY) == 0 {
        texts.day_and_month(time.start, utc_offset_s)
    } else if day(time.start) == day(now) {
        at
    } else if day(time.start) + 1 == day(now) {
        text(texts, "look-at-yesterday", &[("time", Value::Text(at))])
    } else {
        texts.day_and_month(time.start, utc_offset_s)
    };
    shown.to = text(texts, "now-now", &[]);
    let columns = range.columns();
    let at_column = |unix_s: i64| (unix_s - time.start) as f32 / range.column_s as f32;
    let mut tick = (time.start + utc_offset_s).div_euclid(range.tick_s) * range.tick_s;
    tick += range.tick_s - utc_offset_s;
    while tick < time.end {
        let words = if range.tick_s >= DAY {
            texts.day_and_month(tick, utc_offset_s)
        } else {
            clock(tick, utc_offset_s)
        };
        shown.ticks.push((at_column(tick), words));
        tick += range.tick_s;
    }

    let title = |count: usize| {
        let args = [("count", number(count as i64))];
        texts.marked_with(range.title, &Args::default(), &args)
    };
    let Some((_, answer)) = answer else {
        return shown;
    };

    // The picture.
    let limits = Thresholds::default();
    let step_s = i64::from(answer.step_s.max(1));
    let mut highest: Vec<Option<f32>> = vec![None; columns];
    for bucket in &answer.buckets {
        // A bucket with less than half of its time measured is a gap (`proof.md` 7).
        let measured = i64::from(bucket.cov_s) * 2 >= step_s;
        let place = (bucket.t - time.start).div_euclid(range.column_s);
        let Some(slot) = usize::try_from(place)
            .ok()
            .and_then(|at| highest.get_mut(at))
        else {
            continue;
        };
        let strain = measured
            .then(|| {
                let found = found(bucket, step_s, answer);
                limits.strain(bucket, snapshot, found)
            })
            .flatten();
        if let Some(strain) = strain {
            *slot = Some(slot.map_or(strain, |old| old.max(strain)));
        }
    }
    shown.columns = highest
        .iter()
        .map(|strain| Column {
            height: strain.map(|strain| strain.clamp(0., TOP) / TOP),
            above: strain.is_some_and(|strain| strain >= 1.),
            finding: None,
        })
        .collect();
    let mut first = 0;
    while first < columns {
        if highest[first].is_some() {
            first += 1;
            continue;
        }
        let count = highest[first..]
            .iter()
            .take_while(|one| one.is_none())
            .count();
        let start = time.start + first as i64 * range.column_s;
        let hole = TimeRange {
            start,
            end: (start + count as i64 * range.column_s).min(now),
        };
        if hole.start < hole.end {
            let words = hole_words(hole, answer, texts);
            let heard = (hole.end - hole.start >= LISTED_GAP_S).then(|| {
                let times = if range.span_s <= HOUR {
                    texts.from_to(hole.start, hole.end, utc_offset_s)
                } else {
                    let at = |time: i64| {
                        let args = [
                            ("day", Value::Text(texts.day_name(time, now, utc_offset_s))),
                            ("time", Value::Text(clock(time, utc_offset_s))),
                        ];
                        Value::Text(text(texts, "look-picture-at", &args))
                    };
                    let to = if day(hole.start) == day(hole.end) {
                        Value::Text(clock(hole.end, utc_offset_s))
                    } else {
                        at(hole.end)
                    };
                    text(
                        texts,
                        "look-gap-times",
                        &[("from", at(hole.start)), ("to", to)],
                    )
                };
                (times, words.clone())
            });
            shown.holes.push(Hole {
                first,
                count,
                words,
                heard,
            });
        }
        first += count;
    }

    // The list, the newest first: findings, and gaps of some length between them.
    let findings: Vec<&StoredVerdict> = answer
        .verdicts
        .iter()
        .filter(|verdict| verdict.t_start >= time.start && verdict.t_start < time.end)
        .collect();
    shown.title = title(findings.len());
    for verdict in &findings {
        let place = (verdict.t_start - time.start).div_euclid(range.column_s);
        if let Some(column) = usize::try_from(place)
            .ok()
            .and_then(|at| shown.columns.get_mut(at))
        {
            column.finding = Some(
                column
                    .finding
                    .map_or(verdict.t_start, |at| at.max(verdict.t_start)),
            );
        }
    }
    shown.findings = findings.iter().map(|verdict| verdict.t_start).collect();
    shown.findings.sort_unstable();
    shown.newest = findings
        .iter()
        .max_by_key(|verdict| verdict.t_start)
        .map(|verdict| {
            let length = answer.end_of(verdict) - verdict.t_start;
            let args = [
                ("time", Value::Text(clock(verdict.t_start, utc_offset_s))),
                ("title", Value::Text(texts.short_title(verdict))),
                ("length", Value::Text(texts.long_length(length))),
            ];
            (verdict.t_start, text(texts, "now-hour-event", &args))
        });
    let chosen = asked
        .chosen
        .and_then(|at| findings.iter().find(|verdict| verdict.t_start == at))
        .or(findings.last())
        .copied();
    enum Entry<'a> {
        Finding(&'a StoredVerdict),
        Gap(TimeRange, GapKind),
    }
    let gaps = answer.gaps.iter().filter(|gap| {
        gap.range.end - gap.range.start >= LISTED_GAP_S && gap.range.start >= time.start
    });
    let mut entries: Vec<(i64, Entry<'_>)> = findings
        .iter()
        .map(|verdict| (verdict.t_start, Entry::Finding(verdict)))
        .chain(gaps.map(|gap| (gap.range.start, Entry::Gap(gap.range, gap.why))))
        .collect();
    entries.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    let mut last_day = None;
    for (at, entry) in entries {
        let day = (at + utc_offset_s).div_euclid(DAY);
        if last_day != Some(day) {
            last_day = Some(day);
            shown
                .rows
                .push(Row::Day(texts.day_name(at, now, utc_offset_s)));
        }
        shown.rows.push(match entry {
            Entry::Finding(verdict) => Row::Finding {
                at,
                time: clock(at, utc_offset_s),
                title: texts.short_title(verdict),
                length: texts.short_length(answer.end_of(verdict) - at),
                chosen: chosen.is_some_and(|chosen| std::ptr::eq(chosen, verdict)),
            },
            Entry::Gap(gap, why) => Row::Gap {
                times: texts.from_to(gap.start, gap.end, utc_offset_s),
                words: texts.gap(Some(why)),
                length: texts.short_length(gap.end - gap.start),
            },
        });
    }

    // What was said about the chosen one.
    if let Some(verdict) = chosen {
        shown.chosen = Some(verdict.t_start);
        let place = (verdict.t_start - time.start).div_euclid(range.column_s);
        shown.chosen_column = usize::try_from(place).ok().filter(|at| *at < columns);
        let start = clock(verdict.t_start, utc_offset_s);
        let end = answer.end_of(verdict);
        let when = [
            ("from", Value::Text(start.clone())),
            ("to", Value::Text(clock(end, utc_offset_s))),
            (
                "length",
                Value::Text(texts.long_length(end - verdict.t_start)),
            ),
        ];
        let app = verdict.app.as_ref().map(|(key, name)| {
            let groups = snapshot.apps.get();
            let runs = groups.and_then(|groups| groups.iter().find(|group| group.key == *key));
            let args = [("app", Value::Text(texts.name(name).into_owned()))];
            if let Some(group) = runs {
                AppNow::Runs(text(texts, "look-show-app", &args), group.id)
            } else {
                AppNow::Gone(text(texts, "look-app-gone", &args))
            }
        });
        shown.said = Some(Said {
            heading: text(texts, "look-said", &[("time", Value::Text(start))]),
            sentence: texts.sentence(verdict.variant, &verdict.args_with_app()),
            when: text(texts, "look-when", &when),
            app,
        });
    }
    shown
}

#[cfg(test)]
mod tests;

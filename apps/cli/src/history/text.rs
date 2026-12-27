//! The answer for people.

use super::{Past, Reading};
use crate::output::{clean, table, wrap};
use tasklumen_core::history::{AppUse, GapKind, Metric};
use tasklumen_core::rules::Args;
use tasklumen_i18n::{Texts, Value, clock};

/// From this length on, a time without data has a line.
const LISTED_GAP_S: i64 = 5 * super::MINUTE;
/// The recording is as good as now: the app writes at least every five minutes.
const FRESH_S: i64 = 10 * super::MINUTE;
/// A value that nobody measured. It is never 0.
const MISSING: &str = "\u{2014}";

/// What was found, what used the most, and up to when anything is known.
pub(super) fn past(past: &Past, texts: &Texts, width: usize) -> String {
    let mut text = String::new();
    let mut add = |words: &str| {
        for line in wrap(&clean(words), width, 0) {
            text.push_str(&line);
            text.push('\n');
        }
    };
    let now = past.range.end;
    let offset = past.utc_offset_s;
    let at = |id, time: i64| {
        let args = [
            ("time", Value::Text(clock(time, offset))),
            ("day", Value::Text(texts.day_name(time, now, offset))),
        ];
        known(texts, id, &args)
    };
    let until = past.seen.until;
    let Some(until) = until.filter(|_| !is_empty(past)) else {
        add(&known(texts, "past-nothing", &[]));
        if let Some(until) = until {
            add(&at("past-until", until));
        }
        return text;
    };
    let count = [("count", Value::Number(past.findings().count() as f64))];
    let title = texts.marked_with(past.last.title, &Args::default(), &count);
    add(&title.plain());

    let mut lines: Vec<(i64, [String; 3])> = past
        .findings()
        .map(|verdict| {
            let (start, end) = (verdict.t_start, past.seen.end_of(verdict));
            let length = texts.short_length(end - start);
            (
                start,
                [clock(start, offset), length, texts.short_title(verdict)],
            )
        })
        .collect();
    let gaps = past.seen.gaps.iter().filter(|gap| {
        let length = gap.range.end - gap.range.start;
        length >= LISTED_GAP_S && past.range.contains(gap.range.start)
    });
    lines.extend(gaps.map(|gap| {
        let (start, end) = (gap.range.start, gap.range.end);
        let why: Option<GapKind> = Some(gap.why);
        (
            start,
            [
                texts.from_to(start, end, offset),
                texts.short_length(end - start),
                texts.gap(why),
            ],
        )
    }));
    lines.sort_by_key(|(start, _)| *start);
    text.push_str(&by_day(&lines, now, offset, texts));

    let units = texts.units();
    // Who used 0% has not used the most.
    let share = |app: &AppUse| (app.mean >= 0.005).then(|| units.share(app.mean));
    let bytes = |app: &AppUse| Some(units.bytes(app.mean.max(0.) as u64));
    text.push_str(&apps(
        texts,
        &known(texts, "past-processor", &[]),
        &past.processor,
        share,
    ));
    text.push_str(&apps(
        texts,
        &known(texts, "past-memory", &[]),
        &past.memory,
        bytes,
    ));

    let mut notes = Vec::new();
    if let Some(since) = past.since.filter(|since| *since > past.range.start) {
        notes.push(at("past-since", since));
    }
    if now - until > FRESH_S {
        notes.push(at("past-until", until));
    }
    if !notes.is_empty() {
        text.push('\n');
    }
    for note in notes {
        text.push_str(&note);
        text.push('\n');
    }
    text
}

fn is_empty(past: &Past) -> bool {
    past.seen.buckets.is_empty() && past.findings().next().is_none()
}

/// One value after the other.
pub(super) fn reading(reading: &Reading, texts: &Texts) -> String {
    if reading
        .series
        .points
        .iter()
        .all(|(_, value)| value.is_none())
    {
        return format!("{}\n", known(texts, "past-nothing", &[]));
    }
    let points = reading.series.points.iter();
    let lines: Vec<_> = points
        .map(|(time, value)| {
            let value = value.map_or_else(
                || MISSING.to_owned(),
                |value| amount(reading.metric, value, texts),
            );
            (*time, [clock(*time, reading.utc_offset_s), value])
        })
        .collect();
    let text = by_day(&lines, reading.now, reading.utc_offset_s, texts);
    text.trim_start_matches('\n').to_owned()
}

/// A value with its unit, as the window writes it.
fn amount(metric: Metric, value: f32, texts: &Texts) -> String {
    let units = texts.units();
    match metric {
        Metric::MemAvailable | Metric::Commit | Metric::GpuMemory => {
            units.bytes(value.max(0.) as u64)
        }
        Metric::DiskRead | Metric::DiskWrite => units.speed(value),
        // The speed of a network is in bits.
        Metric::NetReceive | Metric::NetSend => units.bits(value * 8.),
        Metric::DiskLatency => units.latency(value),
        Metric::DiskStrain => format!("{value:.2}"),
        Metric::Cpu
        | Metric::CpuLow
        | Metric::CpuLimit
        | Metric::Paging
        | Metric::DiskBusy
        | Metric::Gpu
        | Metric::Resent => units.share(value),
    }
}

/// The lines below the name of their day. The columns line up over all days.
fn by_day<const N: usize>(
    lines: &[(i64, [String; N])],
    now: i64,
    utc_offset_s: i64,
    texts: &Texts,
) -> String {
    let rows: Vec<Vec<String>> = lines
        .iter()
        .map(|(_, cells)| cells.iter().map(|cell| clean(cell)).collect())
        .collect();
    let aligned = table(&rows);
    let mut text = String::new();
    let mut last_day = None;
    for ((time, _), line) in lines.iter().zip(aligned.lines()) {
        let day = (time + utc_offset_s).div_euclid(super::DAY);
        if last_day != Some(day) {
            last_day = Some(day);
            text.push_str(&format!("\n{}\n", texts.day_name(*time, now, utc_offset_s)));
        }
        text.push_str(&format!("  {line}\n"));
    }
    text
}

/// The apps below a title, or nothing if there is none.
fn apps(
    texts: &Texts,
    title: &str,
    apps: &[AppUse],
    amount: impl Fn(&AppUse) -> Option<String>,
) -> String {
    let rows: Vec<Vec<String>> = apps
        .iter()
        .filter_map(|app| {
            Some(vec![
                format!("  {}", amount(app)?),
                texts.name(&app.name).into_owned(),
            ])
        })
        .collect();
    if rows.is_empty() {
        return String::new();
    }
    format!("\n{title}\n{}", table(&rows))
}

fn known(texts: &Texts, id: &str, args: &[(&str, Value)]) -> String {
    texts.text(id, args).unwrap_or_else(|| id.to_owned())
}

//! The answer for scripts. A new version may add fields. It never changes one without a new number
//! in `format`. Every time is in seconds since 1970, UTC.

use super::{Past, Reading};
use crate::output::clean;
use serde::Serialize;
use serde_json::{Value as Json, json};
use tasklumen_core::history::AppUse;
use tasklumen_i18n::Texts;

const FORMAT: u32 = 1;

/// What was found. The findings and the gaps have the same fields as in the copy that Settings
/// saves.
pub(super) fn past(past: &Past, texts: &Texts) -> serde_json::Result<String> {
    let findings: Vec<Json> = past
        .findings()
        .map(|verdict| {
            let said = texts.sentence(verdict.variant, &verdict.args_with_app());
            json!({
                "start": verdict.t_start,
                "end": past.seen.end_of(verdict),
                "rule": verdict.rule,
                "variant": verdict.variant,
                "app": verdict.app.as_ref().map(|(_, name)| texts.name(name)),
                "score": verdict.score,
                "user": verdict.user,
                "title": clean(&texts.short_title(verdict)),
                "said": clean(&said.plain()),
            })
        })
        .collect();
    let gaps: Vec<Json> = past
        .seen
        .gaps
        .iter()
        .map(|gap| {
            json!({
                "start": gap.range.start,
                "end": gap.range.end,
                "why": gap.why.name(),
            })
        })
        .collect();
    print(&json!({
        "format": FORMAT,
        "version": env!("CARGO_PKG_VERSION"),
        "start": past.range.start,
        "end": past.range.end,
        "recorded_since": past.since,
        "recorded_until": past.seen.until,
        "findings": findings,
        "gaps": gaps,
        "most_processor": apps(&past.processor, texts),
        "most_memory": apps(&past.memory, texts),
    }))
}

/// Shares are from 0 to 1, and memory is in bytes: the mean over the time that was measured.
fn apps(apps: &[AppUse], texts: &Texts) -> Vec<Json> {
    let apps = apps
        .iter()
        .map(|app| json!({ "name": texts.name(&app.name), "kind": app.kind, "mean": app.mean }));
    apps.collect()
}

/// One reading. A point without a value was not measured.
pub(super) fn reading(reading: &Reading) -> serde_json::Result<String> {
    print(&json!({
        "format": FORMAT,
        "version": env!("CARGO_PKG_VERSION"),
        "metric": reading.metric.name(),
        "unit": reading.metric.unit(),
        "recorded_until": reading.until,
        "step_s": reading.series.step_s,
        "points": reading
            .series
            .points
            .iter()
            .map(|(time, value)| json!({ "start": time, "value": value }))
            .collect::<Vec<_>>(),
    }))
}

fn print(answer: &impl Serialize) -> serde_json::Result<String> {
    let mut json = serde_json::to_string_pretty(answer)?;
    json.push('\n');
    Ok(json)
}

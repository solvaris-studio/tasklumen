//! `tl why --from`: what the rules of today say about a recording, and when.

use super::{Answer, By, text::sure};
use crate::output::{clean, wrap};
use anyhow::{Context, bail};
use std::{fs, path::Path, time::Duration};
use tasklumen_core::{
    model::{Mono, Recording, RecordingHeader},
    rules::{Arg, ArgName, Engine, Frame, Thresholds, Verdict, VerdictState},
};
use tasklumen_i18n::Texts;

/// A recording, played from its beginning to its end.
#[derive(Debug)]
pub(super) struct Played {
    pub(super) header: RecordingHeader,
    /// From the first snapshot to the last one.
    pub(super) seconds: u64,
    /// Each time when something else was said.
    pub(super) moments: Vec<Moment>,
    /// The first time when Tasklumen said something else while it was recorded.
    pub(super) then: Option<Moment>,
}

#[derive(Debug)]
pub(super) struct Moment {
    /// Seconds after the first snapshot.
    pub(super) at: u64,
    pub(super) answer: Answer,
}

impl Moment {
    fn new(at: u64, verdict: Verdict) -> Self {
        let by = By::Recording;
        Self {
            at,
            answer: Answer { verdict, by },
        }
    }
}

pub(super) fn read(file: &Path) -> anyhow::Result<Played> {
    let bytes = fs::read(file).context("The recording could not be opened")?;
    let recording = Recording::parse(&bytes).context("This is no recording of Tasklumen")?;
    let Some(played) = play(recording) else {
        bail!("Nothing was measured in this recording");
    };
    Ok(played)
}

/// `None`: there is no snapshot in it.
pub(super) fn play(recording: Recording) -> Option<Played> {
    let Recording { header, snapshots } = recording;
    let begins = snapshots.first()?.at;
    let seconds = |at: Mono| Duration::as_secs(&at.since(begins));
    let mut engine = Engine::new(Thresholds::default());
    let mut moments: Vec<Moment> = Vec::new();
    let mut then = None;
    for snapshot in &snapshots {
        let at = seconds(snapshot.at);
        let now = engine.tick(&Frame::from(snapshot));
        if let Some(before) = snapshot.verdict.as_deref()
            && then.is_none()
            && is_another_answer(before, &now)
        {
            then = Some(Moment::new(at, before.clone()));
        }
        let last = moments.last().map(|moment| &moment.answer.verdict);
        if last.is_none_or(|last| is_news(last, &now)) {
            moments.push(Moment::new(at, now));
        }
    }
    Some(Played {
        header,
        seconds: seconds(snapshots.last()?.at),
        moments,
        then,
    })
}

/// Numbers change all the time. This is about another sentence or another app.
fn is_another_sentence(one: &Verdict, other: &Verdict) -> bool {
    let app = |verdict: &Verdict| match verdict.args().get(ArgName::App) {
        Some(Arg::App { key, .. }) => Some(key.clone()),
        _ => None,
    };
    one.variant() != other.variant() || app(one) != app(other)
}

fn is_news(last: &Verdict, now: &Verdict) -> bool {
    let also = |verdict: &Verdict| -> Vec<_> {
        let findings = verdict.also.iter();
        findings.map(|finding| finding.variant).collect()
    };
    is_another_sentence(last, now)
        || (last.early, last.ended) != (now.early, now.ended)
        || also(last) != also(now)
}

/// The Tasklumen that was running had measured before the recording began, so it did not have to
/// check first.
fn is_another_answer(before: &Verdict, now: &Verdict) -> bool {
    let is_open = |verdict: &Verdict| verdict.state == VerdictState::Checking;
    !is_open(before) && !is_open(now) && is_another_sentence(before, now)
}

/// For people. The times stand in a column of their own.
pub(super) fn text(played: &Played, texts: &Texts, width: usize) -> String {
    const COLUMN: usize = 8;
    let mut text = String::new();
    let mut add = |begin: &str, words: &str| {
        let lines = wrap(&clean(words), width.saturating_sub(COLUMN), 0);
        for (place, line) in lines.iter().enumerate() {
            let begin = if place == 0 { begin } else { "" };
            text.push_str(format!("{begin:<COLUMN$}{line}").trim_end());
            text.push('\n');
        }
    };
    for (place, moment) in played.moments.iter().enumerate() {
        if place > 0 {
            add("", "");
        }
        let verdict = &moment.answer.verdict;
        let sentence = texts.sentence(verdict.variant(), &verdict.args());
        let mut begin = format!("{:>4} s", moment.at);
        for part in sentence.parts() {
            add(&begin, &part);
            begin.clear();
        }
        for finding in &verdict.also {
            let sentence = texts.sentence(finding.variant, &finding.args);
            add("", &format!("- {}", sentence.plain()));
        }
        if let Some(sure) = sure(&moment.answer, texts) {
            add("", &sure);
        }
    }

    let header = &played.header;
    let memory = header.ram.value().map(|bytes| texts.units().bytes(*bytes));
    let pc = format!(
        "{} seconds on a PC with Windows build {}, {} logical processors and {} of memory.",
        played.seconds,
        header.os_build,
        header.logical,
        memory.as_deref().unwrap_or("an unknown amount")
    );
    let then = played.then.as_ref().map(|moment| {
        let verdict = &moment.answer.verdict;
        let sentence = texts.sentence(verdict.variant(), &verdict.args());
        format!(
            "While it was recorded, Tasklumen said something else at {} s: {}",
            moment.at,
            sentence.plain()
        )
    });
    let mut whole = wrap(&pc, width, 0).join("\n");
    whole.push_str("\n\n");
    whole.push_str(&text);
    if let Some(then) = then {
        whole.push('\n');
        whole.push_str(&wrap(&clean(&then), width, 0).join("\n"));
        whole.push('\n');
    }
    whole
}

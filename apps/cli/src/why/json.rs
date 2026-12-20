//! The answer for scripts. A new version may add fields. It never changes one without a new number
//! in `format`.

use super::{Answer, By, text};
use crate::output::clean;
use serde::Serialize;
use std::collections::BTreeMap;
use tasklumen_core::rules::{
    ActionId, Arg, Args, Basis, Confidence, Evidence, Finding, Unsure, VerdictState,
};
use tasklumen_i18n::Texts;

const FORMAT: u32 = 1;

pub(super) fn of(answer: &Answer, texts: &Texts) -> serde_json::Result<String> {
    let mut json = serde_json::to_string_pretty(&Whole::new(answer, texts))?;
    json.push('\n');
    Ok(json)
}

#[derive(Serialize)]
struct Whole {
    format: u32,
    /// The version of Tasklumen.
    version: &'static str,
    /// `app` or `command`.
    measured_by: &'static str,
    /// `calm`, `finding`, `unsure` or `checking`.
    state: &'static str,
    /// Only with `unsure`: `missing`, `busy` or `normal`.
    #[serde(skip_serializing_if = "Option::is_none")]
    unsure: Option<&'static str>,
    /// The finding has not been there for long enough to be sure.
    early: bool,
    /// The finding has just gone.
    ended: bool,
    /// For how long. `None`: Windows reported it, or nothing is wrong.
    measured_s: Option<u32>,
    sentence: Message,
    reason: Option<Message>,
    how_sure: Option<String>,
    /// What was found. `sentence` is about it.
    headline: Option<Found>,
    /// Less important findings, each with a sentence of its own.
    also: Vec<Found>,
    /// The readings that a rule wanted and did not get.
    missing: Vec<&'static str>,
}

/// A text, and what it is made of.
#[derive(Serialize)]
struct Message {
    /// It stays the same in every language.
    name: &'static str,
    text: String,
    values: BTreeMap<&'static str, Amount>,
}

#[derive(Serialize)]
struct Found {
    /// Such as `R01`.
    rule: &'static str,
    #[serde(flatten)]
    message: Option<Message>,
    /// `high` or `medium`.
    confidence: &'static str,
    /// The button that the app shows beside the sentence.
    #[serde(skip_serializing_if = "Option::is_none")]
    action: Option<&'static str>,
    evidence: Vec<Row>,
}

#[derive(Serialize)]
struct Amount {
    text: String,
    /// There is none for a name.
    #[serde(flatten)]
    number: Option<Number>,
}

#[derive(Serialize)]
struct Number {
    number: Digits,
    unit: &'static str,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Digits {
    Whole(u64),
    Part(f32),
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Row {
    Limit {
        /// Such as `disk[].active`.
        reading: &'static str,
        value: Amount,
        limit: Amount,
        held_s: u32,
    },
    App {
        name: String,
        value: Amount,
    },
    Process {
        name: String,
        pid: u32,
    },
}

impl Whole {
    fn new(answer: &Answer, texts: &Texts) -> Self {
        let verdict = &answer.verdict;
        let variant = verdict.variant();
        let args = verdict.args();
        let (state, unsure) = match verdict.state {
            VerdictState::Checking => ("checking", None),
            VerdictState::Calm => ("calm", None),
            VerdictState::Finding => ("finding", None),
            VerdictState::NotSure(Unsure::Blind) => ("unsure", Some("missing")),
            VerdictState::NotSure(Unsure::Busy) => ("unsure", Some("busy")),
            VerdictState::NotSure(Unsure::Normal) => ("unsure", Some("normal")),
        };
        Self {
            format: FORMAT,
            version: env!("CARGO_PKG_VERSION"),
            measured_by: match answer.by {
                By::App => "app",
                By::Here { .. } => "command",
            },
            state,
            unsure,
            early: verdict.early,
            ended: verdict.ended,
            measured_s: match (verdict.basis, answer.by) {
                (Some(Basis::Measured { s, .. }), _) => Some(s),
                (None, By::Here { seconds }) => Some(seconds),
                (Some(Basis::Reported) | None, _) => None,
            },
            sentence: Message::new(variant.name(), &args, texts),
            reason: verdict
                .proof
                .as_ref()
                .map(|proof| Message::new(proof.reason.name(), &proof.args, texts)),
            how_sure: text::sure(answer, texts),
            headline: verdict
                .headline
                .as_ref()
                .map(|finding| Found::new(finding, None, texts)),
            also: verdict
                .also
                .iter()
                .map(|finding| {
                    let message = Message::new(finding.variant.name(), &finding.args, texts);
                    Found::new(finding, Some(message), texts)
                })
                .collect(),
            missing: verdict.missing.iter().map(|signal| signal.name()).collect(),
        }
    }
}

impl Message {
    fn new(name: &'static str, args: &Args, texts: &Texts) -> Self {
        Self {
            name,
            text: clean(&texts.marked(name, args).plain()),
            values: args
                .iter()
                .map(|(name, arg)| (name.name(), Amount::new(arg, texts)))
                .collect(),
        }
    }
}

impl Found {
    fn new(finding: &Finding, message: Option<Message>, texts: &Texts) -> Self {
        Self {
            rule: finding.rule.name(),
            message,
            confidence: match finding.confidence {
                Confidence::High => "high",
                Confidence::Medium => "medium",
            },
            action: finding.action.map(ActionId::label),
            evidence: finding
                .evidence
                .iter()
                .map(|evidence| Row::new(evidence, texts))
                .collect(),
        }
    }
}

impl Amount {
    fn new(arg: &Arg, texts: &Texts) -> Self {
        let number = match *arg {
            Arg::App { .. } | Arg::Drive(_) => None,
            Arg::Bytes(bytes) => Some((Digits::Whole(bytes), "bytes")),
            Arg::Speed(speed) => Some((Digits::Part(speed), "bytes/s")),
            Arg::Bits(bits) => Some((Digits::Part(bits), "bits/s")),
            // From 0 to 1.
            Arg::Share(share) => Some((Digits::Part(share.get()), "share")),
            Arg::Latency(ms) => Some((Digits::Part(ms), "ms")),
            Arg::Count(count) => Some((Digits::Whole(count.into()), "count")),
            Arg::Minutes(minutes) => Some((Digits::Whole(minutes.into()), "minutes")),
            Arg::Hours(hours) => Some((Digits::Whole(hours.into()), "hours")),
            Arg::Seconds(seconds) => Some((Digits::Whole(seconds.into()), "seconds")),
        };
        Self {
            text: clean(&texts.arg(arg)),
            number: number.map(|(number, unit)| Number { number, unit }),
        }
    }
}

impl Row {
    fn new(evidence: &Evidence, texts: &Texts) -> Self {
        match evidence {
            Evidence::Limit {
                signal,
                value,
                limit,
                held_s,
            } => Self::Limit {
                reading: signal.name(),
                value: Amount::new(value, texts),
                limit: Amount::new(limit, texts),
                held_s: *held_s,
            },
            Evidence::App { title, value, .. } => Self::App {
                name: clean(&texts.title(title)),
                value: Amount::new(value, texts),
            },
            Evidence::Process { id, name } => Self::Process {
                name: clean(name),
                pid: id.pid,
            },
        }
    }
}

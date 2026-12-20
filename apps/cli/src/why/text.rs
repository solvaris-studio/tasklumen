//! The answer for people.

use super::{Answer, By};
use crate::output::{clean, table, wrap};
use tasklumen_core::rules::{Basis, Evidence, Finding, VerdictState};
use tasklumen_i18n::{Texts, Value};

/// Everything that is printed, with lines of at most `width` columns.
pub(super) fn of(answer: &Answer, texts: &Texts, width: usize, details: bool) -> String {
    let verdict = &answer.verdict;
    let mut text = String::new();
    let mut add = |words: &str, indent| {
        for line in wrap(&clean(words), width, indent) {
            text.push_str(&line);
            text.push('\n');
        }
    };
    let sentence = texts.sentence(verdict.variant(), &verdict.args());
    for part in sentence.parts() {
        add(&part, 0);
    }

    let reason = verdict.proof.as_ref();
    let reason = reason.map(|proof| texts.marked(proof.reason.name(), &proof.args).plain());
    let below: Vec<String> = reason.into_iter().chain(sure(answer, texts)).collect();
    if !below.is_empty() {
        add("", 0);
    }
    for line in &below {
        add(line, 0);
    }

    if !verdict.also.is_empty() {
        // The sentence "Good to know:" already leads to them.
        if verdict.state != VerdictState::Calm {
            add("", 0);
            add(&texts.text("also", &[]).unwrap_or_default(), 0);
        }
        for finding in &verdict.also {
            let sentence = texts.sentence(finding.variant, &finding.args);
            add(&format!("- {}", sentence.plain()), 2);
        }
    }

    if details {
        let findings = verdict.headline.iter().chain(&verdict.also);
        text.push_str(&measured(findings, texts));
    }
    text
}

/// How sure the rules are, or why they are not yet.
pub(super) fn sure(answer: &Answer, texts: &Texts) -> Option<String> {
    let number = |n: u32| Value::Number(f64::from(n));
    let verdict = &answer.verdict;
    match (verdict.state, answer.by) {
        (VerdictState::Checking, _) | (VerdictState::Calm, By::App) => None,
        // So short a look says less than that of the app, and so the answer says how short it was.
        (VerdictState::Calm, By::Here { seconds }) => {
            let basis = Basis::Measured {
                s: seconds,
                of: None,
            };
            texts.sure(Some(basis), None)
        }
        (VerdictState::Finding, by) if verdict.early => match (by, verdict.basis) {
            (By::Here { .. }, Some(Basis::Measured { s, .. })) => {
                texts.text("sure-early-once", &[("count", number(s))])
            }
            (By::App, Some(Basis::Measured { s, of: Some(of) })) => texts.text(
                "sure-early",
                &[("count", number(s.min(of))), ("needed", number(of))],
            ),
            _ => texts.text("label-early", &[]),
        },
        (VerdictState::Finding, _) if verdict.ended => texts.text("label-ended", &[]),
        (VerdictState::Finding, _) => {
            let confidence = verdict.headline.as_ref().map(|finding| finding.confidence);
            texts.sure(verdict.basis, confidence)
        }
        (VerdictState::NotSure(_), _) => texts.sure(verdict.basis, None),
    }
}

/// The table of what was measured, or nothing if there is no finding.
fn measured<'a>(findings: impl Iterator<Item = &'a Finding>, texts: &Texts) -> String {
    let rows: Vec<_> = findings
        .flat_map(|finding| &finding.evidence)
        .map(|evidence| match evidence {
            Evidence::Limit {
                signal,
                value,
                limit,
                held_s,
            } => vec![
                signal.name().to_owned(),
                clean(&texts.arg(value)),
                clean(&texts.arg(limit)),
                format!("{held_s} s"),
            ],
            Evidence::App { title, value, .. } => {
                vec![clean(&texts.title(title)), clean(&texts.arg(value))]
            }
            Evidence::Process { id, name } => vec![format!("{} (PID {})", clean(name), id.pid)],
        })
        .collect();
    if rows.is_empty() {
        return String::new();
    }
    let head = [
        "evidence-reading",
        "evidence-value",
        "evidence-limit",
        "evidence-held",
    ];
    let head = head.map(|id| texts.text(id, &[]).unwrap_or_default());
    let mut all = vec![head.to_vec()];
    all.extend(rows);
    format!("\n{}", table(&all))
}

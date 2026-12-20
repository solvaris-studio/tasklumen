//! `tl why`: the sentence of Tasklumen, without its window.

mod json;
mod measure;
mod text;

use crate::output;
use anyhow::{Context, bail};
use std::process::ExitCode;
use tasklumen_core::rules::{Verdict, VerdictState};
use tasklumen_i18n::Texts;
use tasklumen_ipc::names::object;

pub(crate) struct Options {
    pub(crate) json: bool,
    /// Also the table of what was measured.
    pub(crate) details: bool,
}

/// What the rules say, and who measured it.
#[derive(Debug, PartialEq)]
struct Answer {
    verdict: Verdict,
    by: By,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum By {
    /// The Tasklumen that is running. It has measured since it was started, and it goes on.
    App,
    /// This command, for so many seconds. Nobody goes on after it.
    Here { seconds: u32 },
}

pub(crate) fn run(options: &Options) -> anyhow::Result<ExitCode> {
    let answer = match measure::ask_the_app(object::INSTANCE) {
        Some(answer) => answer,
        None => measure::here().context("This PC could not be measured")?,
    };
    let texts = Texts::english();
    let is_open = answer.verdict.state == VerdictState::Checking;
    let words = if options.json {
        json::of(&answer, &texts)?
    } else if is_open {
        bail!("There is no answer yet. Please try again in a moment.");
    } else {
        text::of(&answer, &texts, output::width(), options.details)
    };
    output::print(&words).context("The answer could not be written")?;
    Ok(if is_open {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}

#[cfg(test)]
mod tests;

//! `tl why`: the sentence of Tasklumen, without its window.

mod json;
mod measure;
mod play;
mod text;

use crate::output;
use anyhow::{Context, bail};
use std::{path::PathBuf, process::ExitCode};
use tasklumen_core::rules::{Verdict, VerdictState};
use tasklumen_i18n::Texts;
use tasklumen_ipc::names::object;

pub(crate) struct Options {
    pub(crate) json: bool,
    /// Also the table of what was measured.
    pub(crate) details: bool,
    /// A recording of `tl record` instead of this PC.
    pub(crate) from: Option<PathBuf>,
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
    /// The rules of this command, about a PC that is not here.
    Recording,
}

pub(crate) fn run(options: &Options) -> anyhow::Result<ExitCode> {
    let texts = output::texts(options.json);
    if let Some(file) = &options.from {
        let played = play::read(file)?;
        let words = if options.json {
            json::of_recording(&played, &texts)?
        } else {
            play::text(&played, &texts, output::width())
        };
        output::print(&words).context("The answer could not be written")?;
        return Ok(ExitCode::SUCCESS);
    }
    let answer = ask()?;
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

/// The answer for an assistant: the fields of `--json`, with long names cut.
pub(crate) fn answer() -> anyhow::Result<String> {
    Ok(json::of(&ask()?, &Texts::english())?)
}

fn ask() -> anyhow::Result<Answer> {
    match measure::ask_the_app(object::INSTANCE) {
        Some(answer) => Ok(answer),
        None => measure::here().context("This PC could not be measured"),
    }
}

#[cfg(test)]
mod tests;

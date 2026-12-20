//! `tl mcp`: answers the questions of an AI assistant, in the words of the Model Context Protocol.
//!
//! The program of the assistant starts this command and writes one question on each line of its
//! input. The answers are those of `tl why`, `tl ps` and `tl history`. Nothing here changes
//! anything or opens a network connection, and the user allows it first, with a switch in Settings.

mod allowed;
mod protocol;
mod tools;

use crate::output;
use anyhow::{Context, bail};
use protocol::Server;
use serde_json::Value;
use std::{
    collections::HashSet,
    io::{self, BufRead, IsTerminal, Read as _},
    process::ExitCode,
    sync::{Arc, Mutex, PoisonError, mpsc},
    thread,
    time::Duration,
};

/// A longer line is no question that this program knows.
const LONGEST: u64 = 1024 * 1024;
/// So many questions can wait. They are answered one after the other.
const WAITING: usize = 64;
/// After the last question, what can be answered at once still is. A measurement is given up:
/// the program that asked has gone, or is about to end this one.
const LAST: Duration = Duration::from_secs(2);

pub(crate) fn run() -> anyhow::Result<ExitCode> {
    if io::stdin().is_terminal() {
        bail!(
            "An AI assistant starts this command itself. Add it there as a local MCP server, with \
             this program as the command and \"mcp\" as its argument."
        );
    }
    let open = Open::default();
    let (ask, questions) = mpsc::sync_channel::<Option<Value>>(WAITING);
    let (ends, ended) = mpsc::channel::<()>();
    let answers = {
        let open = open.clone();
        move || {
            let _ends = ends;
            let mut server = Server::new(tools::call);
            for question in questions {
                let id = question.as_ref().and_then(id_of);
                if id.as_ref().is_some_and(|id| !open.has(id)) {
                    continue;
                }
                let answer = server.answer(question.as_ref());
                // It may have been given up while this PC was measured.
                if id.is_some_and(|id| !open.close(&id)) {
                    continue;
                }
                let written = answer.map_or(Ok(()), |answer| output::print(&format!("{answer}\n")));
                if written.is_err() {
                    return;
                }
            }
        }
    };
    thread::Builder::new()
        .name("answers".into())
        .spawn(answers)
        .context("Windows did not let this program begin")?;
    let mut input = io::stdin().lock();
    while let Some(line) = next_line(&mut input).context("The questions could not be read")? {
        let question = serde_json::from_slice::<Value>(&line).ok();
        if let Some(question) = &question {
            if let Some(id) = protocol::given_up(question) {
                open.close(&id.to_string());
                continue;
            }
            if let Some(id) = id_of(question) {
                open.open(id);
            }
        }
        if ask.send(question).is_err() {
            break;
        }
    }
    drop(ask);
    let _ = ended.recv_timeout(LAST);
    Ok(ExitCode::SUCCESS)
}

fn id_of(question: &Value) -> Option<String> {
    question.get("id").map(Value::to_string)
}

/// The questions that still wait for their answer.
#[derive(Clone, Default)]
struct Open(Arc<Mutex<HashSet<String>>>);

impl Open {
    fn with<T>(&self, what: impl FnOnce(&mut HashSet<String>) -> T) -> T {
        what(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn open(&self, id: String) {
        self.with(|all| all.insert(id));
    }

    fn has(&self, id: &str) -> bool {
        self.with(|all| all.contains(id))
    }

    /// Returns whether it was open.
    fn close(&self, id: &str) -> bool {
        self.with(|all| all.remove(id))
    }
}

/// The next line that is not empty. One that is too long comes as a piece, which nobody can read.
fn next_line(input: &mut impl BufRead) -> io::Result<Option<Vec<u8>>> {
    loop {
        let mut line = Vec::new();
        if input.by_ref().take(LONGEST).read_until(b'\n', &mut line)? == 0 {
            return Ok(None);
        }
        if line.len() as u64 == LONGEST && !line.ends_with(b"\n") {
            let mut rest = Vec::new();
            while input.by_ref().take(LONGEST).read_until(b'\n', &mut rest)? > 0
                && !rest.ends_with(b"\n")
            {
                rest.clear();
            }
        }
        if !line.trim_ascii().is_empty() {
            return Ok(Some(line));
        }
    }
}

#[cfg(test)]
mod tests;

//! `tl record`: a few minutes of measurements as text, without anything private, so that somebody
//! else can play them again and see what the rules say.

use crate::measure;
use anyhow::{Context, bail};
use std::{
    io::{self, ErrorKind, IsTerminal, Write},
    process::ExitCode,
    thread,
    time::{Duration, Instant},
};
use tasklumen_core::{
    model::{ProbeSource, Snapshot, Statics},
    replay::Recorder,
};

pub(crate) struct Options {
    pub(crate) length: Duration,
}

/// Between two looks for a new snapshot. There is about one in a second.
const PAUSE: Duration = Duration::from_millis(100);

pub(crate) fn run(options: &Options) -> anyhow::Result<ExitCode> {
    if io::stdout().is_terminal() {
        bail!(
            "A recording is a lot of text that only programs read. Send it to a file, for \
             example:\n\n    tl record > recording.jsonl"
        );
    }
    let seconds = options.length.as_secs();
    measure::tell(&format!(
        "This takes {seconds} seconds. Use the PC as you did when it was slow."
    ));
    let probe =
        measure::start(measure::what_the_rules_need()).context("This PC could not be measured")?;
    let begin = Instant::now();
    let mut recording = Writer::new(io::stdout().lock());
    while begin.elapsed() < options.length && !recording.is_full() {
        thread::sleep(PAUSE);
        let Some(snapshot) = probe.latest() else {
            continue;
        };
        match recording.add(&probe.statics(), &snapshot) {
            // Whoever reads it has seen enough.
            Err(error) if error.kind() == ErrorKind::BrokenPipe => return Ok(ExitCode::SUCCESS),
            result => result.context("The recording could not be written")?,
        }
    }
    if recording.last.is_none() {
        bail!("This PC could not be measured");
    }
    measure::tell(
        "Done. Apps are called App-A, App-B and so on, except the parts of Windows; titles, paths, \
         users and addresses are left out. Nothing has been sent.",
    );
    Ok(ExitCode::SUCCESS)
}

/// Writes each snapshot as soon as it is there. If somebody stops the command, what is written
/// until then can be played.
struct Writer<W> {
    output: W,
    recorder: Recorder,
    /// The number of the newest snapshot that is written.
    last: Option<u64>,
}

impl<W: Write> Writer<W> {
    fn new(output: W) -> Self {
        Self {
            output,
            recorder: Recorder::default(),
            last: None,
        }
    }

    /// Does nothing if this one is written already.
    fn add(&mut self, statics: &Statics, snapshot: &Snapshot) -> io::Result<()> {
        if self.last.is_some_and(|last| snapshot.seq <= last) {
            return Ok(());
        }
        let mut lines = String::new();
        if self.last.is_none() {
            lines.push_str(&Recorder::header(statics, snapshot).to_line()?);
            lines.push('\n');
        }
        lines.push_str(&self.recorder.anonymous(snapshot).to_line()?);
        lines.push('\n');
        self.last = Some(snapshot.seq);
        self.output.write_all(lines.as_bytes())?;
        self.output.flush()
    }

    fn is_full(&self) -> bool {
        self.recorder.is_full()
    }
}

#[cfg(test)]
mod tests;

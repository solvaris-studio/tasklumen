//! Measuring in this program, when no running Tasklumen can be asked.

use std::{
    io::{self, IsTerminal, stderr},
    process,
};
use tasklumen_core::{
    history::{HistorySink, UserMark},
    model::{Consumer, Demand, Mono, ProbeSource as _, SignalSet, Speed},
    rules::{Frame, RuleId, Thresholds, Verdict, needs},
};
use tasklumen_probe::{LiveProbe, ProbeOptions, StartInfo};

/// Everything that one of the rules looks at.
pub(crate) fn what_the_rules_need() -> Demand {
    let rules = RuleId::ALL.iter().map(|rule| needs(*rule));
    Demand {
        signals: rules.fold(SignalSet::EMPTY, SignalSet::union),
        ..Demand::none()
    }
}

/// Begins to read what is asked for. It writes nothing.
pub(crate) fn start(demand: Demand) -> io::Result<LiveProbe> {
    let probe = LiveProbe::start(ProbeOptions {
        thresholds: Thresholds::default(),
        history: Box::new(NoHistory),
        speed: Speed::Normal,
        on_session_end: Box::new(|| process::exit(1)),
        on_sleep: Box::new(|| {}),
    })?;
    probe.set_demand(Consumer::Cli, demand);
    // Nobody waits for a first frame, and without a folder nothing is written.
    probe.settled(StartInfo::default());
    Ok(probe)
}

/// Tells somebody who waits in front of a console why. A script gets only the answer.
pub(crate) fn tell(why: &str) {
    if stderr().is_terminal() {
        eprintln!("{why}\n");
    }
}

/// Only the app keeps a history.
struct NoHistory;

impl HistorySink for NoHistory {
    fn push(&mut self, _: &Frame<'_>, _: &Verdict) {}

    fn user_marked(&mut self, _: Mono, _: UserMark) {}
}

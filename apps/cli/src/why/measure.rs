//! Where the answer comes from: the running Tasklumen, or a measurement of its own.

use super::{Answer, By};
use std::io::{IsTerminal, stderr};
use std::time::{Duration, Instant};
use std::{process, thread};
use tasklumen_core::history::{HistorySink, UserMark};
use tasklumen_core::model::{Consumer, Demand, Mono, ProbeSource, SignalSet, Speed};
use tasklumen_core::rules::{Frame, RuleId, Thresholds, Verdict, VerdictState, needs};
use tasklumen_ipc::instance::{AppReply, AppRequest};
use tasklumen_ipc::version::AppVersion;
use tasklumen_ipc::win::instance::{Found, find_at};
use tasklumen_probe::{LiveProbe, ProbeOptions, StartInfo};

/// The app answers at once. If it does not, it hangs.
const ANSWER: Duration = Duration::from_secs(2);
/// Before this, the rules never say that everything is normal.
const SHORTEST: Duration = Duration::from_secs(10);
/// After this, the rules always have an answer.
const LONGEST: Duration = Duration::from_secs(20);
/// Between two looks at what the rules say.
const PAUSE: Duration = Duration::from_millis(250);

/// `None`: no Tasklumen is running, it is another version, or it does not answer.
pub(super) fn ask_the_app(name: &str) -> Option<Answer> {
    let Ok(Found::Running(app)) = find_at(name) else {
        return None;
    };
    // Nobody else could read what another version says.
    if AppVersion::this().ok()? != app.info.version {
        return None;
    }
    let begin = Instant::now();
    let mut told = false;
    loop {
        let Ok(AppReply::Why(answer)) = app.ask(&AppRequest::Why, ANSWER) else {
            return None;
        };
        let verdict = answer.open()?;
        if verdict.state == VerdictState::Checking && begin.elapsed() < LONGEST {
            if !told {
                tell("Tasklumen has only just started, so this takes a moment.");
                told = true;
            }
            thread::sleep(PAUSE);
            continue;
        }
        return Some(Answer {
            verdict,
            by: By::App,
        });
    }
}

/// Tells somebody who waits in front of a console why. A script gets only the answer.
fn tell(why: &str) {
    if stderr().is_terminal() {
        eprintln!("{why}\n");
    }
}

/// Measures in this process, with the same rules. It writes nothing.
pub(super) fn here() -> std::io::Result<Answer> {
    tell("Tasklumen is not running, so this takes 10 to 20 seconds.");
    let probe = LiveProbe::start(ProbeOptions {
        thresholds: Thresholds::default(),
        history: Box::new(NoHistory),
        speed: Speed::Normal,
        on_session_end: Box::new(|| process::exit(1)),
        on_sleep: Box::new(|| {}),
    })?;
    let rules = RuleId::ALL.iter().map(|rule| needs(*rule));
    probe.set_demand(
        Consumer::Cli,
        Demand {
            signals: rules.fold(SignalSet::EMPTY, SignalSet::union),
            ..Demand::none()
        },
    );
    // Nobody waits for a first frame, and without a folder nothing is written.
    probe.settled(StartInfo::default());
    let begin = Instant::now();
    loop {
        thread::sleep(PAUSE);
        let time = begin.elapsed();
        let newest = probe.latest().and_then(|now| now.verdict.clone());
        let verdict = newest.map_or_else(Verdict::checking, |verdict| Verdict::clone(&verdict));
        if is_over(&verdict, time) {
            return Ok(Answer {
                verdict,
                by: By::Here {
                    seconds: u32::try_from(time.as_secs()).unwrap_or(u32::MAX),
                },
            });
        }
    }
}

/// Whether this is the answer. A few seconds more make an early finding a sure one, and one that has
/// just ended becomes another one, or none.
pub(super) fn is_over(verdict: &Verdict, time: Duration) -> bool {
    let is_open = verdict.state == VerdictState::Checking || verdict.early || verdict.ended;
    time >= LONGEST || (time >= SHORTEST && !is_open)
}

/// Only the app keeps a history.
struct NoHistory;

impl HistorySink for NoHistory {
    fn push(&mut self, _: &Frame<'_>, _: &Verdict) {}

    fn user_marked(&mut self, _: Mono, _: UserMark) {}
}

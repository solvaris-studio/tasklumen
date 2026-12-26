//! Reports about crashes, only with the consent of the user (`PRIVACY.md`, `contracts.md` 9).
//!
//! When Tasklumen ends through a panic or a crash, a small file stays on this PC ([`record`]). The
//! next start looks for it once real data is on the screen, on a thread of its own. Then the setting
//! counts: "never" deletes it, "ask each time" shows it and waits for the answer, "always" sends it.
//! What is sent is the text that was shown, and never something that was read again. While the
//! settings cannot be read, nobody knows the choice: nothing is asked, sent, written or deleted.
//!
//! While [`SERVER`] is `None` nothing of all this happens: nothing is written, asked or sent. A crash
//! that something holds ends the program after a time in any case.

mod record;

use crate::{files, settings};
use parking_lot::Mutex;
use std::{sync::Arc, thread};
use tasklumen_core::model::Statics;
use tasklumen_ui::{CrashChoice, CrashReports, CrashReportsControl, Sending};
use tasklumen_update::{
    report::{Arch, Program, Report, SERVER, Version, Windows},
    win::{FetchError, report},
};

/// Where the reports go. `None`: there is no server yet.
fn server() -> Option<String> {
    #[cfg(feature = "fault-switches")]
    if let Some(server) = crate::faults::reports() {
        return Some(server);
    }
    SERVER.map(str::to_owned)
}

/// Whether this version knows a server for reports.
pub(crate) fn has_server() -> bool {
    server().is_some()
}

/// From now on a crash leaves a record. Only for the one Tasklumen of the user, on the thread of
/// the windows.
pub(crate) fn watch(pc: &Statics) {
    if !has_server() {
        return;
    }
    let (Some(version), Some(arch)) = (Version::this(), Arch::this()) else {
        return;
    };
    record::watch(Program {
        version,
        arch,
        windows: Windows {
            build: pc.os_build,
            revision: pc.os_revision,
        },
    });
}

/// The control that Settings and the question use.
#[derive(Debug)]
pub(crate) struct Control {
    shared: Arc<Shared>,
}

#[derive(Debug, Default)]
struct Shared {
    state: Mutex<CrashReports>,
    subscribers: Mutex<Vec<async_channel::Sender<()>>>,
    /// The report of an earlier start, until it was sent or deleted.
    report: Mutex<Option<Report>>,
    /// One step at a time.
    working: Mutex<()>,
}

impl Shared {
    fn change(&self, change: impl FnOnce(&mut CrashReports)) {
        let changed = {
            let mut state = self.state.lock();
            let before = state.clone();
            change(&mut state);
            *state != before
        };
        if changed {
            // A window that has closed does not wait any more.
            let mut subscribers = self.subscribers.lock();
            subscribers.retain(|wake| !wake.is_closed());
            for wake in subscribers.iter() {
                let _ = wake.try_send(());
            }
        }
    }
}

impl Default for Control {
    fn default() -> Self {
        let shared = Shared::default();
        shared.state.lock().has_server = has_server();
        Self {
            shared: Arc::new(shared),
        }
    }
}

impl Control {
    /// Limits the time of a crash, also without a server, and looks for the record of an earlier start.
    /// Once the start is settled.
    pub(crate) fn settled(&self) {
        record::end_in_time();
        #[cfg(feature = "fault-switches")]
        if !has_server() {
            crate::faults::crash_after_start();
        }
        self.work(|pc, shared| {
            settings::load();
            record::prepare();
            *shared.report.lock() = pc.read();
            step(pc, shared, None);
            #[cfg(feature = "fault-switches")]
            crate::faults::crash_after_start();
        });
    }

    /// A window shows real data. Windows has loaded what it draws with.
    pub(crate) fn window_opened(&self) {
        if has_server() {
            record::look();
        }
    }

    /// On a thread of its own. Without a server there is nothing to do.
    fn work(&self, work: impl FnOnce(&ThisPc, &Shared) + Send + 'static) {
        let Some(server) = server() else {
            return;
        };
        let shared = self.shared.clone();
        let spawned = thread::Builder::new()
            .name("crash-reports".into())
            .spawn(move || {
                let _one = shared.working.lock();
                work(&ThisPc { server }, &shared);
            });
        if let Err(error) = spawned {
            eprintln!("The thread for crash reports could not start: {error}");
        }
    }
}

impl CrashReportsControl for Control {
    fn now(&self) -> CrashReports {
        self.shared.state.lock().clone()
    }

    fn subscribe(&self) -> async_channel::Receiver<()> {
        let (wake, receiver) = async_channel::bounded(1);
        self.shared.subscribers.lock().push(wake);
        receiver
    }

    fn choose(&self, choice: CrashChoice) {
        // Before the settings are read there is nothing to change.
        if settings::change(|settings| settings.crash_reports.choose(choice)) {
            record::want(choice != CrashChoice::Never);
            self.shared.change(|now| {
                now.choice = choice;
                now.sending = None;
            });
            self.work(|pc, shared| step(pc, shared, None));
        }
    }

    fn answer(&self, send: bool) {
        self.shared.change(|now| now.question = None);
        self.work(move |pc, shared| step(pc, shared, Some(send)));
    }
}

/// Does with the report what the setting and the answer of the user say. `answer`: whether to send
/// the report that the question has shown.
fn step(pc: &impl Pc, shared: &Shared, answer: Option<bool>) {
    let Some(choice) = pc.choice() else {
        pc.want_next(false);
        return;
    };
    pc.want_next(choice != CrashChoice::Never);
    shared.change(|now| now.choice = choice);
    let Some(report) = shared.report.lock().clone() else {
        return;
    };
    let send = match (choice, answer) {
        (CrashChoice::Never, _) | (_, Some(false)) => false,
        (CrashChoice::Always, _) | (CrashChoice::Ask, Some(true)) => true,
        (CrashChoice::Ask, None) => {
            shared.change(|now| now.question = Some(report.to_string()));
            return;
        }
    };
    shared.change(|now| {
        now.question = None;
        now.sending = send.then_some(Sending::Now);
    });
    let sending = send.then(|| match pc.send(&report) {
        Ok(()) => Sending::Sent,
        Err(error) => {
            eprintln!("The report about the last crash was not sent: {error}");
            if is_refused(error) {
                Sending::Refused
            } else {
                Sending::Failed
            }
        }
    });
    if sending != Some(Sending::Failed) {
        *shared.report.lock() = None;
        pc.delete();
    }
    shared.change(|now| now.sending = sending);
}

/// Whether the server will never take this report. 407 comes from a proxy, so the report never got to
/// the server. After 408 and 429 the server takes it at another time.
fn is_refused(error: FetchError) -> bool {
    matches!(error, FetchError::Server(400..=499))
        && !matches!(error, FetchError::Server(407 | 408 | 429))
}

/// What the steps need of the PC. The tests have one of their own.
trait Pc {
    /// What the user has chosen. `None`: the settings cannot be read.
    fn choice(&self) -> Option<CrashChoice>;
    /// Whether the next crash leaves a record.
    fn want_next(&self, wanted: bool);
    fn read(&self) -> Option<Report>;
    fn delete(&self);
    fn send(&self, report: &Report) -> Result<(), FetchError>;
}

struct ThisPc {
    server: String,
}

impl Pc for ThisPc {
    fn choice(&self) -> Option<CrashChoice> {
        settings::are_read().then(|| settings::current().crash_reports.choice())
    }

    fn want_next(&self, wanted: bool) {
        record::want(wanted);
    }

    fn read(&self) -> Option<Report> {
        record::read(&files::folder()?)
    }

    fn delete(&self) {
        if let Some(folder) = files::folder() {
            record::delete(&folder);
        }
    }

    fn send(&self, report: &Report) -> Result<(), FetchError> {
        report::send(&self.server, report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    const REPORT: &str = r#"{"format":1,"version":"0.1.0","arch":"x64","windows":"26100.4652","file":"crates/ui/src/now.rs","line":412}"#;

    struct Fake {
        choice: Cell<Option<CrashChoice>>,
        answers: Result<(), FetchError>,
        sent: RefCell<Vec<String>>,
        deleted: Cell<usize>,
        wants: Cell<Option<bool>>,
    }

    impl Fake {
        fn with(choice: CrashChoice, answers: Result<(), FetchError>) -> Self {
            Self {
                choice: Cell::new(Some(choice)),
                answers,
                sent: RefCell::default(),
                deleted: Cell::new(0),
                wants: Cell::new(None),
            }
        }
    }

    impl Pc for Fake {
        fn choice(&self) -> Option<CrashChoice> {
            self.choice.get()
        }

        fn want_next(&self, wanted: bool) {
            self.wants.set(Some(wanted));
        }

        fn read(&self) -> Option<Report> {
            Report::parse(REPORT)
        }

        fn delete(&self) {
            self.deleted.set(self.deleted.get() + 1);
        }

        fn send(&self, report: &Report) -> Result<(), FetchError> {
            self.sent.borrow_mut().push(report.to_string());
            self.answers
        }
    }

    /// As after the start, with the report of the last crash.
    fn started(pc: &Fake) -> Shared {
        let shared = Shared::default();
        shared.state.lock().has_server = true;
        *shared.report.lock() = pc.read();
        step(pc, &shared, None);
        shared
    }

    fn now(shared: &Shared) -> CrashReports {
        shared.state.lock().clone()
    }

    #[test]
    fn never_deletes_the_record_and_sends_nothing() {
        let pc = Fake::with(CrashChoice::Never, Ok(()));
        let shared = started(&pc);
        assert_eq!(now(&shared).question, None);
        assert_eq!(now(&shared).sending, None);
        assert_eq!((pc.deleted.get(), pc.wants.get()), (1, Some(false)));
        // Whatever a window says now, there is nothing left to send.
        step(&pc, &shared, Some(true));
        assert!(pc.sent.borrow().is_empty());
    }

    #[test]
    fn while_the_choice_is_not_known_nothing_is_asked_sent_or_deleted() {
        let pc = Fake::with(CrashChoice::Always, Ok(()));
        pc.choice.set(None);
        let shared = started(&pc);
        assert_eq!(now(&shared).question, None);
        step(&pc, &shared, Some(true));
        assert!(pc.sent.borrow().is_empty());
        assert_eq!((pc.deleted.get(), pc.wants.get()), (0, Some(false)));
    }

    #[test]
    fn ask_sends_only_after_the_answer_and_exactly_what_it_showed() {
        let pc = Fake::with(CrashChoice::Ask, Ok(()));
        let shared = started(&pc);
        assert_eq!(now(&shared).question.as_deref(), Some(REPORT));
        assert!(pc.sent.borrow().is_empty());
        assert_eq!((pc.deleted.get(), pc.wants.get()), (0, Some(true)));

        step(&pc, &shared, Some(true));
        assert_eq!(*pc.sent.borrow(), [REPORT]);
        assert_eq!(now(&shared).question, None);
        assert_eq!(now(&shared).sending, Some(Sending::Sent));
        assert_eq!(pc.deleted.get(), 1);
        // Once is enough.
        step(&pc, &shared, Some(true));
        assert_eq!(pc.sent.borrow().len(), 1);
    }

    #[test]
    fn no_deletes_the_record() {
        for choice in [CrashChoice::Ask, CrashChoice::Always] {
            let pc = Fake::with(CrashChoice::Ask, Ok(()));
            let shared = started(&pc);
            // Also if the setting has changed in another window meanwhile.
            pc.choice.set(Some(choice));
            step(&pc, &shared, Some(false));
            assert!(pc.sent.borrow().is_empty());
            assert_eq!(pc.deleted.get(), 1);
            assert_eq!(now(&shared).question, None);
            assert_eq!(now(&shared).sending, None);
        }
    }

    #[test]
    fn always_sends_without_a_question() {
        let pc = Fake::with(CrashChoice::Always, Ok(()));
        let shared = started(&pc);
        assert_eq!(*pc.sent.borrow(), [REPORT]);
        assert_eq!(now(&shared).question, None);
        assert_eq!(now(&shared).sending, Some(Sending::Sent));
        assert_eq!(pc.deleted.get(), 1);
    }

    #[test]
    fn a_report_that_did_not_arrive_stays_for_the_next_start() {
        for error in [
            FetchError::Server(500),
            FetchError::Server(503),
            FetchError::Server(429),
            FetchError::Server(408),
            FetchError::Server(407),
            FetchError::Server(302),
            FetchError::Cancelled,
        ] {
            let pc = Fake::with(CrashChoice::Always, Err(error));
            let shared = started(&pc);
            assert_eq!(now(&shared).sending, Some(Sending::Failed), "{error}");
            assert_eq!(pc.deleted.get(), 0, "{error}");
            // "Never" deletes it at once.
            pc.choice.set(Some(CrashChoice::Never));
            step(&pc, &shared, None);
            assert_eq!(pc.deleted.get(), 1);
            assert_eq!(pc.sent.borrow().len(), 1);
        }
    }

    #[test]
    fn a_report_that_the_server_never_takes_is_not_sent_again() {
        for code in [400, 404, 413, 422] {
            let pc = Fake::with(CrashChoice::Always, Err(FetchError::Server(code)));
            let shared = started(&pc);
            assert_eq!(now(&shared).sending, Some(Sending::Refused));
            assert_eq!(pc.deleted.get(), 1);
        }
    }

    #[test]
    fn whoever_chooses_ask_later_is_asked_about_the_report_that_is_still_there() {
        let pc = Fake::with(CrashChoice::Always, Err(FetchError::Server(500)));
        let shared = started(&pc);
        pc.choice.set(Some(CrashChoice::Ask));
        step(&pc, &shared, None);
        assert_eq!(now(&shared).question.as_deref(), Some(REPORT));
    }

    /// The owner has not made a server yet. This test and `PRIVACY.md` change together with the
    /// address.
    #[test]
    fn without_a_server_the_control_does_nothing() {
        let control = Control::default();
        assert!(!control.now().has_server);
        control.settled();
        control.answer(true);
        assert_eq!(control.now(), CrashReports::default());
    }
}

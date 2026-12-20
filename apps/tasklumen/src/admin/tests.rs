use super::*;
use tasklumen_ipc::bounded::{BVec, Text};
use tasklumen_ipc::msg::{Plan, TargetResult};

/// Stands for the service and for the question of Windows, and writes down what it was asked.
#[derive(Debug)]
struct Fake {
    missing: Option<Missing>,
    /// What `connect` answers.
    connects: Result<(), fn() -> ClientError>,
    connected: bool,
    grant: GrantState,
    /// The answer to `RequestGrant`.
    grants: Result<Reply, fn() -> ClientError>,
    /// The answer of the administrator.
    approves: Option<bool>,
    /// What the service sends after the approval.
    events: VecDeque<msg::Event>,
    /// The answer to `Prepare`.
    plans: Result<Reply, fn() -> ClientError>,
    /// The answer to `Commit`.
    commits: Result<Reply, fn() -> ClientError>,
    sent: Vec<Request>,
}

const REQUEST: GrantRequestId = GrantRequestId([7; 16]);
const PLAN: PlanId = PlanId(42);

fn id(name: &str) -> EntryId {
    let mut id = [0; 16];
    for (at, byte) in name.bytes().take(16).enumerate() {
        id[at] = byte;
    }
    EntryId(id)
}

fn wire(name: &str, check: TargetCheck) -> msg::Target {
    msg::Target {
        what: TargetId::Service(id(name)),
        name: Text::new(name),
        check,
    }
}

fn plan(targets: Vec<msg::Target>) -> Reply {
    Reply::Plan(Plan {
        id: PLAN,
        targets: BVec::first_of(targets),
        expires_s: 60,
    })
}

fn done(names: &[(&str, msg::Outcome)]) -> Reply {
    let results = names.iter().map(|(name, outcome)| TargetResult {
        what: TargetId::Service(id(name)),
        outcome: *outcome,
    });
    Reply::Done {
        results: BVec::first_of(results),
    }
}

impl Default for Fake {
    fn default() -> Self {
        let dependents = TargetCheck::Warn(msg::Warning::HasDependents);
        Self {
            missing: None,
            connects: Ok(()),
            connected: false,
            grant: GrantState::None,
            grants: Ok(Reply::GrantPending {
                request: REQUEST,
                expires_s: 120,
            }),
            approves: Some(true),
            events: VecDeque::from([msg::Event::GrantChanged(GrantState::Active)]),
            plans: Ok(plan(vec![
                wire("Fax", TargetCheck::Ok),
                wire("Print Spooler", dependents),
            ])),
            commits: Ok(done(&[
                ("Fax", msg::Outcome::Done),
                ("Print Spooler", msg::Outcome::Done),
            ])),
            sent: Vec::new(),
        }
    }
}

impl Link for Fake {
    fn missing(&mut self) -> Option<Missing> {
        self.missing
    }

    fn connect(&mut self) -> Result<(), ClientError> {
        self.connects.map_err(|error| error())?;
        self.connected = true;
        Ok(())
    }

    fn is_connected(&self) -> bool {
        self.connected
    }

    fn grant(&self) -> GrantState {
        self.grant
    }

    fn request(&mut self, request: &Request, _: Duration) -> Result<Reply, ClientError> {
        assert!(self.connected, "{request:?} without a connection");
        self.sent.push(request.clone());
        let answer = |answer: &Result<Reply, fn() -> ClientError>| match answer {
            Ok(reply) => Ok(reply.clone()),
            Err(error) => Err(error()),
        };
        match request {
            Request::RequestGrant => {
                let reply = answer(&self.grants);
                match &reply {
                    Ok(Reply::GrantPending { .. }) => self.grant = GrantState::Pending,
                    Ok(Reply::Grant(state)) => self.grant = *state,
                    _ => {}
                }
                reply
            }
            Request::DropGrant => {
                self.grant = GrantState::None;
                Ok(Reply::Ok)
            }
            Request::Prepare { .. } => answer(&self.plans),
            Request::Commit { .. } => answer(&self.commits),
            Request::Cancel { .. } => Ok(Reply::Ok),
            other => panic!("not expected: {other:?}"),
        }
    }

    fn event(&mut self, _: Duration) -> Result<Option<msg::Event>, ClientError> {
        let event = self.events.pop_front();
        if let Some(msg::Event::GrantChanged(state)) = event {
            self.grant = state;
        }
        Ok(event)
    }

    fn wait(&mut self) -> Result<Option<msg::Event>, ClientError> {
        self.event(Duration::ZERO)
    }

    fn approve(&mut self, request: GrantRequestId) -> Option<bool> {
        assert_eq!(request, REQUEST);
        self.approves
    }

    fn close(&mut self) {
        self.connected = false;
        self.grant = GrantState::None;
    }

    fn id(&self, of: Of<'_>) -> Option<EntryId> {
        match of {
            Of::Service(name) | Of::Startup(_, name) => Some(id(name)),
        }
    }
}

fn worker(fake: Fake) -> Worker<Fake> {
    let mut worker = Worker::new(fake, Arc::new(Shared::default()));
    worker.patience = Duration::ZERO;
    worker
}

fn ask(op: ServiceOp) -> Ask {
    Ask::Service {
        key: "Print Spooler".into(),
        name: "Print Spooler".into(),
        op,
    }
}

fn now(worker: &Worker<Fake>) -> Admin {
    worker.shared.now.lock().clone()
}

fn kinds(worker: &Worker<Fake>) -> Vec<&'static str> {
    let kind = |request: &Request| match request {
        Request::RequestGrant => "grant",
        Request::DropGrant => "drop",
        Request::Prepare { .. } => "prepare",
        Request::Commit { .. } => "commit",
        Request::Cancel { .. } => "cancel",
        _ => "other",
    };
    worker.link.sent.iter().map(kind).collect()
}

fn failed(worker: &Worker<Fake>) -> Option<Failure> {
    match now(worker).work {
        Work::Failed { why, .. } => Some(why),
        _ => None,
    }
}

#[test]
fn a_service_stops_after_an_administrator_approved_and_the_user_saw_the_plan() {
    let mut worker = worker(Fake::default());
    worker.handle(Command::Ask(ask(ServiceOp::Stop)));
    assert_eq!(kinds(&worker), ["grant", "prepare"]);
    let shown = now(&worker);
    assert_eq!(shown.grant, Grant::Active);
    let Work::Plan { targets, .. } = shown.work else {
        panic!("{shown:?}");
    };
    let names: Vec<&str> = targets.iter().map(|target| target.name.as_str()).collect();
    assert_eq!(names, ["Fax", "Print Spooler"]);
    assert_eq!(targets[1].check, Check::Warn(Warning::HasDependents));
    let action = Action::Service {
        id: id("Print Spooler"),
        op: msg::ServiceOp::Stop,
    };
    assert_eq!(worker.link.sent[1], Request::Prepare { action });

    worker.handle(Command::Commit);
    assert_eq!(worker.link.sent[2], Request::Commit { plan: PLAN });
    let expected = vec![
        ("Fax".to_owned(), Outcome::Done),
        ("Print Spooler".to_owned(), Outcome::Done),
    ];
    let Work::Done { results, .. } = now(&worker).work else {
        panic!("{:?}", now(&worker));
    };
    assert_eq!(results, expected);
    // The approval stays for the next one, and with it the connection.
    assert!(worker.link.connected);
    worker.link.plans = Ok(plan(vec![wire("Print Spooler", TargetCheck::Ok)]));
    worker.handle(Command::Ask(ask(ServiceOp::Restart)));
    assert_eq!(kinds(&worker)[3..], ["prepare"]);
}

#[test]
fn a_start_alone_needs_no_second_click() {
    let mut worker = worker(Fake {
        plans: Ok(plan(vec![wire("Print Spooler", TargetCheck::Ok)])),
        commits: Ok(done(&[("Print Spooler", msg::Outcome::Done)])),
        ..Fake::default()
    });
    worker.handle(Command::Ask(ask(ServiceOp::Start)));
    assert_eq!(kinds(&worker), ["grant", "prepare", "commit"]);
    assert!(matches!(now(&worker).work, Work::Done { .. }));
}

#[test]
fn without_an_approval_nothing_is_asked_and_the_connection_ends() {
    for (approves, why) in [
        (Some(false), Failure::NotApproved),
        (None, Failure::NoAnswer),
    ] {
        let mut worker = worker(Fake {
            approves,
            ..Fake::default()
        });
        worker.handle(Command::Ask(ask(ServiceOp::Stop)));
        assert_eq!(kinds(&worker), ["grant", "drop"]);
        assert_eq!(failed(&worker), Some(why));
        assert_eq!(now(&worker).grant, Grant::None);
        assert!(!worker.link.connected);
    }
}

#[test]
fn an_approval_that_does_not_come_is_given_back() {
    let mut worker = worker(Fake {
        events: VecDeque::new(),
        ..Fake::default()
    });
    worker.handle(Command::Ask(ask(ServiceOp::Stop)));
    assert_eq!(kinds(&worker), ["grant", "drop"]);
    assert_eq!(failed(&worker), Some(Failure::NoAnswer));
    // The administrator's program has checked us and said no.
    let mut worker = super::tests::worker(Fake {
        events: VecDeque::from([msg::Event::GrantChanged(GrantState::None)]),
        ..Fake::default()
    });
    worker.patience = Duration::from_secs(60);
    worker.handle(Command::Ask(ask(ServiceOp::Stop)));
    assert_eq!(failed(&worker), Some(Failure::NotApproved));
}

#[test]
fn a_copy_that_cannot_use_the_service_says_so_without_asking_anybody() {
    let mut portable = worker(Fake {
        missing: Some(Missing::NotThisCopy),
        ..Fake::default()
    });
    portable.handle(Command::Look);
    assert_eq!(now(&portable).missing, Some(Missing::NotThisCopy));
    portable.handle(Command::Ask(ask(ServiceOp::Stop)));
    assert!(!portable.link.connected && portable.link.sent.is_empty());
    let why = Failure::Missing(Missing::NotThisCopy);
    assert_eq!(failed(&portable), Some(why));

    let mut without = worker(Fake {
        connects: Err(|| ClientError::NotInstalled),
        ..Fake::default()
    });
    without.handle(Command::Look);
    assert_eq!(now(&without).missing, None);
    without.handle(Command::Ask(ask(ServiceOp::Stop)));
    assert_eq!(now(&without).missing, Some(Missing::NotInstalled));

    // The service knows better: this is not the installed copy.
    let mut stranger = worker(Fake {
        grants: Err(|| ClientError::Service(msg::Error::ClientNotEligible)),
        ..Fake::default()
    });
    stranger.handle(Command::Ask(ask(ServiceOp::Stop)));
    assert_eq!(now(&stranger).missing, Some(Missing::NotThisCopy));
    assert!(!stranger.link.connected);
}

#[test]
fn a_plan_that_the_service_would_refuse_is_not_offered() {
    let refused = TargetCheck::Refused(msg::Refusal::SecuritySoftware);
    let mut worker = worker(Fake {
        plans: Ok(plan(vec![
            wire("Defender", refused),
            wire("Print Spooler", TargetCheck::Ok),
        ])),
        ..Fake::default()
    });
    worker.handle(Command::Ask(ask(ServiceOp::Stop)));
    assert_eq!(kinds(&worker), ["grant", "prepare", "cancel"]);
    let why = Failure::Refused {
        name: "Defender".into(),
        why: Refusal::SecuritySoftware,
    };
    assert_eq!(failed(&worker), Some(why));
    // The approval stays.
    assert_eq!(now(&worker).grant, Grant::Active);
    assert!(worker.link.connected);
}

#[test]
fn what_went_wrong_while_acting_is_told_as_it_is() {
    let cases: [(fn() -> ClientError, Failure); 4] = [
        (
            || ClientError::Service(msg::Error::Expired),
            Failure::Expired,
        ),
        (
            || ClientError::Service(msg::Error::NeedGrant),
            Failure::GrantEnded,
        ),
        (
            || ClientError::Service(msg::Error::Refused(msg::Refusal::IdentityChanged)),
            Failure::Refused {
                name: "Print Spooler".into(),
                why: Refusal::IdentityChanged,
            },
        ),
        // What the service did is not known.
        (|| ClientError::Closed, Failure::Lost),
    ];
    for (error, why) in cases {
        let mut worker = worker(Fake {
            commits: Err(error),
            ..Fake::default()
        });
        worker.handle(Command::Ask(ask(ServiceOp::Stop)));
        worker.handle(Command::Commit);
        assert_eq!(failed(&worker), Some(why.clone()), "{why:?}");
        if matches!(why, Failure::Lost | Failure::GrantEnded) {
            assert_eq!(now(&worker).grant, Grant::None, "{why:?}");
        }
    }
}

#[test]
fn a_plan_can_be_cancelled_and_the_approval_given_back() {
    let mut worker = worker(Fake::default());
    worker.handle(Command::Ask(ask(ServiceOp::Stop)));
    worker.handle(Command::Cancel);
    assert_eq!(kinds(&worker), ["grant", "prepare", "cancel"]);
    assert_eq!(now(&worker).work, Work::Idle);
    // A commit without a plan does nothing.
    worker.handle(Command::Commit);
    assert_eq!(kinds(&worker).len(), 3);

    worker.handle(Command::GiveUp);
    assert_eq!(kinds(&worker)[3..], ["drop"]);
    assert_eq!(now(&worker).grant, Grant::None);
    assert!(!worker.link.connected);
}

#[test]
fn the_window_hears_what_the_service_says_by_itself() {
    let mut worker = worker(Fake::default());
    worker.handle(Command::Ask(ask(ServiceOp::Stop)));
    worker.link.grant = GrantState::PausedLocked;
    worker.heard(msg::Event::GrantChanged(GrantState::PausedLocked));
    assert_eq!(now(&worker).grant, Grant::Paused);
    // The service stops, and the plan with it.
    worker.heard(msg::Event::Stopping);
    assert_eq!(now(&worker).grant, Grant::None);
    assert_eq!(failed(&worker), Some(Failure::GrantEnded));
    assert!(!worker.link.connected);
}

#[test]
fn every_change_wakes_the_windows_once() {
    let shared = Shared::default();
    let (first, second) = (async_channel::bounded(1), async_channel::bounded(1));
    shared.subscribers.lock().extend([first.0, second.0]);
    shared.change(|admin| admin.grant = Grant::Active);
    shared.change(|admin| admin.grant = Grant::Paused);
    for receiver in [&first.1, &second.1] {
        assert!(receiver.try_recv().is_ok());
        assert!(receiver.try_recv().is_err());
    }
    // Nothing new, nobody woken.
    shared.change(|admin| admin.grant = Grant::Paused);
    assert!(first.1.try_recv().is_err());
    // Who has gone is forgotten.
    drop(second.1);
    shared.change(|admin| admin.grant = Grant::None);
    assert_eq!(shared.subscribers.lock().len(), 1);
}

#[test]
fn an_app_of_every_user_is_switched_at_once() {
    for (source, wire_source) in [
        (StartupSource::MachineRun, msg::StartupSource::Run64),
        (StartupSource::MachineRun32, msg::StartupSource::Run32),
        (
            StartupSource::CommonFolder,
            msg::StartupSource::CommonFolder,
        ),
    ] {
        let mut worker = worker(Fake {
            plans: Ok(plan(vec![wire("Harbor", TargetCheck::Ok)])),
            commits: Ok(done(&[("Harbor", msg::Outcome::Done)])),
            ..Fake::default()
        });
        let ask = Ask::Startup {
            key: "key".into(),
            name: "Harbor".into(),
            source,
            entry: "Harbor.lnk".into(),
            on: true,
        };
        worker.handle(Command::Ask(ask));
        // The click on the switch was the answer: no question before the service acts.
        assert_eq!(kinds(&worker), ["grant", "prepare", "commit"], "{source:?}");
        let action = Action::StartupToggle {
            source: wire_source,
            id: id("Harbor.lnk"),
            enabled: true,
        };
        assert_eq!(worker.link.sent[1], Request::Prepare { action });
        assert!(matches!(now(&worker).work, Work::Done { .. }));
    }
    // The apps of the user are no matter for the service.
    let mut worker = worker(Fake::default());
    let mine = Ask::Startup {
        key: "key".into(),
        name: "Mine".into(),
        source: StartupSource::UserRun,
        entry: "Mine".into(),
        on: false,
    };
    worker.handle(Command::Ask(mine));
    assert!(!kinds(&worker).contains(&"prepare"));
    assert_eq!(failed(&worker), Some(Failure::NoAnswer));
}

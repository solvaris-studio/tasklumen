//! The connection to the service of Tasklumen, for what needs an administrator (`service.md` 6, 7).
//!
//! A thread of its own, `service-client`, talks to the service: connecting can start the service and
//! take seconds, and the question of Windows blocks while it is open. The thread starts with the
//! first thing that a window asks, never before the first frame. From the request for an approval
//! until the approval ends, the connection stays open, also while no window is open
//! (`contracts.md` 13.2). Nothing ends with the window; only "Give up" and the end of the app do.

use parking_lot::Mutex;
use std::collections::VecDeque;
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Once, OnceLock};
use std::thread;
use std::time::{Duration, Instant};
use tasklumen_core::model::StartupSource;
use tasklumen_ipc::ids::{EntryId, GrantRequestId, PlanId};
use tasklumen_ipc::msg::{self, Action, GrantState, Reply, Request, Role, TargetCheck, TargetId};
use tasklumen_ipc::names::file;
use tasklumen_ipc::win::client::{self, Client, ClientError};
use tasklumen_ipc::win::event::Event;
use tasklumen_ipc::win::install::Install;
use tasklumen_ui::{
    Admin, AdminControl, Ask, Check, Failure, Grant, Missing, Outcome, Refusal, ServiceOp, Target,
    Warning, Work,
};
use windows::Win32::Foundation::HWND;

/// How long a short answer of the service may take.
const SOON: Duration = Duration::from_secs(10);
/// How long the question of Windows may stay open: the service keeps a request for 120 s.
const PATIENCE: Duration = Duration::from_secs(125);
/// Each service may take 30 s to stop and as long to start again (`service.md` 7.1).
const PER_TARGET: Duration = Duration::from_secs(61);

#[derive(Debug)]
enum Command {
    Look,
    Ask(Ask),
    Commit,
    Cancel,
    GiveUp,
}

/// The one connection of this run. Only a live probe uses it.
pub(crate) fn control() -> Arc<Control> {
    static CONTROL: OnceLock<Arc<Control>> = OnceLock::new();
    CONTROL.get_or_init(Arc::default).clone()
}

/// From the menu of the icon in the tray.
pub(crate) fn give_up() {
    if is_live() {
        control().give_up();
    }
}

/// Whether an administrator's approval is live, for the icon in the tray.
static LIVE: AtomicBool = AtomicBool::new(false);

pub(crate) fn is_live() -> bool {
    LIVE.load(Ordering::Relaxed)
}

/// What the windows and the thread share.
#[derive(Debug, Default)]
struct Shared {
    now: Mutex<Admin>,
    commands: Mutex<VecDeque<Command>>,
    subscribers: Mutex<Vec<async_channel::Sender<()>>>,
    /// Set when there is a command, so that the thread stops waiting for the service.
    wake: OnceLock<Event>,
    /// The main window, which the question of Windows belongs to.
    window: AtomicUsize,
    /// The thread could not start, so every command fails at once.
    dead: AtomicBool,
}

impl Shared {
    fn change(&self, change: impl FnOnce(&mut Admin)) {
        let mut now = self.now.lock();
        let before = now.clone();
        change(&mut now);
        let changed = *now != before;
        LIVE.store(now.grant.is_live(), Ordering::Relaxed);
        drop(now);
        if changed {
            // One place is enough: a wake-up that still waits there stands for everything since.
            self.subscribers.lock().retain(|wake| {
                !matches!(
                    wake.try_send(()),
                    Err(async_channel::TrySendError::Closed(()))
                )
            });
        }
    }

    fn take(&self) -> Option<Command> {
        self.commands.lock().pop_front()
    }
}

/// The control that the windows use. It is cheap until the first command.
#[derive(Debug, Default)]
pub(crate) struct Control {
    shared: Arc<Shared>,
    started: Once,
}

impl Control {
    /// The question of Windows belongs to this window, or to none.
    pub(crate) fn set_window(&self, window: Option<HWND>) {
        let window = window.map_or(0, |window| window.0.expose_provenance());
        self.shared.window.store(window, Ordering::Relaxed);
    }

    fn send(&self, command: Command) {
        self.shared.commands.lock().push_back(command);
        self.started.call_once(|| start(self.shared.clone()));
        if let Some(wake) = self.shared.wake.get() {
            let _ = wake.set();
        } else if self.shared.dead.load(Ordering::Relaxed) {
            Worker::new(Unreachable, self.shared.clone()).drain();
        }
    }
}

impl AdminControl for Control {
    fn now(&self) -> Admin {
        self.shared.now.lock().clone()
    }

    fn subscribe(&self) -> async_channel::Receiver<()> {
        let (wake, receiver) = async_channel::bounded(1);
        self.shared.subscribers.lock().push(wake);
        receiver
    }

    fn look(&self) {
        if self.shared.now.lock().missing.is_none() {
            self.send(Command::Look);
        }
    }

    fn ask(&self, ask: Ask) {
        // At once, so that the window shows it and nothing else can be pressed meanwhile.
        self.shared
            .change(|admin| admin.work = Work::Asking(ask.clone()));
        self.send(Command::Ask(ask));
    }

    fn commit(&self) {
        self.send(Command::Commit);
    }

    fn cancel(&self) {
        self.send(Command::Cancel);
    }

    fn give_up(&self) {
        self.send(Command::GiveUp);
    }
}

fn start(shared: Arc<Shared>) {
    let thread = shared.clone();
    let work = move || match Event::unnamed() {
        Ok(wake) => {
            let _ = thread.wake.set(wake);
            Worker::new(Live::new(thread.clone()), thread).run();
        }
        Err(error) => {
            eprintln!("The service of Tasklumen cannot be asked: {error}");
            thread.dead.store(true, Ordering::Relaxed);
            Worker::new(Unreachable, thread).drain();
        }
    };
    if let Err(error) = thread::Builder::new()
        .name("service-client".into())
        .spawn(work)
    {
        eprintln!("The service of Tasklumen cannot be asked: {error}");
        shared.dead.store(true, Ordering::Relaxed);
        Worker::new(Unreachable, shared).drain();
    }
}

/// The way to the service, and the question of Windows. Tests have one of their own.
trait Link {
    /// Whether this copy can use the service. It only reads.
    fn missing(&mut self) -> Option<Missing>;
    fn connect(&mut self) -> Result<(), ClientError>;
    fn is_connected(&self) -> bool;
    /// The newest that the service has said about the approval.
    fn grant(&self) -> GrantState;
    fn request(&mut self, request: &Request, timeout: Duration) -> Result<Reply, ClientError>;
    /// What the service sends by itself, until the time is over.
    fn event(&mut self, timeout: Duration) -> Result<Option<msg::Event>, ClientError>;
    /// The same, until a window has something to ask. Without a connection only that.
    fn wait(&mut self) -> Result<Option<msg::Event>, ClientError>;
    /// The question of Windows for an administrator. `None`: it could not be asked.
    fn approve(&mut self, request: GrantRequestId) -> Option<bool>;
    fn close(&mut self);
    fn id(&self, of: Of<'_>) -> Option<EntryId>;
}

/// What an [`EntryId`] is made from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Of<'a> {
    /// The name of a service for Windows.
    Service(&'a str),
    /// The name of the value in the registry, or of the file in the folder.
    Startup(msg::StartupSource, &'a str),
}

/// A plan of the service, as long as the user has not answered it.
#[derive(Debug)]
struct Planned {
    id: PlanId,
    targets: Vec<(TargetId, Target)>,
}

struct Worker<L> {
    link: L,
    shared: Arc<Shared>,
    plan: Option<Planned>,
    /// How long the question of Windows may stay open.
    patience: Duration,
}

impl<L: Link> Worker<L> {
    fn new(link: L, shared: Arc<Shared>) -> Self {
        Self {
            link,
            shared,
            plan: None,
            patience: PATIENCE,
        }
    }

    fn run(mut self) {
        loop {
            if let Some(wake) = self.shared.wake.get() {
                let _ = wake.reset();
            }
            self.drain_once();
            match self.link.wait() {
                Ok(Some(event)) => self.heard(event),
                Ok(None) => {}
                Err(_) => self.closed(),
            }
            // An approval that has ended needs the connection no longer.
            if self.link.grant() == GrantState::None && self.plan.is_none() {
                self.link.close();
            }
        }
    }

    /// Without a thread: every command fails at once.
    fn drain(mut self) {
        self.drain_once();
    }

    fn drain_once(&mut self) {
        while let Some(command) = self.shared.take() {
            self.handle(command);
        }
    }

    fn handle(&mut self, command: Command) {
        match command {
            Command::Look => {
                self.look();
            }
            Command::Ask(ask) => self.ask(ask),
            Command::Commit => self.commit(),
            Command::Cancel => self.cancel(),
            Command::GiveUp => self.give_up(),
        }
    }

    fn look(&mut self) -> Option<Missing> {
        let missing = self.link.missing();
        if missing.is_some() {
            self.shared.change(|admin| admin.missing = missing);
        }
        missing
    }

    fn ask(&mut self, ask: Ask) {
        self.shared
            .change(|admin| admin.work = Work::Asking(ask.clone()));
        if let Some(missing) = self.look() {
            return self.fail(ask, Failure::Missing(missing));
        }
        if !self.link.is_connected()
            && let Err(error) = self.link.connect()
        {
            let why = match error {
                ClientError::NotInstalled => Failure::Missing(Missing::NotInstalled),
                _ => Failure::NoAnswer,
            };
            return self.fail(ask, why);
        }
        if let Err(why) = self.approved() {
            return self.fail(ask, why);
        }
        self.prepare(ask);
    }

    /// Asks Windows for an administrator unless one has approved for this connection already.
    fn approved(&mut self) -> Result<(), Failure> {
        if self.link.grant() == GrantState::Active {
            return Ok(());
        }
        let request = match self.link.request(&Request::RequestGrant, SOON) {
            // Tasklumen runs as administrator itself.
            Ok(Reply::Grant(GrantState::Active)) => {
                self.show_grant();
                return Ok(());
            }
            Ok(Reply::GrantPending { request, .. }) => request,
            Err(ClientError::Service(msg::Error::ClientNotEligible)) => {
                return Err(Failure::Missing(Missing::NotThisCopy));
            }
            Ok(_) | Err(_) => return Err(Failure::NoAnswer),
        };
        self.shared.change(|admin| admin.grant = Grant::Asking);
        match self.link.approve(request) {
            Some(true) => {}
            answer => {
                self.drop_grant();
                return Err(match answer {
                    Some(_) => Failure::NotApproved,
                    None => Failure::NoAnswer,
                });
            }
        }
        // The approval itself comes as an event of the service.
        let until = Instant::now() + self.patience;
        loop {
            match self.link.grant() {
                GrantState::Active => break,
                GrantState::None => {
                    self.show_grant();
                    return Err(Failure::NotApproved);
                }
                GrantState::Pending | GrantState::PausedLocked => {}
            }
            let left = until.saturating_duration_since(Instant::now());
            match self.link.event(left) {
                Ok(Some(event)) => self.heard(event),
                // Out of time.
                Ok(None) if left.is_zero() => {
                    self.drop_grant();
                    return Err(Failure::NoAnswer);
                }
                Ok(None) => {}
                Err(_) => {
                    self.closed();
                    return Err(Failure::NoAnswer);
                }
            }
        }
        self.show_grant();
        Ok(())
    }

    /// What the service is asked to do. `None`: it cannot be said in its words.
    fn action(&self, ask: &Ask) -> Option<Action> {
        match ask {
            Ask::Service { key, op, .. } => {
                let id = self.link.id(Of::Service(key))?;
                let op = match op {
                    ServiceOp::Start => msg::ServiceOp::Start,
                    ServiceOp::Stop => msg::ServiceOp::Stop,
                    ServiceOp::Restart => msg::ServiceOp::Restart,
                };
                Some(Action::Service { id, op })
            }
            Ask::Startup {
                source, entry, on, ..
            } => {
                let source = match source {
                    StartupSource::MachineRun => msg::StartupSource::Run64,
                    StartupSource::MachineRun32 => msg::StartupSource::Run32,
                    StartupSource::CommonFolder => msg::StartupSource::CommonFolder,
                    // The user switches those without the service.
                    _ => return None,
                };
                let id = self.link.id(Of::Startup(source, entry))?;
                Some(Action::StartupToggle {
                    source,
                    id,
                    enabled: *on,
                })
            }
        }
    }

    fn prepare(&mut self, ask: Ask) {
        let Some(action) = self.action(&ask) else {
            return self.fail(ask, Failure::NoAnswer);
        };
        match self.link.request(&Request::Prepare { action }, SOON) {
            Ok(Reply::Plan(plan)) => self.planned(ask, plan),
            Ok(_) => self.fail(ask, Failure::NoAnswer),
            Err(error) => {
                let why = self.failure(&ask, error, false);
                self.fail(ask, why);
            }
        }
    }

    fn planned(&mut self, ask: Ask, plan: msg::Plan) {
        let targets: Vec<(TargetId, Target)> = plan
            .targets
            .iter()
            .map(|target| {
                let shown = Target {
                    name: target.name.s.as_str().to_owned(),
                    check: check(target.check),
                };
                (target.what, shown)
            })
            .collect();
        let shown: Vec<Target> = targets.iter().map(|(_, target)| target.clone()).collect();
        if let Some((name, why)) = tasklumen_ui::refused(&shown) {
            // The service would refuse the whole plan.
            let name = name.to_owned();
            let _ = self.link.request(&Request::Cancel { plan: plan.id }, SOON);
            return self.fail(ask, Failure::Refused { name, why });
        }
        self.plan = Some(Planned {
            id: plan.id,
            targets,
        });
        if tasklumen_ui::needs_question(&ask, &shown) {
            self.shared.change(|admin| {
                admin.work = Work::Plan {
                    ask,
                    targets: shown,
                };
            });
        } else {
            // The click on the button was the answer.
            self.act(ask);
        }
    }

    fn commit(&mut self) {
        let Work::Plan { ask, .. } = self.shared.now.lock().work.clone() else {
            return;
        };
        self.act(ask);
    }

    fn act(&mut self, ask: Ask) {
        let Some(planned) = self.plan.take() else {
            return self.fail(ask, Failure::Expired);
        };
        self.shared
            .change(|admin| admin.work = Work::Acting(ask.clone()));
        let count = u32::try_from(planned.targets.len()).unwrap_or(u32::MAX);
        let timeout = SOON.saturating_add(PER_TARGET.saturating_mul(count));
        match self
            .link
            .request(&Request::Commit { plan: planned.id }, timeout)
        {
            Ok(Reply::Done { results }) => {
                let results = results
                    .iter()
                    .enumerate()
                    .map(|(at, result)| {
                        let target = planned
                            .targets
                            .iter()
                            .find(|(what, _)| *what == result.what)
                            .or_else(|| planned.targets.get(at));
                        let name =
                            target.map_or_else(String::new, |(_, target)| target.name.clone());
                        (name, outcome(result.outcome))
                    })
                    .collect();
                self.shared
                    .change(|admin| admin.work = Work::Done { ask, results });
            }
            Ok(_) => self.fail(ask, Failure::Lost),
            Err(error) => {
                let why = self.failure(&ask, error, true);
                self.fail(ask, why);
            }
        }
    }

    fn cancel(&mut self) {
        if let Some(planned) = self.plan.take() {
            let _ = self
                .link
                .request(&Request::Cancel { plan: planned.id }, SOON);
        }
        self.shared.change(|admin| {
            if matches!(
                admin.work,
                Work::Plan { .. } | Work::Done { .. } | Work::Failed { .. }
            ) {
                admin.work = Work::Idle;
            }
        });
    }

    fn give_up(&mut self) {
        if let Some(planned) = self.plan.take() {
            let _ = self
                .link
                .request(&Request::Cancel { plan: planned.id }, SOON);
        }
        self.drop_grant();
        self.link.close();
        self.shared.change(|admin| {
            if matches!(admin.work, Work::Plan { .. }) {
                admin.work = Work::Idle;
            }
        });
    }

    /// Says to the service that the approval is no longer needed.
    fn drop_grant(&mut self) {
        if self.link.is_connected() {
            let _ = self.link.request(&Request::DropGrant, SOON);
        }
        self.shared.change(|admin| admin.grant = Grant::None);
    }

    /// What an error means for the user. `acting`: the service may have done part of the plan.
    fn failure(&mut self, ask: &Ask, error: ClientError, acting: bool) -> Failure {
        match error {
            ClientError::Service(msg::Error::Expired | msg::Error::NoSuchRequest) => {
                Failure::Expired
            }
            ClientError::Service(msg::Error::Refused(why)) => Failure::Refused {
                name: ask.name().to_owned(),
                why: refusal(why),
            },
            ClientError::Service(msg::Error::NeedGrant) => {
                self.shared.change(|admin| admin.grant = Grant::None);
                Failure::GrantEnded
            }
            ClientError::Service(msg::Error::ClientNotEligible) => {
                Failure::Missing(Missing::NotThisCopy)
            }
            ClientError::Service(_) => Failure::NoAnswer,
            // The connection is of no use any more.
            _ => {
                self.closed();
                if acting {
                    Failure::Lost
                } else {
                    Failure::NoAnswer
                }
            }
        }
    }

    fn fail(&mut self, ask: Ask, why: Failure) {
        self.plan = None;
        self.shared.change(|admin| {
            if let Failure::Missing(missing) = why {
                admin.missing = Some(missing);
            }
            admin.work = Work::Failed { ask, why };
        });
        // Without an approval the connection is of no use, and the service stops by itself when
        // nobody needs it.
        if !matches!(
            self.link.grant(),
            GrantState::Active | GrantState::PausedLocked
        ) {
            self.link.close();
        }
    }

    fn heard(&mut self, event: msg::Event) {
        match event {
            msg::Event::GrantChanged(_) => self.show_grant(),
            msg::Event::Stopping => self.closed(),
            msg::Event::Sample(_) | msg::Event::Dropped { .. } => {}
        }
    }

    fn show_grant(&self) {
        let grant = match self.link.grant() {
            GrantState::None => Grant::None,
            GrantState::Pending => Grant::Asking,
            GrantState::Active => Grant::Active,
            GrantState::PausedLocked => Grant::Paused,
        };
        self.shared.change(|admin| admin.grant = grant);
    }

    /// The service has ended the connection, and the approval with it.
    fn closed(&mut self) {
        self.link.close();
        self.plan = None;
        self.shared.change(|admin| {
            admin.grant = Grant::None;
            if let Work::Plan { ask, .. } = &admin.work {
                let ask = ask.clone();
                admin.work = Work::Failed {
                    ask,
                    why: Failure::GrantEnded,
                };
            }
        });
    }
}

fn check(check: TargetCheck) -> Check {
    match check {
        TargetCheck::Ok => Check::Ok,
        TargetCheck::Warn(warning) => Check::Warn(match warning {
            msg::Warning::HostsServices => Warning::HostsServices,
            msg::Warning::SystemAccount => Warning::SystemAccount,
            msg::Warning::OtherUser => Warning::OtherUser,
            msg::Warning::HasDependents => Warning::HasDependents,
        }),
        TargetCheck::Refused(why) => Check::Refused(refusal(why)),
    }
}

fn refusal(why: msg::Refusal) -> Refusal {
    match why {
        msg::Refusal::Critical => Refusal::Critical,
        msg::Refusal::Protected => Refusal::Protected,
        msg::Refusal::CoreWindows => Refusal::CoreWindows,
        msg::Refusal::SecuritySoftware => Refusal::SecuritySoftware,
        msg::Refusal::SelfTarget => Refusal::SelfTarget,
        msg::Refusal::HostsServices => Refusal::HostsServices,
        msg::Refusal::TooMany => Refusal::TooMany,
        msg::Refusal::Gone => Refusal::Gone,
        msg::Refusal::IdentityChanged => Refusal::IdentityChanged,
        msg::Refusal::NotAllowedByAcl => Refusal::NotAllowedByAcl,
        msg::Refusal::CheckFailed => Refusal::CheckFailed,
    }
}

fn outcome(outcome: msg::Outcome) -> Outcome {
    match outcome {
        msg::Outcome::Done => Outcome::Done,
        msg::Outcome::AlreadyGone => Outcome::AlreadyGone,
        msg::Outcome::Refused(why) => Outcome::Refused(refusal(why)),
        msg::Outcome::Win32(code) => Outcome::Win32(code),
        msg::Outcome::TimedOut => Outcome::TimedOut,
    }
}

/// The service of this PC.
struct Live {
    shared: Arc<Shared>,
    client: Option<Client>,
    /// Found out once.
    missing: Option<Option<Missing>>,
}

impl Live {
    fn new(shared: Arc<Shared>) -> Self {
        Self {
            shared,
            client: None,
            missing: None,
        }
    }
}

impl Link for Live {
    fn missing(&mut self) -> Option<Missing> {
        *self.missing.get_or_insert_with(this_copy)
    }

    fn connect(&mut self) -> Result<(), ClientError> {
        self.client = Some(Client::connect(Role::Ui)?);
        Ok(())
    }

    fn is_connected(&self) -> bool {
        self.client.is_some()
    }

    fn grant(&self) -> GrantState {
        self.client.as_ref().map_or(GrantState::None, Client::grant)
    }

    fn request(&mut self, request: &Request, timeout: Duration) -> Result<Reply, ClientError> {
        let client = self.client.as_mut().ok_or(ClientError::Closed)?;
        client.request(request, timeout)
    }

    fn event(&mut self, timeout: Duration) -> Result<Option<msg::Event>, ClientError> {
        let client = self.client.as_mut().ok_or(ClientError::Closed)?;
        client.next_event(Some(timeout), None)
    }

    fn wait(&mut self) -> Result<Option<msg::Event>, ClientError> {
        let wake = self.shared.wake.get();
        match &mut self.client {
            Some(client) => client.next_event(None, wake),
            None => {
                if let Some(wake) = wake {
                    let _ = wake.wait(Duration::from_secs(3600));
                }
                Ok(None)
            }
        }
    }

    fn approve(&mut self, request: GrantRequestId) -> Option<bool> {
        let window = self.shared.window.load(Ordering::Relaxed);
        let window = (window != 0).then(|| HWND(ptr::with_exposed_provenance_mut(window)));
        client::ask_for_approval(request, window).ok()
    }

    fn close(&mut self) {
        self.client = None;
    }

    fn id(&self, of: Of<'_>) -> Option<EntryId> {
        match of {
            Of::Service(name) => EntryId::of_service(name).ok(),
            Of::Startup(source, name) => EntryId::of_startup(source, name).ok(),
        }
    }
}

/// Whether this copy may ask the service: only the copy that setup installed gets an approval
/// (`service.md` D7), and only if this PC has the service.
fn this_copy() -> Option<Missing> {
    let this = std::env::current_exe().ok();
    let install = Install::of_this_pc().ok();
    let ours = this
        .zip(install)
        .and_then(|(this, install)| install.version_of(&this, &[file::APP]));
    if ours.is_none() {
        return Some(Missing::NotThisCopy);
    }
    match client::is_installed() {
        Ok(false) => Some(Missing::NotInstalled),
        Ok(true) | Err(_) => None,
    }
}

/// When the thread could not start.
struct Unreachable;

impl Link for Unreachable {
    fn missing(&mut self) -> Option<Missing> {
        None
    }

    fn connect(&mut self) -> Result<(), ClientError> {
        Err(ClientError::Closed)
    }

    fn is_connected(&self) -> bool {
        false
    }

    fn grant(&self) -> GrantState {
        GrantState::None
    }

    fn request(&mut self, _: &Request, _: Duration) -> Result<Reply, ClientError> {
        Err(ClientError::Closed)
    }

    fn event(&mut self, _: Duration) -> Result<Option<msg::Event>, ClientError> {
        Err(ClientError::Closed)
    }

    fn wait(&mut self) -> Result<Option<msg::Event>, ClientError> {
        Err(ClientError::Closed)
    }

    fn approve(&mut self, _: GrantRequestId) -> Option<bool> {
        None
    }

    fn close(&mut self) {}

    fn id(&self, _: Of<'_>) -> Option<EntryId> {
        None
    }
}

#[cfg(test)]
mod tests;

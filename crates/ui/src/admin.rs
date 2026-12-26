//! What needs an administrator (`service.md` 6, 7). The optional service of Tasklumen does it, after
//! one approval in the question of Windows for each run of the app. The view asks and shows what
//! comes of it; the app talks to the service on a thread of its own.

use std::sync::Arc;
use tasklumen_core::model::{ServiceState, StartupSource};
use tasklumen_i18n::{Texts, Value};

/// What the user has asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    /// `key` is the name that Windows uses for the service, `name` the one for people.
    Service {
        key: Arc<str>,
        name: String,
        op: ServiceOp,
    },
    /// Switches an app that starts for every user (`service.md` 7.1). `key` is the one of the page,
    /// `entry` the name of the value in the registry or of the file in the folder.
    Startup {
        key: Arc<str>,
        name: String,
        source: StartupSource,
        entry: Arc<str>,
        on: bool,
    },
}

impl Ask {
    pub fn name(&self) -> &str {
        match self {
            Self::Service { name, .. } | Self::Startup { name, .. } => name,
        }
    }

    pub(crate) fn kind(&self) -> Kind {
        match self {
            Self::Service { .. } => Kind::Service,
            Self::Startup { .. } => Kind::Startup,
        }
    }

    /// The part of the ids of the texts.
    fn word(&self) -> &'static str {
        match self {
            Self::Service { op, .. } => op.word(),
            Self::Startup { on: true, .. } => "enable",
            Self::Startup { on: false, .. } => "disable",
        }
    }
}

/// The page that asks: each shows only what it asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Service,
    Startup,
}

/// The places of apps that start for every user, which the service can switch.
pub(crate) fn by_service(source: StartupSource) -> bool {
    matches!(
        source,
        StartupSource::MachineRun | StartupSource::MachineRun32 | StartupSource::CommonFolder
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServiceOp {
    Start,
    Stop,
    Restart,
}

impl ServiceOp {
    /// The part of the ids of the texts.
    fn word(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Stop => "stop",
            Self::Restart => "restart",
        }
    }
}

/// The approval of an administrator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Grant {
    #[default]
    None,
    /// Windows asks for an administrator.
    Asking,
    Active,
    /// While the PC is locked, it waits.
    Paused,
}

impl Grant {
    /// While this is true the window shows a shield (`service.md` 6.3).
    pub fn is_live(self) -> bool {
        matches!(self, Self::Active | Self::Paused)
    }
}

/// Why this copy of Tasklumen has no service to ask.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Missing {
    /// This PC does not have it.
    NotInstalled,
    /// The service helps only the copy that setup installed, and this is another one, such as a
    /// portable one (`service.md` D7, D12).
    NotThisCopy,
}

/// One thing that a plan changes, with what the service found about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub name: String,
    pub check: Check,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    Ok,
    Warn(Warning),
    Refused(Refusal),
}

/// Worth a word before the user confirms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Warning {
    HostsServices,
    SystemAccount,
    OtherUser,
    HasDependents,
}

/// Why the service leaves something alone, even for an administrator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Critical,
    Protected,
    CoreWindows,
    SecuritySoftware,
    SelfTarget,
    HostsServices,
    TooMany,
    Gone,
    IdentityChanged,
    NotAllowedByAcl,
    CheckFailed,
}

/// What came of one target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Done,
    AlreadyGone,
    Refused(Refusal),
    /// An error code of Windows.
    Win32(u32),
    TimedOut,
}

/// Why nothing was done.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// Nobody approved in the question of Windows.
    NotApproved,
    Missing(Missing),
    /// The service did not answer, or not in time.
    NoAnswer,
    /// The approval ended before the service acted.
    GrantEnded,
    /// The plan waited longer than the service keeps one.
    Expired,
    /// The service leaves this one alone, so it does nothing of the plan.
    Refused {
        name: String,
        why: Refusal,
    },
    /// The connection broke while the service acted, so what it did is not known.
    Lost,
}

/// Where the work stands. There is one thing at a time.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Work {
    #[default]
    Idle,
    /// The approval or the plan is on its way.
    Asking(Ask),
    /// The user decides. The targets come in the order in which they change, the one that was
    /// asked for last.
    Plan {
        ask: Ask,
        targets: Vec<Target>,
    },
    Acting(Ask),
    /// What came of each target, in the order of the plan.
    Done {
        ask: Ask,
        results: Vec<(String, Outcome)>,
    },
    Failed {
        ask: Ask,
        why: Failure,
    },
}

impl Work {
    /// Nothing else can be asked meanwhile.
    pub fn is_busy(&self) -> bool {
        matches!(self, Self::Asking(_) | Self::Plan { .. } | Self::Acting(_))
    }
}

/// What the window shows of it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Admin {
    pub grant: Grant,
    /// Known once a page that needs the service has looked.
    pub missing: Option<Missing>,
    pub work: Work,
}

/// Where the app keeps the connection to the service.
pub trait AdminControl: Send + Sync {
    fn now(&self) -> Admin;

    /// Wakes whoever waits each time [`AdminControl::now`] has changed.
    fn subscribe(&self) -> async_channel::Receiver<()>;

    /// A page that needs the service has opened: find out whether this copy can use it. Nothing
    /// starts for this.
    fn look(&self);

    /// Asks Windows for an administrator unless one has approved already, then the service for a
    /// plan. Only while nothing else is under way.
    fn ask(&self, ask: Ask);

    /// Carries out the plan that the user has seen.
    fn commit(&self);

    /// Forgets the plan, or what came of the last one.
    fn cancel(&self);

    /// Gives the approval back (`service.md` 6.3).
    fn give_up(&self);
}

/// No service: in the demo, in a measurement and in tests.
#[derive(Debug, Default)]
pub struct NoAdmin;

impl AdminControl for NoAdmin {
    fn now(&self) -> Admin {
        Admin {
            missing: Some(Missing::NotInstalled),
            ..Admin::default()
        }
    }

    fn subscribe(&self) -> async_channel::Receiver<()> {
        // Nothing ever changes, so whoever waits stops at once.
        async_channel::bounded(1).1
    }

    fn look(&self) {}

    fn ask(&self, _: Ask) {}

    fn commit(&self) {}

    fn cancel(&self) {}

    fn give_up(&self) {}
}

/// Whether the user is asked once more before the service acts. Starting a service and switching an
/// app need no second click, because they can be turned back; stopping a service can break what uses
/// it.
pub fn needs_question(ask: &Ask, targets: &[Target]) -> bool {
    matches!(
        ask,
        Ask::Service {
            op: ServiceOp::Stop | ServiceOp::Restart,
            ..
        }
    ) || targets.len() > 1
        || targets
            .iter()
            .any(|target| matches!(target.check, Check::Warn(_)))
}

/// The first target that the service leaves alone. Then it does nothing of the plan
/// (`service.md` 7.1).
pub fn refused(targets: &[Target]) -> Option<(&str, Refusal)> {
    targets.iter().find_map(|target| match target.check {
        Check::Refused(why) => Some((target.name.as_str(), why)),
        Check::Ok | Check::Warn(_) => None,
    })
}

/// Which of Start, Stop and Restart can be pressed for a service in this state.
pub(crate) fn can(now: ServiceState, disabled: bool, admin: &Admin) -> [bool; 3] {
    let free = is_free(admin);
    let running = matches!(now, ServiceState::Running | ServiceState::Paused);
    [
        free && now == ServiceState::Stopped && !disabled,
        free && running,
        free && now == ServiceState::Running,
    ]
}

/// Something can be asked: there is a service, and nothing else is under way.
pub(crate) fn is_free(admin: &Admin) -> bool {
    admin.missing.is_none() && !admin.work.is_busy() && admin.grant != Grant::Asking
}

/// A question: its title, its text, and the words on the button that goes on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Question {
    pub(crate) title: String,
    pub(crate) text: String,
    pub(crate) go: String,
}

/// The line that the icon in the tray adds while an administrator has approved.
pub fn admin_in_tray(texts: &Texts) -> String {
    word(texts, "admin-tray")
}

fn word(texts: &Texts, id: &str) -> String {
    texts.text(id, &[]).unwrap_or_else(|| id.to_owned())
}

fn with(texts: &Texts, id: &str, values: &[(&str, Value)]) -> String {
    texts.text(id, values).unwrap_or_else(|| id.to_owned())
}

fn name(raw: &str, texts: &Texts) -> (&'static str, Value) {
    ("name", Value::Text(texts.name(raw).into_owned()))
}

fn count(count: usize) -> (&'static str, Value) {
    ("count", Value::Number(count as f64))
}

/// Before the question of Windows: what it is for, and that it comes once (`service.md` 6.4).
pub(crate) fn explain(ask: &Ask, texts: &Texts) -> Question {
    let what = match ask.kind() {
        Kind::Service => "admin-explain-service",
        Kind::Startup => "admin-explain-startup",
    };
    Question {
        title: word(texts, "admin-explain-title"),
        text: with(
            texts,
            "admin-explain-text",
            &[("what", Value::Text(word(texts, what)))],
        ),
        go: word(texts, "admin-explain-go"),
    }
}

/// How many names stand in a sentence. The rest are counted.
const NAMES: usize = 4;

fn names(names: &[&str], texts: &Texts) -> String {
    let shown = names
        .iter()
        .take(NAMES)
        .map(|name| texts.name(name))
        .collect::<Vec<_>>()
        .join(", ");
    match names.len().saturating_sub(NAMES) {
        0 => shown,
        more => with(
            texts,
            "admin-names-more",
            &[("names", Value::Text(shown)), count(more)],
        ),
    }
}

/// The plan, before the service acts on it.
pub(crate) fn question(work: &Work, texts: &Texts) -> Option<Question> {
    let Work::Plan { ask, targets } = work else {
        return None;
    };
    let op = ask.word();
    let title = with(
        texts,
        &format!("admin-title-{op}"),
        &[name(ask.name(), texts)],
    );
    // The one that was asked for comes last; the others need it.
    let others: Vec<&str> = targets
        .split_last()
        .map(|(_, others)| others.iter().map(|target| target.name.as_str()).collect())
        .unwrap_or_default();
    let mut text = word(texts, &format!("admin-text-{op}"));
    if !others.is_empty() {
        let also = with(
            texts,
            &format!("admin-also-{op}"),
            &[
                count(others.len()),
                ("names", Value::Text(names(&others, texts))),
            ],
        );
        text = format!("{text} {also}");
    }
    Some(Question {
        title,
        text,
        go: word(texts, &format!("admin-go-{op}")),
    })
}

fn why(refusal: Refusal, texts: &Texts) -> String {
    word(
        texts,
        match refusal {
            Refusal::Critical => "admin-why-critical",
            Refusal::Protected => "admin-why-protected",
            Refusal::CoreWindows => "admin-why-core",
            Refusal::SecuritySoftware => "admin-why-security",
            Refusal::SelfTarget => "admin-why-self",
            Refusal::HostsServices => "admin-why-hosts",
            Refusal::TooMany => "admin-why-too-many",
            Refusal::Gone => "admin-why-gone",
            Refusal::IdentityChanged => "admin-why-changed",
            Refusal::NotAllowedByAcl => "admin-why-acl",
            Refusal::CheckFailed => "admin-why-unchecked",
        },
    )
}

pub(crate) fn missing(missing: Missing, texts: &Texts) -> String {
    word(
        texts,
        match missing {
            Missing::NotInstalled => "admin-missing-installed",
            Missing::NotThisCopy => "admin-missing-copy",
        },
    )
}

/// The line under the commands of a page: what is under way, what came of it, or on Services why there
/// is nothing to press.
pub(crate) fn note(admin: &Admin, page: Kind, texts: &Texts) -> Option<String> {
    let asked = match &admin.work {
        Work::Idle => None,
        Work::Asking(ask) | Work::Acting(ask) => Some(ask),
        Work::Plan { ask, .. } | Work::Done { ask, .. } | Work::Failed { ask, .. } => Some(ask),
    };
    if asked.is_some_and(|ask| ask.kind() != page) {
        return None;
    }
    let line = match &admin.work {
        Work::Idle if page == Kind::Service => return admin.missing.map(|why| missing(why, texts)),
        Work::Idle => return None,
        Work::Asking(_) if admin.grant == Grant::Asking => word(texts, "admin-approving"),
        Work::Asking(_) => word(texts, "admin-asking"),
        Work::Plan { .. } => return None,
        Work::Acting(ask) => with(
            texts,
            &format!("admin-acting-{}", ask.word()),
            &[name(ask.name(), texts)],
        ),
        Work::Done { ask, results } => done(ask, results, texts),
        Work::Failed { why: failure, .. } => match failure {
            Failure::NotApproved => word(texts, "admin-not-approved"),
            Failure::Missing(lack) => missing(*lack, texts),
            Failure::NoAnswer => word(texts, "admin-no-answer"),
            Failure::GrantEnded => word(texts, "admin-grant-ended"),
            Failure::Expired => word(texts, "admin-expired"),
            Failure::Lost => word(texts, "admin-lost"),
            Failure::Refused {
                name: who,
                why: refusal,
            } => with(
                texts,
                "admin-refused",
                &[name(who, texts), ("why", Value::Text(why(*refusal, texts)))],
            ),
        },
    };
    Some(line)
}

fn done(ask: &Ask, results: &[(String, Outcome)], texts: &Texts) -> String {
    let op = ask.word();
    let failed = results
        .iter()
        .find(|(_, outcome)| !matches!(outcome, Outcome::Done | Outcome::AlreadyGone));
    let Some((who, outcome)) = failed else {
        return match results.len().saturating_sub(1) {
            0 => with(
                texts,
                &format!("admin-done-{op}"),
                &[name(ask.name(), texts)],
            ),
            more => with(
                texts,
                &format!("admin-done-{op}-more"),
                &[name(ask.name(), texts), count(more)],
            ),
        };
    };
    let reason = match outcome {
        Outcome::Win32(code) => with(
            texts,
            "admin-why-error",
            &[("code", Value::Number(f64::from(*code)))],
        ),
        Outcome::TimedOut => word(texts, "admin-why-slow"),
        Outcome::Refused(refusal) => why(*refusal, texts),
        Outcome::Done | Outcome::AlreadyGone => String::new(),
    };
    with(
        texts,
        &format!("admin-not-{op}"),
        &[name(who, texts), ("why", Value::Text(reason))],
    )
}

#[cfg(test)]
mod tests;

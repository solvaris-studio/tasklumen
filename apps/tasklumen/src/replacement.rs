//! The switch "Open Tasklumen instead" in Settings: what Windows opens for its Task Manager, and
//! setup to change that (`service.md` 9.3, step E1).
//!
//! Setup does the work, with administrator rights and a window of its own. Before Windows asks for
//! them, the app looks for what a normal user can see and setup would refuse anyway, so that
//! nobody approves for nothing. Each step runs on a thread of its own: reading is quick, but setup
//! waits for the question of Windows. Nothing is read before Settings asks.

use parking_lot::Mutex;
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use tasklumen_ipc::names::{arg, exit, file, registry};
use tasklumen_ipc::win::error::Result;
use tasklumen_ipc::win::install::Install;
use tasklumen_ipc::win::registry::{Hive, Registry, Value};
use tasklumen_ipc::win::replacement::{self as ifeo, Obstacle};
use tasklumen_ipc::win::shell::{open_inbox, start::Start};
use tasklumen_ui::{Change, Hindrance, Opens, Replacement, ReplacementControl};

/// How long the launcher may take to show that it runs.
const SELF_CHECK: Duration = Duration::from_secs(10);
/// [`registry::STATE`] while ours is on.
const STATE_ON: u32 = 2;
/// The longest name of another tool that Settings shows.
const MOST_LETTERS: usize = 64;

/// The control that Settings uses.
#[derive(Debug)]
pub(crate) struct Control {
    shared: Arc<Shared>,
}

#[derive(Debug, Default)]
struct Shared {
    state: Mutex<State>,
    subscribers: Mutex<Vec<async_channel::Sender<()>>>,
}

#[derive(Debug, Default)]
struct State {
    now: Replacement,
    /// The value of another tool, as the user saw it named. Setup gives up only this one.
    shown: Option<Value>,
}

impl Shared {
    fn change(&self, change: impl FnOnce(&mut State)) {
        let changed = {
            let mut state = self.state.lock();
            let before = state.now.clone();
            change(&mut state);
            state.now != before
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

impl Control {
    pub(crate) fn new() -> Self {
        let now = Replacement {
            way_back: ifeo::repair_line(),
            ..Replacement::default()
        };
        let state = State { now, shown: None };
        Self {
            shared: Arc::new(Shared {
                state: Mutex::new(state),
                subscribers: Mutex::default(),
            }),
        }
    }
}

impl ReplacementControl for Control {
    fn now(&self) -> Replacement {
        self.shared.state.lock().now.clone()
    }

    fn subscribe(&self) -> async_channel::Receiver<()> {
        let (wake, receiver) = async_channel::bounded(1);
        self.shared.subscribers.lock().push(wake);
        receiver
    }

    fn look(&self) {
        let shared = self.shared.clone();
        in_background("replacement-look", move || {
            let read = read(&ThisPc::new());
            shared.change(|state| {
                // Setup is at work, and says what comes of it.
                if state.now.change != Some(Change::Running) {
                    read.apply(state);
                    state.now.change = None;
                }
            });
        });
    }

    fn set(&self, on: bool) {
        let mut shown = None;
        let mut starts = false;
        self.shared.change(|state| {
            starts = state.now.offered && state.now.change != Some(Change::Running);
            if starts {
                shown = state.shown.clone();
                state.now.change = Some(Change::Running);
            }
        });
        if !starts {
            return;
        }
        let shared = self.shared.clone();
        in_background("replacement", move || {
            let pc = ThisPc::new();
            let change = turn(&pc, on, shown.as_ref());
            let read = read(&pc);
            shared.change(|state| {
                read.apply(state);
                state.now.change = change;
            });
        });
    }

    fn open_task_manager(&self) {
        in_background("open-task-manager", || match open_inbox() {
            Ok(opened) => opened.wait(),
            Err(error) => eprintln!("Windows Task Manager could not be opened: {error}"),
        });
    }
}

fn in_background(name: &str, work: impl FnOnce() + Send + 'static) {
    if let Err(error) = thread::Builder::new().name(name.into()).spawn(work) {
        eprintln!("The thread {name} could not start: {error}");
    }
}

/// What the steps need of this PC. Tests have one of their own.
trait Pc {
    type Machine: Registry;

    /// Whether this program is the app of the installed copy.
    fn is_installed_copy(&self) -> bool;
    fn machine(&self) -> &Self::Machine;
    /// The first obstacle that a normal user can see. `agreed`: the value of another tool that
    /// the user agreed to give up.
    fn obstacle(&self, agreed: Option<&Value>) -> Result<Option<Obstacle>>;
    /// Whether the launcher runs for this user.
    fn launcher_runs(&self) -> bool;
    /// Runs setup with these words and waits for its end. `None`: it did not start or end.
    fn setup(&self, words: &[&str]) -> Option<u32>;
}

/// What was read, before it goes into the state.
struct Read {
    offered: bool,
    opens: Opens,
    other: Option<Value>,
}

impl Read {
    fn apply(self, state: &mut State) {
        state.now.offered = self.offered;
        state.now.opens = self.opens;
        state.shown = self.other;
    }
}

fn read(pc: &impl Pc) -> Read {
    let offered = ifeo::IS_OFFERED && pc.is_installed_copy();
    let (opens, other) = opens(pc.machine()).unwrap_or_else(|error| {
        eprintln!("What Windows opens as its Task Manager could not be read: {error}");
        // Who cannot read it cannot change it either.
        (Opens::Unknown, None)
    });
    Read {
        offered,
        opens,
        other,
    }
}

/// What Windows opens, and the value of another tool.
fn opens(machine: &impl Registry) -> Result<(Opens, Option<Value>)> {
    let state = machine.read(registry::REPLACEMENT, registry::STATE)?;
    let was_on = state.and_then(|state| state.as_number()) == Some(STATE_ON);
    Ok(match ifeo::Replacement::of(machine)? {
        ifeo::Replacement::Ours => (Opens::Tasklumen, None),
        ifeo::Replacement::Other(value) => (Opens::Other(tool(&value)), Some(value)),
        // Setup has not turned it off, so something else has removed it.
        ifeo::Replacement::None if was_on => (Opens::Removed, None),
        ifeo::Replacement::None => (Opens::TaskManager, None),
    })
}

/// Lets setup turn it on or off. How that ended; what Windows opens now is read afterwards.
fn turn(pc: &impl Pc, on: bool, shown: Option<&Value>) -> Option<Change> {
    let mut words = vec![arg::REPLACE.to_owned()];
    if on {
        match pc.obstacle(shown) {
            Ok(None) => {}
            // It has changed since the user saw it. Settings names the new one.
            Ok(Some(Obstacle::OtherTool(_))) => return Some(Change::Unchanged),
            Ok(Some(obstacle)) => return Some(Change::Hindered(hindrance(&obstacle))),
            // Setup looks again with its rights.
            Err(error) => eprintln!("The obstacles could not be read: {error}"),
        }
        if !pc.launcher_runs() {
            return Some(Change::Hindered(Hindrance::Blocked));
        }
        words.push(arg::ON.to_owned());
        if let Some(value) = shown {
            let Ok(agreed) = ifeo::fingerprint(value) else {
                return Some(Change::Unchanged);
            };
            words.push(arg::INSTEAD_OF.to_owned());
            words.push(agreed.iter().map(|byte| format!("{byte:02x}")).collect());
        }
    } else {
        words.push(arg::OFF.to_owned());
    }
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    match pc.setup(&words) {
        Some(exit::OK) => None,
        // Its window has said why, or nobody approved in Windows.
        _ => Some(Change::Unchanged),
    }
}

fn hindrance(obstacle: &Obstacle) -> Hindrance {
    match obstacle {
        Obstacle::SafeMode => Hindrance::SafeMode,
        Obstacle::UnusualPath => Hindrance::UnusualPath,
        Obstacle::PathFilter => Hindrance::PathFilter,
        Obstacle::Policy => Hindrance::Policy,
        Obstacle::AppLocker => Hindrance::AppLocker,
        // Only a question removes it; the caller has asked it.
        Obstacle::OtherTool(_) => Hindrance::PathFilter,
    }
}

/// The name of the program that a value of another tool starts. Other programs write it, so it
/// can be anything: what nobody can see goes, because some of it turns the letters after it
/// around, so that a name looks like another one.
fn tool(value: &Value) -> String {
    let text = value.as_text().unwrap_or_default();
    let text = text.trim();
    let program = match text.strip_prefix('"') {
        Some(quoted) => quoted.split('"').next().unwrap_or(quoted),
        // Lower case keeps the places of the letters.
        None => match text.to_ascii_lowercase().find(".exe") {
            Some(end) => &text[..end + ".exe".len()],
            None => text,
        },
    };
    let name = program.rsplit(['\\', '/']).next().unwrap_or(program);
    let is_visible = |letter: &char| {
        let is_mark = matches!(
            letter,
            '\u{61c}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}'
        );
        !letter.is_control() && !is_mark
    };
    let name: String = name.chars().filter(is_visible).take(MOST_LETTERS).collect();
    if name.trim().is_empty() {
        "?".to_owned()
    } else {
        name
    }
}

/// The real one.
struct ThisPc {
    machine: Hive,
}

impl ThisPc {
    fn new() -> Self {
        Self {
            machine: Hive::machine(),
        }
    }
}

impl Pc for ThisPc {
    type Machine = Hive;

    fn is_installed_copy(&self) -> bool {
        is_installed_copy()
    }

    fn machine(&self) -> &Hive {
        &self.machine
    }

    fn obstacle(&self, agreed: Option<&Value>) -> Result<Option<Obstacle>> {
        let install = Install::of_this_pc()?;
        let agreed = agreed.map(ifeo::fingerprint).transpose()?;
        let user = Hive::current_user();
        ifeo::obstacle(&self.machine, &user, &install, ifeo::safe_mode(), agreed)
    }

    fn launcher_runs(&self) -> bool {
        let run = || -> Result<Option<u32>> {
            let launcher = Install::of_this_pc()?.launcher();
            let launcher = Start::new(&launcher, &[arg::SELF_CHECK])?.run()?;
            launcher.wait(Some(SELF_CHECK))?;
            launcher.exit_code()
        };
        matches!(run(), Ok(Some(exit::OK)))
    }

    fn setup(&self, words: &[&str]) -> Option<u32> {
        // The setup of this version lies beside it.
        let setup = std::env::current_exe().ok()?.with_file_name(file::SETUP);
        let run = || -> Result<Option<u32>> {
            let setup = Start::new(&setup, words)?.run()?;
            // Windows asks for an administrator, and nobody knows how long the user thinks.
            setup.wait(None)?;
            setup.exit_code()
        };
        run().unwrap_or_else(|error| {
            eprintln!("Setup could not change Windows Task Manager: {error}");
            None
        })
    }
}

#[cfg(test)]
mod tests;

/// Whether this program is the app of the copy that setup installed for all users.
pub(crate) fn is_installed_copy() -> bool {
    let this = std::env::current_exe().ok();
    let install = Install::of_this_pc().ok();
    this.zip(install)
        .and_then(|(this, install)| install.version_of(&this, &[file::APP]))
        .is_some()
}

//! Whether a new version is out (`service.md` 11.2, `contracts.md` [C53]). Once a day, and only
//! after a yes of the user, the app asks GitHub on a thread of its own: never before the start is
//! settled, and never in the demo or in a measurement. Installing from the app comes later; until
//! then Settings points to setup on the page of the releases.
//!
//! The answer of the user lies in the settings. Without one there, the answer given to setup
//! counts: the value [`registry::UPDATE_CHECK`] in the entry of this copy in Settings > Apps.
//! Without either nothing is asked. A version without keys asks nobody anyway, so the question at
//! the first run comes with the first version that has keys.

use crate::{files, replacement, settings, uninstall};
use parking_lot::{Condvar, Mutex};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tasklumen_ipc::names::registry;
use tasklumen_ipc::win::registry::{Hive, Registry};
use tasklumen_ui::{Found, Updates, UpdatesControl};
use tasklumen_update::UpdateError;
use tasklumen_update::order::{Installed, Offer, Order};
use tasklumen_update::release::Channel;
use tasklumen_update::verify::{KEYS, revoked_from_bytes};
use tasklumen_update::win::{self as update, FetchError, Known, copy, store};
use windows::{
    Win32::{
        System::Com::{COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx},
        UI::{
            Shell::{SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW},
            WindowsAndMessaging::SW_SHOWNORMAL,
        },
    },
    core::{HSTRING, PCWSTR, w},
};

/// The first question waits this long after the start, in seconds: the window and the history come
/// first.
const AFTER_START: i64 = 2 * 60;
const DAY: i64 = 24 * 60 * 60;
/// After a question without an answer, the next one.
const RETRY: i64 = 60 * 60;
/// The page with every release.
const RELEASES: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/releases");
/// The folder in the data of the user for what this copy has seen.
const FOLDER: &str = "update";

/// The control that Settings uses.
#[derive(Debug, Default)]
pub(crate) struct Control {
    shared: Arc<Shared>,
}

#[derive(Debug, Default)]
struct Shared {
    state: Mutex<Updates>,
    subscribers: Mutex<Vec<async_channel::Sender<()>>>,
    news: Mutex<News>,
    wake: Condvar,
}

/// What the thread has to look at before its time has come.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct News {
    /// The answer of the user has changed.
    answer: bool,
    /// The user wants an answer now.
    ask: bool,
}

impl Shared {
    fn change(&self, change: impl FnOnce(&mut Updates)) {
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

    fn tell(&self, news: News) {
        let mut waiting = self.news.lock();
        waiting.answer |= news.answer;
        waiting.ask |= news.ask;
        self.wake.notify_all();
    }

    /// Waits for news, at most `seconds`, or for ever with `None`. Returns the news.
    fn wait(&self, seconds: Option<i64>) -> News {
        let mut news = self.news.lock();
        if *news == News::default() {
            match seconds {
                Some(seconds) => {
                    let seconds = u64::try_from(seconds).unwrap_or(0);
                    self.wake.wait_for(&mut news, Duration::from_secs(seconds));
                }
                None => self.wake.wait(&mut news),
            }
        }
        std::mem::take(&mut *news)
    }
}

impl Control {
    /// Begins to ask, on a thread of its own. Once the start is settled.
    pub(crate) fn settled(&self) {
        let shared = self.shared.clone();
        let spawned = thread::Builder::new()
            .name("updates".into())
            .spawn(move || {
                settings::load();
                let pc = ThisPc;
                let started = pc.now();
                let mut failed = None;
                let mut ask = false;
                loop {
                    let wait = step(&pc, &shared, started, &mut failed, ask);
                    ask = shared.wait(wait).ask;
                }
            });
        if let Err(error) = spawned {
            eprintln!("The thread for updates could not start: {error}");
        }
    }
}

impl UpdatesControl for Control {
    fn now(&self) -> Updates {
        self.shared.state.lock().clone()
    }

    fn subscribe(&self) -> async_channel::Receiver<()> {
        let (wake, receiver) = async_channel::bounded(1);
        self.shared.subscribers.lock().push(wake);
        receiver
    }

    fn allow(&self, on: bool) {
        settings::change(|settings| settings.updates.set_check(on));
        self.shared.change(|now| now.allowed = Some(on));
        self.shared.tell(News {
            answer: true,
            ask: false,
        });
    }

    fn check(&self) {
        self.shared.tell(News {
            answer: false,
            ask: true,
        });
    }

    fn open_releases(&self) {
        let opened = thread::Builder::new()
            .name("releases".into())
            .spawn(|| open_page(RELEASES));
        if let Err(error) = opened {
            eprintln!("The page of the releases could not be opened: {error}");
        }
    }
}

/// One look at what there is to do: asks if it is time and allowed, and says what was found.
/// Returns how many seconds to wait for news, `None` for ever. `ask`: the user wants an answer now.
fn step(
    pc: &impl Pc,
    shared: &Shared,
    started: i64,
    failed: &mut Option<i64>,
    ask: bool,
) -> Option<i64> {
    let allowed = pc.answer();
    let keys = pc.has_keys();
    shared.change(|now| {
        now.allowed = allowed;
        if !keys {
            now.found = Found::NoKeys;
        }
    });
    if !keys || allowed != Some(true) {
        return None;
    }
    let now = pc.now();
    let due = due(pc.checked(), *failed, started, now);
    if !ask && now < due {
        return Some(due.saturating_sub(now));
    }
    shared.change(|state| state.found = Found::Asking);
    let (found, answered) = found(pc.check(now), pc.is_from_scoop());
    if answered {
        pc.note_checked(now);
        *failed = None;
    } else {
        *failed = Some(now);
    }
    shared.change(|state| state.found = found);
    let due = due_after(answered, now);
    Some(due.saturating_sub(now))
}

/// When to ask next, in seconds since 1970. Once a day, never in the first minutes after the
/// start, and an hour after a question without an answer. A time in the future means a clock that
/// was wrong, so it counts as never.
fn due(checked: Option<i64>, failed: Option<i64>, started: i64, now: i64) -> i64 {
    let earliest = started.saturating_add(AFTER_START);
    let checked = checked.filter(|checked| *checked <= now);
    let mut due = checked.map_or(earliest, |checked| checked.saturating_add(DAY));
    if let Some(failed) = failed.filter(|failed| *failed <= now) {
        due = due.max(failed.saturating_add(RETRY));
    }
    due.max(earliest)
}

fn due_after(answered: bool, now: i64) -> i64 {
    now.saturating_add(if answered { DAY } else { RETRY })
}

/// The answer of the user: the one in the app, or else the one given to setup (1 yes, 0 no).
fn answer(in_app: Option<bool>, of_setup: Option<u32>) -> Option<bool> {
    in_app.or(match of_setup {
        Some(1) => Some(true),
        Some(0) => Some(false),
        _ => None,
    })
}

/// What Settings says about an answer, and whether it counts as the check of the day: only an
/// answer that was verified does. After any other the app asks again in an hour.
fn found(result: Result<(String, Offer), FetchError>, scoop: bool) -> (Found, bool) {
    let found = match result {
        Ok((version, Offer::Install)) if scoop => Found::Scoop(version),
        Ok((version, Offer::Install)) => Found::Newer(version),
        Ok((_, Offer::Refresh | Offer::Nothing)) => Found::Newest,
        Err(FetchError::Release(UpdateError::NoKeys)) => Found::NoKeys,
        Err(FetchError::Release(UpdateError::Expired)) => Found::Unconfirmed,
        Err(FetchError::Release(_)) => Found::Unverified,
        Err(FetchError::Server(_) | FetchError::Windows(_) | FetchError::Cancelled) => {
            Found::Unreachable
        }
    };
    let answered = matches!(found, Found::Newer(_) | Found::Scoop(_) | Found::Newest);
    (found, answered)
}

/// What the steps need of this PC. Tests have one of their own.
trait Pc {
    /// In seconds since 1970.
    fn now(&self) -> i64;
    fn has_keys(&self) -> bool;
    /// The answer of the user, see [`answer`].
    fn answer(&self) -> Option<bool>;
    fn checked(&self) -> Option<i64>;
    fn note_checked(&self, at: i64);
    fn is_from_scoop(&self) -> bool;
    /// Asks the server, and keeps what it answered if that counts. The version of the newest
    /// release, and what follows from it for this copy.
    fn check(&self, now: i64) -> Result<(String, Offer), FetchError>;
}

/// The real one.
struct ThisPc;

impl ThisPc {
    /// The hive with the entry of this copy in Settings > Apps. A portable copy has none.
    fn entry() -> Option<Hive> {
        if replacement::is_installed_copy() {
            Some(Hive::machine())
        } else if uninstall::is_copy_for_one_user() {
            Some(Hive::current_user())
        } else {
            None
        }
    }
}

impl Pc for ThisPc {
    fn now(&self) -> i64 {
        let since = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        i64::try_from(since.as_secs()).unwrap_or(i64::MAX)
    }

    fn has_keys(&self) -> bool {
        !KEYS.is_empty()
    }

    fn answer(&self) -> Option<bool> {
        let in_app = settings::current().updates.check();
        if in_app.is_some() {
            return in_app;
        }
        let of_setup = Self::entry()
            .and_then(|hive| {
                hive.number(registry::UNINSTALL, registry::UPDATE_CHECK)
                    .ok()
            })
            .flatten();
        answer(None, of_setup)
    }

    fn checked(&self) -> Option<i64> {
        settings::current().updates.checked()
    }

    fn note_checked(&self, at: i64) {
        settings::change(|settings| settings.updates.set_checked(at));
    }

    fn is_from_scoop(&self) -> bool {
        let program = std::env::current_exe().ok();
        let folder = program.as_deref().and_then(std::path::Path::parent);
        folder.is_some_and(|folder| copy::is_from_scoop(folder).unwrap_or(false))
    }

    fn check(&self, now: i64) -> Result<(String, Offer), FetchError> {
        let version = semver::Version::parse(env!("CARGO_PKG_VERSION"))
            .map_err(|_| FetchError::Release(UpdateError::Malformed))?;
        let channel = if version.pre.is_empty() {
            Channel::Stable
        } else {
            Channel::Beta
        };
        // Only the installed copy has what setup wrote: the newest release that proved itself
        // here, and the keys that a release of the recovery key declared invalid.
        let (mut order, mut revoked) = (Order::THIS_BUILD, Vec::new());
        if replacement::is_installed_copy() {
            let machine = Hive::machine();
            let read = |name| machine.read(registry::MACHINE, name).ok().flatten();
            if let Some(proven) = read(registry::MAX_SEQ)
                .as_ref()
                .and_then(|value| value.as_bytes())
                .and_then(Order::from_bytes)
            {
                order = order.max(proven);
            }
            if let Some(value) = read(registry::REVOKED_KEYS) {
                // Somebody has damaged the list, so every key may be on it.
                revoked = value
                    .as_bytes()
                    .and_then(revoked_from_bytes)
                    .ok_or(FetchError::Release(UpdateError::RevokedKey))?;
            }
        }
        let installed = Installed { version, order };
        let folder = files::folder().map(|folder| folder.join(FOLDER));
        let seen = folder
            .as_deref()
            .and_then(|folder| store::seen(folder).ok().flatten());
        let known = Known {
            channel,
            installed: &installed,
            seen: seen.as_ref(),
            revoked: &revoked,
        };
        let (release, offer) = update::check(known, now)?;
        if let Some(folder) = &folder
            && let Err(error) = store::keep(folder, &release)
        {
            eprintln!("What the update check found was not kept: {error}");
        }
        Ok((release.release().version.to_string(), offer))
    }
}

/// Opens a page of the web in the browser of the user.
fn open_page(address: &str) {
    let address = HSTRING::from(address);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpVerb: w!("open"),
        lpFile: PCWSTR(address.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    // SAFETY: this thread belongs to us and uses COM for nothing else. `info` and the texts it
    // points to live until the call returns.
    let result = unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
        ShellExecuteExW(&mut info)
    };
    if let Err(error) = result {
        eprintln!("The page of the releases could not be opened: {error}");
    }
}

#[cfg(test)]
mod tests;

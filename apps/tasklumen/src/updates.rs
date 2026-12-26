//! Whether a new version is out (`service.md` 11.2, `contracts.md` [C53]), and its install
//! (10.3). Once a day, and only after a yes of the user, the app asks GitHub on a thread of its
//! own: never before the start is settled, and never in the demo or in a measurement.
//!
//! The answer of the user lies in the settings. Without one there, the answer given to setup
//! counts: the value [`registry::UPDATE_CHECK`] in the entry of this copy in Settings > Apps.
//! Without either nothing is asked: who has a copy from before setup had this question, or a portable
//! one, turns the check on in Settings. A build without keys asks nobody at all.
//!
//! Only a click on Install downloads the newer version. In the copy that setup installed for all
//! users, the setup beside this app then checks the package again and puts it in place, after the
//! approval of Windows. It closes this app on the way. A copy for one user and a portable copy put
//! the package in place themselves ([`own`]). What such an exchange leaves, also one of setup, goes
//! at the start ([`exchanged`]).

mod exchanged;
mod own;

use crate::{files, replacement, settings, startup, uninstall};
use parking_lot::{Condvar, Mutex};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tasklumen_ipc::names::{arg, exit, file, registry};
use tasklumen_ipc::win::handle::Com;
use tasklumen_ipc::win::registry::{Hive, Registry};
use tasklumen_ipc::win::shell::start::Start;
use tasklumen_ui::{Found, Install, Installer, NotInstalled, Updates, UpdatesControl};
use tasklumen_update::UpdateError;
use tasklumen_update::order::{self, Installed, Offer, Order};
use tasklumen_update::release::{Channel, KeyId, Kind};
use tasklumen_update::verify::{KEYS, Verified, revoked_from_bytes, verify};
use tasklumen_update::win::{self as update, FetchError, Known, copy, store};
use windows::{
    Win32::UI::{
        Shell::{SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW},
        WindowsAndMessaging::SW_SHOWNORMAL,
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
/// The folder in the data of the user for what this copy has seen, and for its packages.
pub(crate) const FOLDER: &str = "update";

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
    /// The user has stopped the download.
    cancel: AtomicBool,
}

/// What the thread has to look at before its time has come.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct News {
    /// The answer of the user has changed.
    answer: bool,
    /// The user wants an answer now.
    ask: bool,
    /// The user has pressed Install.
    install: bool,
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
        waiting.install |= news.install;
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
        exchanged::settled();
        let shared = self.shared.clone();
        let spawned = thread::Builder::new()
            .name("updates".into())
            .spawn(move || {
                settings::load();
                let pc = ThisPc;
                pc.tidy();
                let mut memory = Memory::new(pc.now());
                let mut news = News::default();
                loop {
                    if news.install && install(&pc, &shared, &mut memory) {
                        news.ask = true;
                    }
                    let wait = step(&pc, &shared, &mut memory, news.ask);
                    news = shared.wait(wait);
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
        if !settings::change(|settings| settings.updates.set_check(on)) {
            return;
        }
        self.shared.change(|now| now.allowed = Some(on));
        self.shared.tell(News {
            answer: true,
            ..News::default()
        });
    }

    fn check(&self) {
        self.shared.tell(News {
            ask: true,
            ..News::default()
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

    fn install(&self) {
        self.shared.tell(News {
            install: true,
            ..News::default()
        });
    }

    fn cancel(&self) {
        self.shared.cancel.store(true, Ordering::Relaxed);
    }
}

/// What the thread knows from one step to the next.
#[derive(Debug)]
struct Memory<R> {
    /// When the thread began, in seconds since 1970.
    started: i64,
    /// When the last question without an answer was asked.
    failed: Option<i64>,
    /// The newer release that the last check found and Install downloads.
    offer: Option<R>,
    /// Its package, once it is here. Setup checks it again, so a second try needs no download.
    package: Option<PathBuf>,
}

impl<R> Memory<R> {
    fn new(started: i64) -> Self {
        Self {
            started,
            failed: None,
            offer: None,
            package: None,
        }
    }
}

/// One look at what there is to do: asks if it is time and allowed, and says what was found.
/// Returns how many seconds to wait for news, `None` for ever. `ask`: the user wants an answer now.
fn step<P: Pc>(pc: &P, shared: &Shared, memory: &mut Memory<P::Release>, ask: bool) -> Option<i64> {
    let allowed = pc.answer();
    let keys = pc.has_keys();
    let installs = pc.installer();
    shared.change(|now| {
        now.allowed = allowed;
        now.installs = installs;
        if !keys {
            now.found = Found::NoKeys;
        }
    });
    if !keys || allowed != Some(true) {
        return None;
    }
    let now = pc.now();
    let due = due(pc.checked(), memory.failed, memory.started, now);
    if !ask && now < due {
        return Some(due.saturating_sub(now));
    }
    shared.change(|state| state.found = Found::Asking);
    let scoop = pc.is_from_scoop();
    let (result, offer) = match pc.check(now) {
        Ok((release, version, offer)) => {
            let newer = offer == Offer::Install && !scoop;
            (Ok((version, offer)), newer.then_some(release))
        }
        Err(error) => (Err(error), None),
    };
    let (found, answered) = found(result, scoop);
    if answered {
        pc.note_checked(now);
        memory.failed = None;
    } else {
        memory.failed = Some(now);
    }
    // Perhaps another release: an install starts again from the beginning.
    memory.offer = offer;
    memory.package = None;
    shared.change(|state| {
        state.found = found;
        state.install = None;
    });
    let due = due_after(answered, now);
    Some(due.saturating_sub(now))
}

/// Downloads the newer release, once more if it came damaged, and lets setup install it, or puts it
/// in place of this copy. Returns whether to ask again, because setup found nothing to install.
fn install<P: Pc>(pc: &P, shared: &Shared, memory: &mut Memory<P::Release>) -> bool {
    let Some(release) = &memory.offer else {
        return false;
    };
    let Some(installer) = pc.installer() else {
        return false;
    };
    let package = match memory.package.clone() {
        Some(package) => package,
        None => {
            shared.cancel.store(false, Ordering::Relaxed);
            let mut damaged = false;
            loop {
                shared.change(|now| now.install = Some(Install::Downloading { percent: 0 }));
                let mut progress = |done: u64, all: u64| {
                    let percent = percent(done, all);
                    shared.change(|now| now.install = Some(Install::Downloading { percent }));
                    !shared.cancel.load(Ordering::Relaxed)
                };
                match pc.download(release, installer, &mut progress) {
                    Got::Package(package) => break package,
                    Got::Cancelled => {
                        shared.change(|now| now.install = None);
                        return false;
                    }
                    Got::Damaged if !damaged => damaged = true,
                    Got::Damaged => return failed(shared, NotInstalled::Damaged),
                    Got::Failed => return failed(shared, NotInstalled::Download),
                }
            }
        }
    };
    memory.package = Some(package.clone());
    if installer == Installer::App {
        shared.change(|now| now.install = Some(Install::Exchanging));
        // It returns only if the new version is not in place: otherwise this process has ended.
        let why = match pc.put_in_place(&package) {
            // The newest release has changed since the check.
            Placed::Again => {
                shared.change(|now| now.install = None);
                return true;
            }
            Placed::Damaged => {
                memory.package = None;
                NotInstalled::Damaged
            }
            Placed::NotExchanged => NotInstalled::Exchange,
            Placed::NotProven => NotInstalled::NotProven,
        };
        return failed(shared, why);
    }
    shared.change(|now| now.install = Some(Install::Setup));
    match pc.setup(&package) {
        // This app still runs, so setup has found nothing to install. Perhaps the newest release
        // has changed since the check.
        Some(exit::OK) => {
            shared.change(|now| now.install = None);
            true
        }
        Some(_) => failed(shared, NotInstalled::Setup),
        None => failed(shared, NotInstalled::NoSetup),
    }
}

fn failed(shared: &Shared, why: NotInstalled) -> bool {
    shared.change(|now| now.install = Some(Install::Failed(why)));
    false
}

/// How much of a download is there, from 0 to 100. Settings changes only when this does.
fn percent(done: u64, all: u64) -> u8 {
    let percent = u128::from(done) * 100 / u128::from(all.max(1));
    u8::try_from(percent.min(100)).unwrap_or(100)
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

/// What Settings says about an answer, and whether it counts as the check of the day. One that was
/// verified does, and so does "there is no such file": the server was reached, and asking it every
/// hour would not bring a release sooner. After any other the app asks again in an hour.
fn found(result: Result<(String, Offer), FetchError>, scoop: bool) -> (Found, bool) {
    let found = match result {
        Ok((version, Offer::Install)) if scoop => Found::Scoop(version),
        Ok((version, Offer::Install)) => Found::Newer(version),
        Ok((_, Offer::Refresh | Offer::Nothing)) => Found::Newest,
        Err(FetchError::Release(UpdateError::NoKeys)) => Found::NoKeys,
        Err(FetchError::Release(UpdateError::Expired)) => Found::Unconfirmed,
        Err(FetchError::Release(_)) => Found::Unverified,
        Err(FetchError::Server(404)) => Found::Unpublished,
        Err(FetchError::Server(_) | FetchError::Windows(_) | FetchError::Cancelled) => {
            Found::Unreachable
        }
    };
    let answered = matches!(
        found,
        Found::Newer(_) | Found::Scoop(_) | Found::Newest | Found::Unpublished
    );
    (found, answered)
}

/// How a download ended.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Got {
    /// It is there, and it matches its release.
    Package(PathBuf),
    Cancelled,
    /// It does not match its release. Nothing of it is kept.
    Damaged,
    /// No network, the server, or the disk.
    Failed,
}

/// Why a package is not in place of this copy. When it is, this process has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Placed {
    /// The release is not one to install any more: the time of its answer has passed.
    Again,
    /// It does not match a release of ours. It is deleted.
    Damaged,
    /// Nothing was changed.
    NotExchanged,
    /// The new version did not work, and this one is back.
    NotProven,
}

fn got(result: Result<PathBuf, FetchError>) -> Got {
    match result {
        Ok(package) => Got::Package(package),
        Err(FetchError::Cancelled) => Got::Cancelled,
        Err(FetchError::Release(_)) => Got::Damaged,
        Err(FetchError::Server(_) | FetchError::Windows(_)) => Got::Failed,
    }
}

/// What the steps need of this PC. Tests have one of their own.
trait Pc {
    /// A release that was checked, which the download needs.
    type Release;

    /// In seconds since 1970.
    fn now(&self) -> i64;
    fn has_keys(&self) -> bool;
    /// The answer of the user, see [`answer`].
    fn answer(&self) -> Option<bool>;
    fn checked(&self) -> Option<i64>;
    fn note_checked(&self, at: i64);
    fn is_from_scoop(&self) -> bool;
    /// Who puts a newer version in place of this copy, if anybody.
    fn installer(&self) -> Option<Installer>;
    /// Asks the server, and keeps what it answered if that counts. The newest release, its
    /// version, and what follows from it for this copy.
    fn check(&self, now: i64) -> Result<(Self::Release, String, Offer), FetchError>;
    /// Gets the package of `release` for `installer`. `progress` gets the bytes so far and all
    /// bytes, and returns whether to go on.
    fn download(
        &self,
        release: &Self::Release,
        installer: Installer,
        progress: &mut dyn FnMut(u64, u64) -> bool,
    ) -> Got;
    /// Lets the setup of this copy install the package, and waits for it. Its exit code, or `None`
    /// if it could not start.
    fn setup(&self, package: &Path) -> Option<u32>;
    /// Checks the package again and puts it in place of this copy, for [`Installer::App`]. Returns
    /// only if the new version is not in place.
    fn put_in_place(&self, package: &Path) -> Placed;
    /// Deletes the packages that are not newer than this version.
    fn tidy(&self);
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

    fn folder() -> Option<PathBuf> {
        files::folder().map(|folder| folder.join(FOLDER))
    }

    /// What this copy is, for the order of releases, and the keys that it may not trust.
    fn installed() -> Result<(Installed, Vec<KeyId>), FetchError> {
        let version = semver::Version::parse(env!("CARGO_PKG_VERSION"))
            .map_err(|_| FetchError::Release(UpdateError::Malformed))?;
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
        Ok((Installed { version, order }, revoked))
    }
}

impl Pc for ThisPc {
    type Release = Verified;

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
        if !settings::are_read() {
            // Perhaps the user said no in the app, so a yes to setup does not count.
            return None;
        }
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
        let folder = program.as_deref().and_then(Path::parent);
        folder.is_some_and(|folder| copy::is_from_scoop(folder).unwrap_or(false))
    }

    fn installer(&self) -> Option<Installer> {
        if self.is_from_scoop() {
            None
        } else if replacement::is_installed_copy() {
            Some(Installer::Setup)
        } else {
            exchanged::this_copy().map(|_| Installer::App)
        }
    }

    fn check(&self, now: i64) -> Result<(Verified, String, Offer), FetchError> {
        let (installed, revoked) = Self::installed()?;
        let channel = if installed.version.pre.is_empty() {
            Channel::Stable
        } else {
            Channel::Beta
        };
        let folder = Self::folder();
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
        let version = release.release().version.to_string();
        Ok((release, version, offer))
    }

    fn download(
        &self,
        release: &Verified,
        installer: Installer,
        progress: &mut dyn FnMut(u64, u64) -> bool,
    ) -> Got {
        let Some(folder) = Self::folder() else {
            return Got::Failed;
        };
        if let Err(error) = fs::create_dir_all(&folder) {
            eprintln!("The folder for the new version could not be made: {error}");
            return Got::Failed;
        }
        // A copy of the user gets the files of the portable one, without its marker.
        let kind = match installer {
            Installer::Setup => Kind::Installed,
            Installer::App => Kind::Portable,
        };
        let to = store::package(&folder, release, kind);
        let result = update::download(release, kind, &to, progress);
        if let Err(error) = &result {
            eprintln!("The new version was not downloaded: {error}");
        }
        got(result.map(|()| to))
    }

    fn setup(&self, package: &Path) -> Option<u32> {
        // Only the setup of this version judges the package (10.3, step 2), never the package
        // itself. It lies beside this app.
        let setup = std::env::current_exe().ok()?.with_file_name(file::SETUP);
        let package = package.to_str()?;
        let run = || -> tasklumen_ipc::win::error::Result<Option<u32>> {
            let setup = Start::new(&setup, &[arg::APPLY, arg::PACKAGE, package])?.run()?;
            // Windows asks for an administrator, and nobody knows how long the user thinks. If
            // setup installs the new version, it closes this app before it ends.
            setup.wait(None)?;
            setup.exit_code()
        };
        run().unwrap_or_else(|error| {
            eprintln!("Setup could not install the new version: {error}");
            None
        })
    }

    fn put_in_place(&self, package: &Path) -> Placed {
        let Some((folder, _)) = exchanged::this_copy() else {
            return Placed::NotExchanged;
        };
        // The file lay on the disk of the user since the check: it counts only what it says now.
        let opened = update::open(package).map_err(|error| error.to_string());
        let checked = opened.and_then(|package| {
            let (installed, revoked) = Self::installed().map_err(|error| error.to_string())?;
            let release = package
                .signed()
                .and_then(|signed| verify(&signed, &revoked))
                .map_err(|error| error.to_string())?;
            Ok((package, installed, release))
        });
        let (package, installed, release) = match checked {
            Ok(checked) => checked,
            Err(error) => {
                eprintln!("The package of the new version is not ours: {error}");
                return Placed::Damaged;
            }
        };
        match order::judge(&release, &installed, self.now()) {
            Ok(Offer::Install) => {}
            Ok(_) | Err(_) => return Placed::Again,
        }
        let payload = match release.payload(&package, Kind::Portable) {
            Ok(payload) => payload,
            Err(error) => {
                eprintln!("The package of the new version is not ours: {error}");
                return Placed::Damaged;
            }
        };
        let version = release.release().version.to_string();
        let desktop = own::ThisApp::default();
        match own::put_in_place(&desktop, &folder, payload.files(), &version) {
            own::Outcome::Proven | own::Outcome::Ends => startup::end_process(exit::OK),
            own::Outcome::NotExchanged => Placed::NotExchanged,
            own::Outcome::Back => Placed::NotProven,
        }
    }

    fn tidy(&self) {
        let (Some(folder), Ok((installed, _))) = (Self::folder(), Self::installed()) else {
            return;
        };
        if let Err(error) = store::tidy(&folder, &installed) {
            eprintln!("Old packages were not deleted: {error}");
        }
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
    // Some browsers open only with COM, the others also without it.
    let _com = Com::new();
    // SAFETY: `info` says how long it is, and the texts it points to end with a zero and live until
    // the call returns.
    let result = unsafe { ShellExecuteExW(&mut info) };
    if let Err(error) = result {
        eprintln!("The page of the releases could not be opened: {error}");
    }
}

#[cfg(test)]
mod tests;

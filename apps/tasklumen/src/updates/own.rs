//! A copy for one user and a portable copy put a newer version in place themselves (`service.md`
//! 11.6, P2 to P4): no setup lies beside them. The new files take the place of the old ones, and
//! this app steps aside for the new one. Only once that one has proven itself does this one end. If
//! it does not, it is ended, the old files come back, and this app takes its place again, with its
//! windows, its icon and the history.

use crate::{history, instance, settings, tray};
use std::cell::RefCell;
use std::path::Path;
use std::time::Duration;
use tasklumen_ipc::ids::ProcId;
use tasklumen_ipc::instance::AppStatus;
use tasklumen_ipc::names::file;
use tasklumen_ipc::win::error::Result;
use tasklumen_ipc::win::file::FileId;
use tasklumen_ipc::win::shell::{Speed, start_with_our_rights};
use tasklumen_update::package::PackedFile;
use tasklumen_update::win::exchange::Exchange;
use tasklumen_update::win::proof::{self, NotProven};
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowThreadProcessId, IsWindowVisible, SW_HIDE, SW_SHOW, ShowWindowAsync,
};
use windows::core::BOOL;

/// So long the history may take to write what is still in memory.
const HISTORY: Duration = Duration::from_secs(3);
const SETTINGS: Duration = Duration::from_secs(1);

/// What becomes of this app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Outcome {
    /// The new version works. This process ends now.
    Proven,
    /// The new files could not take the place of the old ones. Nothing was changed.
    NotExchanged,
    /// The new version did not work. The old files are back, and so is this app.
    Back,
    /// The same, but another program is the one Tasklumen now, so this one ends.
    Ends,
}

/// What a change of versions touches beyond the folder. Tests have one of their own.
pub(super) trait Desktop {
    /// Hides the windows and the icon, writes the settings and the history and lets go of its file,
    /// and gives up the place as the one Tasklumen. Returns what this app says about itself, for the
    /// proof of the new one (`contracts.md` C50).
    fn step_aside(&self) -> AppStatus;

    /// Starts the app of the new version and waits until it has proven itself. Returns its process
    /// too, if it started: one that does not work may still run.
    fn prove(
        &self,
        app: &Path,
        old: &AppStatus,
    ) -> (Option<ProcId>, std::result::Result<(), NotProven>);

    /// Ends the app of the new version, and the one Tasklumen if that is the new version too.
    fn end(&self, app: &Path, new: ProcId) -> Result<()>;

    /// Takes the place as the one Tasklumen again and the file of the history, and shows the
    /// windows and the icon. False: another program is the one now.
    fn come_back(&self) -> bool;
}

/// Puts `files`, those of `version`, in place of the files in `folder`, and lets the new version
/// prove itself.
pub(super) fn put_in_place(
    desktop: &impl Desktop,
    folder: &Path,
    files: &[PackedFile],
    version: &str,
) -> Outcome {
    let exchange = match Exchange::new(folder, files) {
        Ok(exchange) => exchange,
        Err(error) => {
            eprintln!("Version {version} could not take the place of this one: {error}");
            return Outcome::NotExchanged;
        }
    };
    let app = folder.join(file::APP);
    let old = desktop.step_aside();
    let (new, proven) = desktop.prove(&app, &old);
    let reason = match proven {
        Ok(()) => {
            // The new version tidies up once this process has ended.
            drop(exchange);
            return Outcome::Proven;
        }
        Err(reason) => reason,
    };
    eprintln!("Version {version} did not work here: {reason}");
    if let Some(new) = new
        && let Err(error) = desktop.end(&app, new)
    {
        eprintln!("Version {version} could not be ended: {error}");
    }
    if let Err(error) = exchange.undo() {
        // The next start of this copy goes on with it.
        eprintln!("Not all files of this version are back yet: {error}");
    }
    if desktop.come_back() {
        Outcome::Back
    } else {
        Outcome::Ends
    }
}

/// This app, on the desktop of its user.
#[derive(Default)]
pub(super) struct ThisApp {
    /// The windows that [`Desktop::step_aside`] has hidden.
    hidden: RefCell<Vec<HWND>>,
}

impl Desktop for ThisApp {
    fn step_aside(&self) -> AppStatus {
        let status = instance::status_now();
        let windows = our_windows();
        for window in &windows {
            // SAFETY: the window may have gone since, and then Windows refuses. Nothing waits for
            // the thread of the window.
            let _ = unsafe { ShowWindowAsync(*window, SW_HIDE) };
        }
        self.hidden.replace(windows);
        tray::step_aside();
        // The new version reads them.
        if !settings::finish(SETTINGS) {
            eprintln!("The settings were not saved in time.");
        }
        history::close(false, HISTORY);
        instance::release();
        status
    }

    fn prove(
        &self,
        app: &Path,
        old: &AppStatus,
    ) -> (Option<ProcId>, std::result::Result<(), NotProven>) {
        let mut id = None;
        let start = |words: &[&str]| {
            let process = start_with_our_rights(app, words, Speed::Normal)?;
            id = Some(process.id()?);
            Ok(process)
        };
        let result = proof::prove(start, |image| is_same_file(image, app), Some(old));
        (id, result)
    }

    fn end(&self, app: &Path, new: ProcId) -> Result<()> {
        proof::end(new, |image| is_same_file(image, app))
    }

    fn come_back(&self) -> bool {
        if !instance::take_back() {
            return false;
        }
        history::take_back();
        tray::come_back();
        for window in self.hidden.take() {
            // SAFETY: as above.
            let _ = unsafe { ShowWindowAsync(window, SW_SHOW) };
        }
        true
    }
}

/// The path of a running program may be another one to the same file.
fn is_same_file(one: &Path, other: &Path) -> bool {
    matches!((FileId::of_path(one), FileId::of_path(other)), (Ok(one), Ok(other)) if one == other)
}

/// The visible windows of this process: the main window, the small one of the tray, the widget.
fn our_windows() -> Vec<HWND> {
    unsafe extern "system" fn each(window: HWND, found: LPARAM) -> BOOL {
        // SAFETY: `found` points to the list below, which outlives the enumeration.
        let found = unsafe { &mut *(found.0 as *mut Vec<HWND>) };
        let mut pid = 0;
        // SAFETY: the number outlives the call.
        unsafe { GetWindowThreadProcessId(window, Some(&raw mut pid)) };
        // SAFETY: the call has no conditions.
        if pid == std::process::id() && unsafe { IsWindowVisible(window) }.as_bool() {
            found.push(window);
        }
        true.into()
    }
    let mut found = Vec::new();
    // SAFETY: the function has the right type, and the list outlives the call.
    let _ = unsafe { EnumWindows(Some(each), LPARAM(&raw mut found as isize)) };
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::fs;
    use tasklumen_ipc::bounded::BStr;
    use tasklumen_ipc::instance::{Input, Surface};

    const NEWER: &str = "0.1.0-beta.9";
    const HELP: &str = "tasklumen-help.dll";

    /// A desktop on which the new version proves itself, or not.
    struct Fake {
        proven: std::result::Result<(), NotProven>,
        started: Option<ProcId>,
        is_free: bool,
        calls: RefCell<Vec<&'static str>>,
        /// What the proof got from the old version.
        old: Cell<Option<Input>>,
    }

    impl Fake {
        fn new(proven: std::result::Result<(), NotProven>) -> Self {
            Self {
                proven,
                started: Some(ProcId { pid: 7, start: 1 }),
                is_free: true,
                calls: RefCell::new(Vec::new()),
                old: Cell::new(None),
            }
        }

        fn calls(&self) -> Vec<&'static str> {
            self.calls.borrow().clone()
        }
    }

    impl Desktop for Fake {
        fn step_aside(&self) -> AppStatus {
            self.calls.borrow_mut().push("aside");
            AppStatus {
                version: BStr::new("0.1.0-beta.8").unwrap(),
                processes: Input::Value,
                cpu: Input::Value,
                memory: Input::Value,
                surface: Surface::Visible,
                stretched: Default::default(),
                failed: Default::default(),
            }
        }

        fn prove(
            &self,
            app: &Path,
            old: &AppStatus,
        ) -> (Option<ProcId>, std::result::Result<(), NotProven>) {
            self.calls.borrow_mut().push("prove");
            // The new app is in place when it starts.
            assert_eq!(fs::read(app).unwrap(), b"new app");
            self.old.set(Some(old.cpu));
            (self.started, self.proven)
        }

        fn end(&self, _: &Path, new: ProcId) -> Result<()> {
            assert_eq!(Some(new), self.started);
            self.calls.borrow_mut().push("end");
            Ok(())
        }

        fn come_back(&self) -> bool {
            self.calls.borrow_mut().push("back");
            self.is_free
        }
    }

    /// A copy of the version before, and the files of the new one.
    fn copy() -> tempfile::TempDir {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join(file::APP), "old app").unwrap();
        fs::write(folder.path().join(HELP), "old help").unwrap();
        folder
    }

    fn files() -> [PackedFile<'static>; 2] {
        [
            PackedFile {
                name: file::APP,
                bytes: b"new app",
            },
            PackedFile {
                name: HELP,
                bytes: b"new help",
            },
        ]
    }

    fn app(folder: &tempfile::TempDir) -> Vec<u8> {
        fs::read(folder.path().join(file::APP)).unwrap()
    }

    #[test]
    fn a_new_version_that_proves_itself_stays() {
        let folder = copy();
        let desktop = Fake::new(Ok(()));
        let outcome = put_in_place(&desktop, folder.path(), &files(), NEWER);
        assert_eq!(outcome, Outcome::Proven);
        assert_eq!(desktop.calls(), ["aside", "prove"]);
        assert_eq!(desktop.old.get(), Some(Input::Value));
        assert_eq!(app(&folder), b"new app");
        let help = fs::read(folder.path().join(HELP)).unwrap();
        assert_eq!(help, b"new help");
    }

    #[test]
    fn a_new_version_that_does_not_work_goes_and_this_one_comes_back() {
        for reason in [NotProven::NoWindow, NotProven::NoData, NotProven::Ended(3)] {
            let folder = copy();
            let desktop = Fake::new(Err(reason));
            let outcome = put_in_place(&desktop, folder.path(), &files(), NEWER);
            assert_eq!(outcome, Outcome::Back, "{reason}");
            assert_eq!(desktop.calls(), ["aside", "prove", "end", "back"]);
            assert_eq!(app(&folder), b"old app");
            let mut names: Vec<_> = fs::read_dir(folder.path())
                .unwrap()
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .collect();
            names.sort();
            assert_eq!(
                names,
                [HELP, file::APP],
                "nothing of the new version is left"
            );
        }

        // It never started, so there is nothing to end. Meanwhile another program has become the
        // one Tasklumen.
        let folder = copy();
        let mut desktop = Fake::new(Err(NotProven::NoWindow));
        desktop.started = None;
        desktop.is_free = false;
        let outcome = put_in_place(&desktop, folder.path(), &files(), NEWER);
        assert_eq!(outcome, Outcome::Ends);
        assert_eq!(desktop.calls(), ["aside", "prove", "back"]);
        assert_eq!(app(&folder), b"old app");
    }

    #[test]
    fn files_that_cannot_take_their_place_change_nothing() {
        let folder = copy();
        // Somebody else has left a file of that name.
        fs::write(folder.path().join("tasklumen-help.dll.new"), "other").unwrap();
        let desktop = Fake::new(Ok(()));
        let outcome = put_in_place(&desktop, folder.path(), &files(), NEWER);
        assert_eq!(outcome, Outcome::NotExchanged);
        assert!(desktop.calls().is_empty(), "this app never stepped aside");
        assert_eq!(app(&folder), b"old app");
    }
}

//! Whoever asks for a task manager gets one. If this program cannot open its window, Windows Task
//! Manager opens instead, and no process stays behind without a window.

use parking_lot::{Condvar, Mutex};
use std::{
    panic,
    sync::{
        Once,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
use tasklumen_ipc::win::{
    handle::Com, registry::Hive, replacement::Replacement, shell::open_inbox,
};
use windows::{
    Win32::{
        Foundation::MAX_PATH,
        System::{
            SystemInformation::GetSystemDirectoryW,
            Threading::{
                GetCurrentProcess, GetPriorityClass, HIGH_PRIORITY_CLASS, NORMAL_PRIORITY_CLASS,
                SetPriorityClass, TerminateProcess,
            },
        },
        UI::{
            Shell::{SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW},
            WindowsAndMessaging::SW_SHOWNORMAL,
        },
    },
    core::{HSTRING, PCWSTR},
};

/// The exit code of a process that could not open its window.
const NO_WINDOW: u32 = 10;

/// After this time the user gets Windows Task Manager. Our start goes on.
const HELP_AFTER: Duration = Duration::from_secs(5);
/// After this time the start has failed, so that the next one begins from scratch.
const GIVE_UP_AFTER: Duration = Duration::from_secs(30);

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Starting,
    /// Windows Task Manager has to be opened.
    HelpWanted,
    HelpGiven,
    /// The window shows something.
    Settled,
}

static STAGE: Mutex<Stage> = Mutex::new(Stage::Starting);
static CHANGED: Condvar = Condvar::new();

/// Watches the start from now on, or a later opening of the window from the tray. Call it on the UI
/// thread, before anything that can fail.
///
/// `open_other` is what the user gets if our window does not come.
pub(crate) fn watch(open_other: fn()) {
    *STAGE.lock() = Stage::Starting;
    // Both threads exist from the beginning. Windows cannot start a thread while a driver hangs
    // during loading.
    let helper = thread::Builder::new()
        .name("start-helper".into())
        .spawn(move || {
            CHANGED.wait_while(&mut STAGE.lock(), |stage| *stage == Stage::Starting);
            if *STAGE.lock() == Stage::HelpWanted {
                open_other();
                advance(Stage::HelpWanted, Stage::HelpGiven);
            }
        });
    let watchdog = thread::Builder::new()
        .name("start-watchdog".into())
        .spawn(|| {
            if !wait_while(HELP_AFTER, |stage| stage == Stage::Starting) {
                advance(Stage::Starting, Stage::HelpWanted);
            }
            if !wait_while(GIVE_UP_AFTER - HELP_AFTER, |stage| stage != Stage::Settled) {
                end(NO_WINDOW, Ending::Windows);
            }
        });
    if let Err(error) = helper.and(watchdog) {
        // The start itself may still succeed.
        eprintln!("Nothing watches the start: {error}");
    }

    static HOOK: Once = Once::new();
    HOOK.call_once(|| {
        let ui_thread = thread::current().id();
        let report = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            report(info);
            if thread::current().id() == ui_thread && *STAGE.lock() != Stage::Settled {
                fail();
            }
        }));
    });
}

/// The high priority of this process comes from the launcher and ends with the start.
static HURRIES: AtomicBool = AtomicBool::new(false);

/// The launcher starts this program at high priority, because a PC that needs a task manager is busy
/// (`contracts.md` C30), and it always waits for the window (`--ready`). Any other high priority is
/// the choice of the user and stays. Once, at the beginning.
pub(crate) fn look_at_priority(launcher_waits: bool) {
    // SAFETY: the handle of the current process is always valid.
    let class = unsafe { GetPriorityClass(GetCurrentProcess()) };
    HURRIES.store(
        launcher_waits && class == HIGH_PRIORITY_CLASS.0,
        Ordering::Relaxed,
    );
}

/// With its window open this program must not take time from others. A start that fails needs no
/// such step, because the process ends.
fn back_to_normal_priority() {
    if !HURRIES.swap(false, Ordering::Relaxed) {
        return;
    }
    // SAFETY: as above.
    if let Err(error) = unsafe { SetPriorityClass(GetCurrentProcess(), NORMAL_PRIORITY_CLASS) } {
        eprintln!("Tasklumen stays at high priority: {error}");
    }
}

/// The window shows something. What goes wrong from now on is not a failed start.
pub(crate) fn settled() {
    *STAGE.lock() = Stage::Settled;
    CHANGED.notify_all();
    back_to_normal_priority();
}

/// Gives the user Windows Task Manager and ends this process.
pub(crate) fn fail() -> ! {
    advance(Stage::Starting, Stage::HelpWanted);
    wait_while(HELP_AFTER, |stage| stage == Stage::HelpWanted);
    end(NO_WINDOW, Ending::Windows)
}

/// Who ends the program.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ending {
    /// The user closed it.
    User,
    /// The user signs out, the PC shuts down, or setup replaces the program.
    Windows,
}

/// Saves the settings and the history and ends this process, within 3 seconds (`contracts.md` C49).
/// It runs once: whoever comes second waits until the process is gone.
pub(crate) fn end(code: u32, by: Ending) -> ! {
    static ENDING: Mutex<()> = Mutex::new(());
    let _once = ENDING.lock();
    let start = Instant::now();
    // "Quit" in the question at the first close changes a setting and ends the program at once. A
    // choice of the user counts for more than the last minutes of the history.
    if !crate::settings::finish(Duration::from_secs(1)) {
        eprintln!("The settings were not saved in time.");
    }
    let left = Duration::from_secs(3).saturating_sub(start.elapsed());
    crate::history::close(by == Ending::User, left);
    crate::tray::gone();
    end_process(code)
}

/// Ends this process at once. The usual way waits for every library to finish, and a graphics
/// driver that hangs would keep the process alive without a window.
pub(crate) fn end_process(code: u32) -> ! {
    // SAFETY: the handle of the current process is always valid.
    let _ = unsafe { TerminateProcess(GetCurrentProcess(), code) };
    std::process::abort()
}

pub(crate) fn open_windows_task_manager() {
    // While Windows opens Tasklumen in its place, a normal start would only bring Tasklumen again.
    // The launcher knows the way past it, and it is quick.
    if matches!(Replacement::of(&Hive::machine()), Ok(Replacement::Ours)) {
        match open_inbox() {
            Ok(opened) => return opened.wait(),
            Err(error) => eprintln!("Windows Task Manager could not be opened: {error}"),
        }
    }
    let mut folder = [0; MAX_PATH as usize];
    // SAFETY: the function writes at most as many characters as the buffer has.
    let length = unsafe { GetSystemDirectoryW(Some(&mut folder)) } as usize;
    let Some(folder) = folder.get(..length) else {
        return;
    };
    let program = HSTRING::from(format!("{}\\Taskmgr.exe", String::from_utf16_lossy(folder)));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpFile: PCWSTR(program.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    // Windows asks for COM on this thread. A program opens also without it.
    let _com = Com::new();
    // SAFETY: `info` says how long it is, and the text it points to ends with a zero and lives until
    // the call returns.
    let result = unsafe { ShellExecuteExW(&mut info) };
    if let Err(error) = result {
        eprintln!("Windows Task Manager could not be opened: {error}");
    }
}

/// Goes from one stage to the next, unless something else happened in the meantime.
fn advance(from: Stage, to: Stage) {
    let mut stage = STAGE.lock();
    if *stage == from {
        *stage = to;
        CHANGED.notify_all();
    }
}

/// Waits while `condition` holds. Returns whether it ended within the limit.
fn wait_while(limit: Duration, condition: impl Fn(Stage) -> bool) -> bool {
    let mut stage = STAGE.lock();
    !CHANGED
        .wait_while_for(&mut stage, |stage| condition(*stage), limit)
        .timed_out()
        || !condition(*stage)
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Threading::{BELOW_NORMAL_PRIORITY_CLASS, PROCESS_CREATION_FLAGS};

    #[test]
    fn only_the_high_priority_of_the_launcher_goes_back_to_normal() {
        let set = |class: PROCESS_CREATION_FLAGS| {
            // SAFETY: the handle of the current process is always valid.
            unsafe { SetPriorityClass(GetCurrentProcess(), class) }.unwrap();
        };
        let after_the_start = || {
            back_to_normal_priority();
            // SAFETY: as above.
            PROCESS_CREATION_FLAGS(unsafe { GetPriorityClass(GetCurrentProcess()) })
        };
        let (low, high) = (BELOW_NORMAL_PRIORITY_CLASS, HIGH_PRIORITY_CLASS);
        for (class, launcher_waits, then) in [
            (low, true, low),
            // `start /high`
            (high, false, high),
            (high, true, NORMAL_PRIORITY_CLASS),
        ] {
            set(class);
            look_at_priority(launcher_waits);
            assert_eq!(after_the_start(), then);
        }
        // A window that opens later changes nothing that the user has chosen since.
        set(high);
        assert_eq!(after_the_start(), high);
        set(NORMAL_PRIORITY_CLASS);
    }
}

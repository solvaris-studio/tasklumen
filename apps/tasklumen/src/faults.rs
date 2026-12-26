//! Starts that go wrong on request, so that tests can see what the user gets then.

use windows::Win32::System::Diagnostics::Debug::{SEM_NOGPFAULTERRORBOX, SetErrorMode};

/// Does what the variable `TASKLUMEN_START` says: `fails`, `hangs` or `panics`.
pub(crate) fn before_graphics() -> anyhow::Result<()> {
    match std::env::var("TASKLUMEN_START").as_deref() {
        Ok("fails") => anyhow::bail!("a simulated failure"),
        Ok("hangs") => loop {
            std::thread::park();
        },
        Ok("panics") => panic!("a simulated panic"),
        _ => Ok(()),
    }
}

/// The name of the entry of the one Tasklumen from the variable `TASKLUMEN_INSTANCE`, so that a
/// test never meets the Tasklumen of the user.
pub(crate) fn instance() -> Option<String> {
    std::env::var("TASKLUMEN_INSTANCE").ok()
}

/// Whether a test wants the icon in the tray, from the variable `TASKLUMEN_TRAY`.
pub(crate) fn tray() -> bool {
    std::env::var_os("TASKLUMEN_TRAY").is_some()
}

/// Whether the taskbar takes no icon: `TASKLUMEN_TRAY` is `refused`.
pub(crate) fn no_icon() -> bool {
    std::env::var_os("TASKLUMEN_TRAY").is_some_and(|value| value == "refused")
}

/// Whether the widget stays where another program fills the screen, from the variable
/// `TASKLUMEN_WIDGET`. A locked PC has such a window in front, and so may the one that runs the tests.
pub(crate) fn widget_stays() -> bool {
    std::env::var_os("TASKLUMEN_WIDGET").is_some_and(|value| value == "stays")
}

/// A contrast theme of the tokens, `hc-dark` or `hc-light`, from the variable `TASKLUMEN_CONTRAST`,
/// in place of that of Windows, so that a test can see one without changing a setting of Windows.
pub(crate) fn contrast() -> Option<String> {
    std::env::var("TASKLUMEN_CONTRAST").ok()
}

/// The language of the window from the variable `TASKLUMEN_LANGUAGE`, such as `he`, in place of the
/// display language of Windows.
pub(crate) fn language() -> Option<String> {
    std::env::var("TASKLUMEN_LANGUAGE").ok()
}

/// The folder for the files of the user from the variable `TASKLUMEN_DATA`, so that a test never
/// writes into the history of the user.
pub(crate) fn data() -> Option<std::path::PathBuf> {
    std::env::var_os("TASKLUMEN_DATA").map(Into::into)
}

/// Where reports about crashes go, from the variable `TASKLUMEN_REPORTS`.
pub(crate) fn reports() -> Option<String> {
    std::env::var("TASKLUMEN_REPORTS").ok()
}

/// Whether `TASKLUMEN_CRASH` asks for this end. Windows shows no window about it then.
fn is_to_crash(how: &str) -> bool {
    let asked = std::env::var_os("TASKLUMEN_CRASH").is_some_and(|value| value == how);
    if asked {
        // SAFETY: the function only changes how this process ends.
        unsafe { SetErrorMode(SEM_NOGPFAULTERRORBOX) };
    }
    asked
}

/// On the thread of the windows, once the start is settled: `TASKLUMEN_CRASH` is `panics`, or
/// `reader-panics` for a panic on another thread, after which the app goes on.
pub(crate) fn panic_after_start() {
    if is_to_crash("panics") {
        panic!("a simulated panic about {PRIVATE}");
    }
    if is_to_crash("reader-panics") {
        let reader = std::thread::spawn(|| panic!("a simulated panic about {PRIVATE}"));
        let _ = reader.join();
    }
}

/// What may never be in a report.
const PRIVATE: &str = r"Somebody, D:\Home\Somebody\letter.docx";

/// Once the setting for crash reports is known: `TASKLUMEN_CRASH` is `crashes`, `overflows`, or
/// `hangs` for a crash that never comes to its end.
pub(crate) fn crash_after_start() {
    if is_to_crash("crashes") || is_to_crash("hangs") {
        // SAFETY: Windows never puts anything at this address, so the program ends here. That is what
        // the test wants to see.
        unsafe { std::ptr::without_provenance_mut::<u8>(8).write_volatile(1) };
    }
    if is_to_crash("overflows") {
        overflow(1);
    }
}

/// The last step of a crash before Windows goes on: whether the app ends now. `hangs`: as if
/// something held it.
///
/// The error mode that [`is_to_crash`] sets is not enough. With several apps at once Windows asked
/// now and then all the same what to do about the crash, and waited for a click.
pub(crate) fn ends_the_crash() -> bool {
    while is_to_crash("hangs") {
        std::thread::sleep(std::time::Duration::from_secs(60));
    }
    is_to_crash("crashes") || is_to_crash("overflows")
}

fn overflow(depth: u64) -> u64 {
    let room = std::hint::black_box([depth; 512]);
    if depth == 0 {
        return 0;
    }
    overflow(depth.saturating_add(1)).wrapping_add(room[7])
}

/// The folder of a copy for one user from the variable `TASKLUMEN_PROGRAMS`, so that a test removes
/// a copy of its own.
pub(crate) fn programs() -> Option<std::path::PathBuf> {
    std::env::var_os("TASKLUMEN_PROGRAMS").map(Into::into)
}

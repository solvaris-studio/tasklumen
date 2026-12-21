//! Starts that go wrong on request, so that tests can see what the user gets then.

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
/// The folder of a copy for one user from the variable `TASKLUMEN_PROGRAMS`, so that a test removes
/// a copy of its own.
pub(crate) fn programs() -> Option<std::path::PathBuf> {
    std::env::var_os("TASKLUMEN_PROGRAMS").map(Into::into)
}

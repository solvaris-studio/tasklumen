//! Tasklumen can go on in the tray without a window, and the window comes back (`contracts.md` 12.6).
#![cfg(all(windows, feature = "fault-switches"))]

use std::cell::RefCell;
use std::fs::{self, File};
use std::process::{Child, Command};
use std::time::{Duration, Instant};
use tasklumen_ipc::instance::{AppReply, AppRequest, Surface};
use tasklumen_ipc::names::object;
use tasklumen_ipc::win::event::Event;
use tasklumen_ipc::win::instance::{Found, Running, find_at};
use tasklumen_ipc::win::random;
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_RETURN;
use windows::Win32::UI::Shell::{
    NIF_ICON, NIM_ADD, NIM_DELETE, NIN_SELECT, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, FindWindowExW, GetClientRect, GetWindowThreadProcessId,
    IDI_APPLICATION, IsWindowVisible, LoadIconW, PostMessageW, SPI_GETWORKAREA,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW, WINDOW_EX_STYLE, WINDOW_STYLE,
    WM_APP, WM_CLOSE, WM_KEYDOWN, WM_KEYUP,
};
use windows::core::{PCWSTR, w};

/// The app with an entry, files and an icon of its own.
struct App {
    name: String,
    files: tempfile::TempDir,
    child: RefCell<Child>,
}

impl App {
    fn start(name: &str, settings: &str, words: &[&str]) -> Self {
        Self::start_with("1", name, settings, words)
    }

    /// `tray`: what the variable `TASKLUMEN_TRAY` says.
    fn start_with(tray: &'static str, name: &str, settings: &str, words: &[&str]) -> Self {
        let name = format!(r"Local\Tasklumen.Test.{}.{name}", std::process::id());
        let files = tempfile::tempdir().unwrap();
        fs::write(files.path().join("settings.json"), settings).unwrap();
        let said = File::create(files.path().join("said.txt")).unwrap();
        let child = command(&name, files.path(), words)
            .env("TASKLUMEN_TRAY", tray)
            .stderr(said)
            .spawn()
            .unwrap();
        let child = RefCell::new(child);
        Self { name, files, child }
    }

    /// What a failed test has to tell: whether it still runs, and what it wrote.
    fn state(&self) -> String {
        let ended = self.child.borrow_mut().try_wait().unwrap();
        let said = fs::read_to_string(self.files.path().join("said.txt")).unwrap();
        let entry = find_at(&self.name);
        format!(
            "ended: {ended:?}, windows: {:?}, entry: {entry:?}, it said:\n{said}",
            self.windows()
        )
    }

    fn running(&self) -> Option<Running> {
        match find_at(&self.name) {
            Ok(Found::Running(running)) => Some(running),
            _ => None,
        }
    }

    fn surface(&self) -> Option<Surface> {
        let status = self
            .running()?
            .ask(&AppRequest::Status, Duration::from_secs(2));
        match status {
            Ok(AppReply::Status(status)) => Some(status.surface),
            _ => None,
        }
    }

    #[track_caller]
    fn comes_to(&self, surface: Surface) {
        let start = Instant::now();
        while self.surface() != Some(surface) {
            assert!(
                start.elapsed() < Duration::from_secs(30),
                "{surface:?} does not come, it is {:?}; {}",
                self.surface(),
                self.state()
            );
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    /// A second start, as from the Start menu. Returns once the window is there.
    fn ask_for_the_window(&self) {
        let nonce = random::nonce().unwrap();
        let ready = Event::create(&object::ready(nonce)).unwrap().event;
        let words = ["--ready", &nonce.to_string()];
        let code = command(&self.name, self.files.path(), &words)
            .status()
            .unwrap();
        assert_eq!(code.code(), Some(0));
        assert!(ready.wait(Duration::from_secs(20)).unwrap(), "no window");
    }

    /// The windows on the screen that belong to it.
    fn windows(&self) -> Vec<HWND> {
        let mut found = Vec::new();
        let mut last = None;
        // SAFETY: without names, the function looks at every window and only returns the next one.
        while let Ok(window) = unsafe { FindWindowExW(None, last, PCWSTR::null(), PCWSTR::null()) }
        {
            let mut process = 0;
            // SAFETY: the function writes one number. A window that is gone leaves it as it was.
            unsafe { GetWindowThreadProcessId(window, Some(&raw mut process)) };
            // SAFETY: the function only returns an answer.
            if process == self.child.borrow().id() && unsafe { IsWindowVisible(window) }.as_bool() {
                found.push(window);
            }
            last = Some(window);
        }
        found
    }

    /// The app says that the window is closed a moment before Windows takes it off the screen.
    #[track_caller]
    fn has_no_window(&self) {
        let start = Instant::now();
        while !self.windows().is_empty() {
            assert!(
                start.elapsed() < Duration::from_secs(5),
                "a window stays; {}",
                self.state()
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Returns the only window once it is there.
    #[track_caller]
    fn one_window(&self) -> HWND {
        let start = Instant::now();
        loop {
            if let [window] = self.windows()[..] {
                return window;
            }
            assert!(
                start.elapsed() < Duration::from_secs(10),
                "not one window; {}",
                self.state()
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// What Windows tells the hidden window of the icon after a click on it.
    fn click_the_icon(&self) {
        let mut last = None;
        loop {
            // SAFETY: the name is a constant that ends with a zero, and the function only returns the
            // next window that has it.
            let window =
                unsafe { FindWindowExW(None, last, w!("Tasklumen.Tray"), PCWSTR::null()) }.unwrap();
            let mut process = 0;
            // SAFETY: the function writes one number.
            unsafe { GetWindowThreadProcessId(window, Some(&raw mut process)) };
            if process == self.child.borrow().id() {
                let (message, what) = (WM_APP + 1, LPARAM(NIN_SELECT as isize));
                // SAFETY: the message has no pointer in it.
                unsafe { PostMessageW(Some(window), message, WPARAM(0), what) }.unwrap();
                return;
            }
            last = Some(window);
        }
    }

    /// What the X of the window does.
    fn close_the_window(&self) {
        let windows = self.windows();
        assert_eq!(windows.len(), 1, "{windows:?}");
        // SAFETY: the message has no pointer in it.
        unsafe { PostMessageW(Some(windows[0]), WM_CLOSE, WPARAM(0), LPARAM(0)) }.unwrap();
    }

    #[track_caller]
    fn ends(&self) -> Option<i32> {
        let start = Instant::now();
        loop {
            if let Some(status) = self.child.borrow_mut().try_wait().unwrap() {
                return status.code();
            }
            assert!(start.elapsed() < Duration::from_secs(20), "it does not end");
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        let _ = self.child.get_mut().kill();
    }
}

fn command(name: &str, files: &std::path::Path, words: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_tasklumen"));
    command
        .args(words)
        .env("TASKLUMEN_INSTANCE", name)
        .env("TASKLUMEN_DATA", files)
        .env("TASKLUMEN_TRAY", "1");
    command
}

/// Whether the taskbar takes an icon at all: a plain one of this test, which has nothing to do with the
/// code of the app. On the ARM64 machine of GitHub there is a taskbar, but it refuses every icon.
/// Everywhere else these tests need one that works.
fn the_taskbar_takes_icons() -> bool {
    // SAFETY: both texts are constants that end with a zero, and `STATIC` is a class of Windows.
    let window = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("STATIC"),
            PCWSTR::null(),
            WINDOW_STYLE::default(),
            0,
            0,
            0,
            0,
            None,
            None,
            None,
            None,
        )
    }
    .unwrap();
    let icon = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: window,
        uID: 1,
        uFlags: NIF_ICON,
        // SAFETY: the icon belongs to Windows and is never freed.
        hIcon: unsafe { LoadIconW(None, IDI_APPLICATION) }.unwrap(),
        ..NOTIFYICONDATAW::default()
    };
    let start = Instant::now();
    let mut takes = false;
    while !takes && start.elapsed() < Duration::from_secs(10) {
        // SAFETY: the description lives as long as the call.
        takes = unsafe { Shell_NotifyIconW(NIM_ADD, &raw const icon) }.as_bool();
        if !takes {
            std::thread::sleep(Duration::from_millis(500));
        }
    }
    // SAFETY: as above, and the window is ours.
    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &raw const icon);
        let _ = DestroyWindow(window);
    }
    assert!(
        takes || cfg!(target_arch = "aarch64"),
        "this test needs a taskbar that takes icons"
    );
    if !takes {
        eprintln!("The taskbar of this PC takes no icons, so the icon is not tested here.");
    }
    takes
}

#[test]
#[ignore = "opens a window and puts an icon into the tray; CI runs this"]
fn the_window_closes_into_the_tray_and_comes_back() {
    if !the_taskbar_takes_icons() {
        return;
    }
    let app = App::start("stays", r#"{ "tray": { "stay": true } }"#, &["--tray"]);
    app.comes_to(Surface::Hidden);
    app.has_no_window();
    // The history is kept also without a window.
    let start = Instant::now();
    while !app.files.path().join("history.db").exists() {
        assert!(start.elapsed() < Duration::from_secs(15), "no history");
        std::thread::sleep(Duration::from_millis(100));
    }

    for _ in 0..2 {
        app.ask_for_the_window();
        app.comes_to(Surface::Visible);
        app.close_the_window();
        app.comes_to(Surface::Hidden);
        app.has_no_window();
    }
    // Setup and the end of the session close it without a window.
    let running = app.running().unwrap();
    assert!(running.close(Duration::from_secs(10)).unwrap());
    assert_eq!(app.ends(), Some(0));
}

/// Left, top, right and bottom of what the window shows, and the same of the free part of the screen.
fn places(window: HWND) -> ([i32; 4], [i32; 4]) {
    let (mut inner, mut free, mut at) = (RECT::default(), RECT::default(), POINT::default());
    // SAFETY: Windows writes into the structures, and checks the window.
    unsafe {
        GetClientRect(window, &raw mut inner).unwrap();
        ClientToScreen(window, &raw mut at).unwrap();
        let area = Some((&raw mut free).cast());
        let flags = SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS::default();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, area, flags).unwrap();
    }
    (
        [at.x, at.y, at.x + inner.right, at.y + inner.bottom],
        [free.left, free.top, free.right, free.bottom],
    )
}

#[test]
#[ignore = "opens a window and puts an icon into the tray; CI runs this"]
fn a_click_on_the_icon_opens_the_small_window() {
    if !the_taskbar_takes_icons() {
        return;
    }
    // Longer than a double click and than the moment after the window closed.
    let pause = || std::thread::sleep(Duration::from_millis(1200));
    let app = App::start("quick", r#"{ "tray": { "stay": true } }"#, &["--tray"]);
    app.comes_to(Surface::Hidden);
    // The icon comes a moment after the answer to other programs.
    std::thread::sleep(Duration::from_secs(3));
    for _ in 0..2 {
        app.click_the_icon();
        let window = app.one_window();
        pause();
        let ([left, top, right, bottom], free) = places(window);
        assert!(
            left > free[0] && top > free[1] && right < free[2] && bottom < free[3],
            "{:?} is not inside {free:?}",
            [left, top, right, bottom]
        );
        assert!(right - left < 1000 && bottom - top > 100);
        // The next click closes it.
        app.click_the_icon();
        app.has_no_window();
        pause();
        app.has_no_window();
        assert_eq!(app.surface(), Some(Surface::Hidden));
    }
    // A double click opens the main window instead of the small one.
    app.click_the_icon();
    app.click_the_icon();
    app.comes_to(Surface::Visible);
    let main = app.one_window();
    pause();
    // With the main window open, the small one comes and goes in front of it.
    app.click_the_icon();
    let start = Instant::now();
    while app.windows().len() < 2 {
        assert!(start.elapsed() < Duration::from_secs(10), "{}", app.state());
        std::thread::sleep(Duration::from_millis(20));
    }
    pause();
    app.click_the_icon();
    assert_eq!(app.one_window(), main);
    assert_eq!(app.surface(), Some(Surface::Visible));
    app.close_the_window();
    app.comes_to(Surface::Hidden);
    app.has_no_window();
}

#[test]
#[ignore = "opens a window and puts an icon into the tray; CI runs this"]
fn the_first_close_only_asks() {
    if !the_taskbar_takes_icons() {
        return;
    }
    let app = App::start("asks", "{}", &[]);
    app.comes_to(Surface::Visible);
    // The icon comes a moment after the answer to other programs.
    std::thread::sleep(Duration::from_secs(3));
    app.close_the_window();
    std::thread::sleep(Duration::from_secs(2));
    assert_eq!(app.surface(), Some(Surface::Visible), "{}", app.state());
    let windows = app.windows();
    assert_eq!(windows.len(), 1);
    // Enter is the main answer: the window closes, and the next start does not ask again.
    for message in [WM_KEYDOWN, WM_KEYUP] {
        let key = WPARAM(usize::from(VK_RETURN.0));
        // SAFETY: the message has no pointer in it.
        unsafe { PostMessageW(Some(windows[0]), message, key, LPARAM(1)) }.unwrap();
    }
    app.comes_to(Surface::Hidden);
    let settings = fs::read_to_string(app.files.path().join("settings.json")).unwrap();
    assert!(settings.contains(r#""stay": true"#), "{settings}");
}

#[test]
#[ignore = "opens a window; CI runs this"]
fn who_wants_no_icon_quits_with_the_window() {
    let app = App::start("quits", r#"{ "tray": { "stay": false } }"#, &[]);
    app.comes_to(Surface::Visible);
    app.close_the_window();
    assert_eq!(app.ends(), Some(0));
    // A start only for the icon has nothing to do.
    let app = App::start("nothing", r#"{ "tray": { "stay": false } }"#, &["--tray"]);
    assert_eq!(app.ends(), Some(0));
}

/// Nobody could reach a program that has neither a window nor an icon.
#[test]
#[ignore = "opens a window; CI runs this"]
fn without_an_icon_it_quits_with_the_window() {
    for settings in [r#"{ "tray": { "stay": true } }"#, "{}"] {
        let app = App::start_with("refused", "refused", settings, &["--tray"]);
        app.comes_to(Surface::Hidden);
        app.ask_for_the_window();
        app.comes_to(Surface::Visible);
        app.close_the_window();
        assert_eq!(app.ends(), Some(0), "{settings}");
    }
}

//! Setup starts the app with `--uninstall` and waits until it ends. So it must never open its window
//! then, and end after one answer.
#![cfg(all(windows, feature = "fault-switches"))]

use std::path::Path;
use std::process::{Child, Command};
use std::time::{Duration, Instant};
use tasklumen_ipc::names::{arg, exit};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, GetWindowThreadProcessId, IDNO, IDYES, MESSAGEBOX_RESULT, PostMessageW,
    WM_COMMAND,
};
use windows::core::{PCWSTR, w};

/// Ends the program also when the test fails: its question would stay on the screen for ever.
struct Ends(Child);

impl Drop for Ends {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn start(files: &Path, words: &[&str]) -> Ends {
    let name = format!(r"Local\Tasklumen.Test.{}.uninstall", std::process::id());
    let app = Command::new(env!("CARGO_BIN_EXE_tasklumen"))
        .args(words)
        .env("TASKLUMEN_INSTANCE", name)
        .env("TASKLUMEN_DATA", files)
        .spawn();
    Ends(app.unwrap())
}

/// The question of this process. `#32770` is the class of every dialog of Windows.
fn question(process: u32) -> Option<HWND> {
    let mut last = None;
    // SAFETY: the name is a constant that ends with a zero. The function only returns a window.
    while let Ok(window) = unsafe { FindWindowExW(None, last, w!("#32770"), PCWSTR::null()) } {
        let mut owner = 0;
        // SAFETY: the function writes one number. A window that is gone leaves it as it was.
        unsafe { GetWindowThreadProcessId(window, Some(&raw mut owner)) };
        if owner == process {
            return Some(window);
        }
        last = Some(window);
    }
    None
}

fn within<T>(what: &str, mut look: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(found) = look() {
            return found;
        }
        assert!(start.elapsed() < Duration::from_secs(20), "{what}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn code_of(mut app: Ends, answer: Option<MESSAGEBOX_RESULT>) -> Option<u32> {
    if let Some(answer) = answer {
        let window = within("there is no question", || question(app.0.id()));
        let button = WPARAM(usize::try_from(answer.0).unwrap());
        // SAFETY: the message has no pointer in it.
        unsafe { PostMessageW(Some(window), WM_COMMAND, button, LPARAM(0)) }.unwrap();
    }
    let status = within("it does not end", || app.0.try_wait().unwrap());
    status.code().map(|code| code as u32)
}

#[test]
#[ignore = "opens a question on the screen; CI runs this"]
fn it_asks_once_and_ends() {
    let files = tempfile::tempdir().unwrap();
    let files = files.path().join("Tasklumen");
    // Nothing is there, so there is nothing to ask.
    let app = start(&files, &[arg::UNINSTALL]);
    assert_eq!(code_of(app, None), Some(exit::OK));

    std::fs::create_dir(&files).unwrap();
    std::fs::write(files.join("settings.json"), "{}").unwrap();
    std::fs::write(files.join("history.db"), "").unwrap();
    // Nobody is there to answer, so everything stays.
    let app = start(&files, &[arg::UNINSTALL, arg::SILENT]);
    assert_eq!(code_of(app, None), Some(exit::DATA_STAYS));
    let app = start(&files, &[arg::UNINSTALL]);
    assert_eq!(code_of(app, Some(IDNO)), Some(exit::DATA_STAYS));
    assert!(files.join("settings.json").exists() && files.join("history.db").exists());

    let app = start(&files, &[arg::UNINSTALL]);
    assert_eq!(code_of(app, Some(IDYES)), Some(exit::OK));
    assert!(!files.exists());
}

/// A copy for one user removes itself, here in a folder of the test: what Windows Settings starts
/// with its entry, as winget does it, without a question.
#[test]
fn a_copy_for_one_user_removes_itself() {
    use std::os::windows::fs::OpenOptionsExt;
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("Programs").join("Tasklumen");
    std::fs::create_dir_all(&folder).unwrap();
    let app = folder.join("tasklumen.exe");
    std::fs::copy(env!("CARGO_BIN_EXE_tasklumen"), &app).unwrap();
    for name in ["tl.exe", "license-mit.txt"] {
        std::fs::write(folder.join(name), name).unwrap();
    }
    let data = root.path().join("Data");
    std::fs::create_dir(&data).unwrap();
    std::fs::write(data.join("settings.json"), "{}").unwrap();
    let remove = || {
        let name = format!(r"Local\Tasklumen.Test.{}.own", std::process::id());
        let app = Command::new(&app)
            .args([arg::UNINSTALL, arg::SILENT])
            .env("TASKLUMEN_INSTANCE", name)
            .env("TASKLUMEN_DATA", &data)
            .env("TASKLUMEN_PROGRAMS", &folder)
            .spawn()
            .unwrap();
        code_of(Ends(app), None)
    };

    // A program uses a file of the copy, so the copy stays as it is.
    let held = std::fs::File::options()
        .read(true)
        .share_mode(0)
        .open(folder.join("tl.exe"))
        .unwrap();
    assert_eq!(remove(), Some(exit::NOT_REMOVED));
    drop(held);
    assert!(app.exists() && folder.join("tl.exe").exists());

    assert_eq!(remove(), Some(exit::OK));
    within("the copy is still there", || {
        (!folder.exists()).then_some(())
    });
    // Nobody was asked, so the settings and the history stay, and so does what is beside the copy.
    assert!(data.join("settings.json").exists());
    assert!(folder.parent().unwrap().exists());
}

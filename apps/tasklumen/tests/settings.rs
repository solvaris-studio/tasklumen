//! The file of the settings says what the user chose. A start that cannot read it records nothing and
//! leaves the file alone, and one that finds it damaged asks again before it records anything.
#![cfg(all(windows, feature = "fault-switches"))]

use std::fs::{self, File};
use std::os::windows::fs::OpenOptionsExt as _;
use std::path::PathBuf;
use std::process::{Child, Command};
use std::thread::sleep;
use std::time::{Duration, Instant};
use tasklumen_ipc::win::instance::{Found, find_at};

const OFF: &str = r#"{ "history": { "keep": false } }"#;
const DAMAGED: &str = r#"{ "history": { "keep": fal"#;

/// The app with an entry and a folder of its own.
struct App {
    name: String,
    data: tempfile::TempDir,
    said: tempfile::TempDir,
    child: Option<Child>,
}

impl App {
    fn new(name: &str, settings: &str) -> Self {
        let app = Self {
            name: format!(r"Local\Tasklumen.Test.{name}.{}", std::process::id()),
            data: tempfile::tempdir().unwrap(),
            said: tempfile::tempdir().unwrap(),
            child: None,
        };
        fs::write(app.file("settings.json"), settings).unwrap();
        app
    }

    fn file(&self, name: &str) -> PathBuf {
        self.data.path().join(name)
    }

    /// `words`: with `--tray` it opens no window. The taskbar takes no icon of it.
    fn start(&mut self, words: &[&str]) {
        let child = Command::new(env!("CARGO_BIN_EXE_tasklumen"))
            .args(words)
            .env("TASKLUMEN_INSTANCE", &self.name)
            .env("TASKLUMEN_DATA", self.data.path())
            .env("TASKLUMEN_TRAY", "refused")
            .stderr(File::create(self.said.path().join("said.txt")).unwrap())
            .spawn();
        self.child = Some(child.unwrap());
    }

    fn said(&self) -> String {
        fs::read_to_string(self.said.path().join("said.txt")).unwrap()
    }

    #[track_caller]
    fn waits_until(&self, what: impl Fn(&Self) -> bool) {
        let start = Instant::now();
        while !what(self) {
            let waited = start.elapsed() < Duration::from_secs(30);
            assert!(waited, "{:?}, it said:\n{}", self.names(), self.said());
            sleep(Duration::from_millis(100));
        }
    }

    /// What lies in its folder.
    fn names(&self) -> Vec<String> {
        let entries = fs::read_dir(self.data.path()).unwrap();
        let names = entries.map(|entry| entry.unwrap().file_name().into_string().unwrap());
        let mut names: Vec<_> = names.collect();
        names.sort();
        names
    }

    /// As when Windows ends it: what is not saved yet is saved now.
    #[track_caller]
    fn ends(&mut self) {
        let Ok(Found::Running(running)) = find_at(&self.name) else {
            panic!("it does not run, it said:\n{}", self.said());
        };
        assert!(running.close(Duration::from_secs(10)).unwrap());
        let status = self.child.as_mut().unwrap().wait().unwrap();
        assert_eq!(status.code(), Some(0));
    }
}

impl Drop for App {
    fn drop(&mut self) {
        if let Some(child) = &mut self.child {
            let _ = child.kill();
        }
    }
}

#[test]
fn a_file_that_cannot_be_read_stays_and_nothing_is_recorded() {
    let mut app = App::new("Locked", OFF);
    let file = app.file("settings.json");
    let mut alone = File::options();
    let held = alone.read(true).share_mode(0).open(&file).unwrap();
    app.start(&["--tray"]);
    app.waits_until(|app| {
        app.said().contains("The settings cannot be read") || app.file("history.db").exists()
    });
    // Time enough for whatever would come after that.
    sleep(Duration::from_secs(3));
    assert_eq!(app.names(), ["settings.json"]);
    app.ends();
    drop(held);
    assert_eq!(app.names(), ["settings.json"]);
    assert_eq!(fs::read_to_string(&file).unwrap(), OFF);
}

#[test]
fn after_a_damaged_file_nothing_is_recorded_before_a_window_has_said_so() {
    let mut app = App::new("Damaged", DAMAGED);
    app.start(&["--tray"]);
    app.waits_until(|app| {
        app.said().contains("The settings file is damaged") || app.file("history.db").exists()
    });
    // The history would open its file with the first reading.
    sleep(Duration::from_secs(5));
    assert_eq!(app.names(), ["settings.json"]);
    app.ends();
    let kept = fs::read_to_string(app.file("settings.json")).unwrap();
    assert_eq!(kept, DAMAGED);
}

#[test]
#[ignore = "opens a window; CI runs this"]
fn once_the_window_has_said_so_the_history_begins() {
    let mut app = App::new("Told", DAMAGED);
    app.start(&[]);
    app.waits_until(|app| app.file("history.db").exists());
    app.ends();
    let names = app.names();
    let aside = names.iter().find(|name| name.starts_with("settings.bad-"));
    let aside = aside.unwrap_or_else(|| panic!("{names:?}"));
    assert_eq!(fs::read_to_string(app.file(aside)).unwrap(), DAMAGED);
    let kept = fs::read_to_string(app.file("settings.json")).unwrap();
    assert!(kept.contains(r#""told": true"#), "{kept}");
    assert!(!kept.contains("waits"), "{kept}");
}

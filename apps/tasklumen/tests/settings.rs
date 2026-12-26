//! The file of the settings says what the user chose. A start that cannot read it records nothing and
//! leaves the file alone, and one that finds it damaged asks again before it records anything.
#![cfg(all(windows, feature = "fault-switches"))]

use std::fs::{self, File};
use std::net::TcpListener;
use std::os::windows::fs::OpenOptionsExt as _;
use std::path::PathBuf;
use std::process::{Child, Command};
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime};
use tasklumen_core::history::{HistoryRead as _, TimeRange};
use tasklumen_history::SqliteReader;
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
        self.start_with(words, &[]);
    }

    /// The same, with switches for faults.
    fn start_with(&mut self, words: &[&str], switches: &[(&str, &str)]) {
        let child = Command::new(env!("CARGO_BIN_EXE_tasklumen"))
            .args(words)
            .env("TASKLUMEN_INSTANCE", &self.name)
            .env("TASKLUMEN_DATA", self.data.path())
            .env("TASKLUMEN_TRAY", "refused")
            .envs(switches.iter().copied())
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

fn now() -> i64 {
    let since = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    since.unwrap().as_secs() as i64
}

/// The times of recording that the history holds.
fn runs(app: &App) -> Vec<TimeRange> {
    let always = TimeRange {
        start: 0,
        end: i64::MAX,
    };
    let reader = SqliteReader::open(&app.file("history.db")).unwrap();
    reader.runs(always)
}

/// Nothing of the time in which the history was off, or waited for the user, comes back.
#[track_caller]
fn begins_with(name: &str, settings: &str, clicks: &str) {
    let mut app = App::new(name, settings);
    app.start_with(&["--tray"], &[("TASKLUMEN_HISTORY", clicks)]);
    let last = clicks.rsplit(',').next().unwrap();
    app.waits_until(|app| app.said().contains(&format!("clicks: {last}.")));
    let clicked = now();
    sleep(Duration::from_secs(5));
    app.ends();
    let runs = runs(&app);
    assert_eq!(runs.len(), 1, "{runs:?}, clicked {clicked}");
    assert!(runs[0].start >= clicked - 1, "{runs:?}, clicked {clicked}");
}

#[test]
fn after_off_and_on_the_history_has_nothing_from_before() {
    begins_with("OffOn", "{}", "5,off,8,on");
}

#[test]
fn a_start_with_the_history_off_leaves_nothing_for_later() {
    begins_with("StartOff", OFF, "10,on");
}

#[test]
fn a_history_that_waited_begins_when_the_user_was_told() {
    begins_with("Waited", DAMAGED, "10,told");
}

/// While the history waits, what an earlier start recorded is still there, and a deletion that the
/// user has confirmed deletes it.
#[test]
fn a_history_that_waits_adds_nothing_and_can_be_deleted() {
    let mut app = App::new("Old", "{}");
    app.start(&["--tray"]);
    app.waits_until(|app| app.file("history.db").exists());
    sleep(Duration::from_secs(4));
    app.ends();
    let old = runs(&app);
    assert_eq!(old.len(), 1, "{old:?}");

    fs::write(app.file("settings.json"), DAMAGED).unwrap();
    app.start(&["--tray"]);
    app.waits_until(|app| app.said().contains("The settings file is damaged"));
    sleep(Duration::from_secs(5));
    app.ends();
    assert_eq!(runs(&app), old);

    fs::write(app.file("settings.json"), DAMAGED).unwrap();
    app.start_with(&["--tray"], &[("TASKLUMEN_HISTORY", "delete")]);
    app.waits_until(|app| app.said().contains("The settings file is damaged"));
    sleep(Duration::from_secs(5));
    app.ends();
    assert_eq!(runs(&app), []);
}

/// "Off" deletes what an earlier start recorded, also if "On" follows at once and the old file is
/// still being opened.
#[test]
fn off_deletes_the_old_history_also_if_on_follows_at_once() {
    let mut app = App::new("OldOffOn", "{}");
    app.start(&["--tray"]);
    app.waits_until(|app| app.file("history.db").exists());
    sleep(Duration::from_secs(4));
    app.ends();
    assert_eq!(runs(&app).len(), 1);

    fs::write(app.file("settings.json"), DAMAGED).unwrap();
    let switches = [
        ("TASKLUMEN_HISTORY", "5,off,on"),
        ("TASKLUMEN_DISK", "slow"),
    ];
    app.start_with(&["--tray"], &switches);
    app.waits_until(|app| app.said().contains("clicks: on."));
    let clicked = now();
    let said = app.said();
    let opens = said.find("The history opens slowly.");
    assert!(
        opens.is_some() && opens < said.find("clicks: off."),
        "{said}"
    );
    sleep(Duration::from_secs(13));
    app.ends();
    let runs = runs(&app);
    assert_eq!(runs.len(), 1, "{runs:?}, clicked {clicked}");
    assert!(runs[0].start >= clicked - 1, "{runs:?}, clicked {clicked}");
}

/// The file agrees with the last click, however quickly they came.
#[test]
fn after_off_on_and_off_there_is_no_file() {
    for clicks in ["5,off,on,off,1", "5,off,on,off,on,off,1"] {
        let mut app = App::new("OffOnOff", "{}");
        app.start_with(&["--tray"], &[("TASKLUMEN_HISTORY", clicks)]);
        app.waits_until(|app| app.said().contains("clicks: 1."));
        sleep(Duration::from_secs(5));
        app.ends();
        let names = app.names();
        let is_history = |name: &String| name.starts_with("history");
        assert!(!names.iter().any(is_history), "{clicks}: {names:?}");
    }
}

/// Another program holds the file while the user turns the history off. The end tries once more.
#[test]
fn a_change_that_could_not_be_saved_is_saved_at_the_end() {
    const FILE_SHARE_READ: u32 = 1;
    let mut app = App::new("Held", r#"{ "history": { "told": true } }"#);
    let mut reads = File::options();
    let reads = reads.read(true).share_mode(FILE_SHARE_READ);
    let held = reads.open(app.file("settings.json")).unwrap();
    app.start_with(&["--tray"], &[("TASKLUMEN_HISTORY", "5,off")]);
    app.waits_until(|app| app.said().contains("The settings were not saved"));
    drop(held);
    let kept = fs::read_to_string(app.file("settings.json")).unwrap();
    assert!(!kept.contains(r#""keep": false"#), "{kept}");
    app.ends();
    let kept = fs::read_to_string(app.file("settings.json")).unwrap();
    assert!(kept.contains(r#""keep": false"#), "{kept}");
}

/// The end does not wait until a busy disk has the last change, and the change is not lost.
#[test]
fn the_last_change_is_saved_also_while_the_disk_hangs() {
    // The end of this pause is over, so the start takes it out.
    let paused = r#"{ "history": { "told": true, "paused_until": 1 } }"#;
    let mut app = App::new("Disk", paused);
    app.start_with(&["--tray"], &[("TASKLUMEN_DISK", "hangs")]);
    app.waits_until(|app| app.file("settings.json.new").exists());
    app.ends();
    let kept = fs::read_to_string(app.file("settings.json")).unwrap();
    assert!(!kept.contains("paused_until"), "{kept}");
    assert!(kept.contains(r#""told": true"#), "{kept}");
}

/// A report about a crash waits until the choice of the user can be read. After a damaged file the
/// choice is "never" again.
#[test]
fn without_a_known_choice_no_crash_report_is_sent() {
    const REPORT: &str =
        r#"{"format":1,"version":"0.1.0","arch":"x64","windows":"26100.4652","module":"other"}"#;
    let always = r#"{ "crash_reports": { "send": "always" } }"#;
    for (name, settings, left) in [
        ("CrashLocked", always, Some(REPORT)),
        ("CrashDamaged", &always[..always.len() - 1], None),
    ] {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        server.set_nonblocking(true).unwrap();
        let address = format!("https://{}/v1/crashes", server.local_addr().unwrap());
        let mut app = App::new(name, settings);
        fs::write(app.file("crash.json"), REPORT).unwrap();
        let mut alone = File::options();
        let held = left.map(|_| {
            let alone = alone.read(true).share_mode(0);
            alone.open(app.file("settings.json")).unwrap()
        });
        app.start_with(&["--tray"], &[("TASKLUMEN_REPORTS", &address)]);
        app.waits_until(|app| {
            app.said().contains("The settings cannot be read")
                || app.said().contains("The settings file is damaged")
        });
        sleep(Duration::from_secs(5));
        app.ends();
        drop(held);
        assert!(server.accept().is_err(), "{name}: something was sent");
        let kept = fs::read_to_string(app.file("crash.json")).ok();
        assert_eq!(kept.as_deref(), left, "{name}");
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

//! What a crash leaves on the disk: the version, the version of Windows and the place in the code,
//! only if there is a server for reports and the user has not said "never" (`PRIVACY.md`).
#![cfg(all(windows, feature = "fault-switches"))]

use std::fs;
use std::net::TcpListener;
use std::path::Path;
use std::process::{Child, Command, ExitStatus};
use std::time::{Duration, Instant};
use tasklumen_ipc::instance::{AppReply, AppRequest};
use tasklumen_ipc::win::instance::{Found, find_at};
use tasklumen_update::report::{Arch, Module, Place, Report, Version};

/// Nobody listens there, so nothing is ever sent.
const SERVER: &str = "https://127.0.0.1:9/v1/crashes";

/// The app with an entry and files of its own, and without a window: it goes into the tray, where a
/// test gets no icon.
struct App {
    name: String,
    files: tempfile::TempDir,
    child: Child,
}

impl App {
    /// `choice`: what the settings say about crash reports. `end`: how the app is to end.
    fn start(name: &str, server: Option<&str>, choice: &str, end: &str) -> Self {
        let files = tempfile::tempdir().unwrap();
        Self::start_in(files, name, server, choice, end)
    }

    fn start_in(
        files: tempfile::TempDir,
        name: &str,
        server: Option<&str>,
        choice: &str,
        end: &str,
    ) -> Self {
        let name = format!(r"Local\Tasklumen.Test.Crash.{}.{name}", std::process::id());
        let settings = format!(r#"{{ "crash_reports": {{ "send": "{choice}" }} }}"#);
        fs::write(files.path().join("settings.json"), settings).unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_tasklumen"));
        command
            .arg("--tray")
            .env("TASKLUMEN_INSTANCE", &name)
            .env("TASKLUMEN_DATA", files.path())
            .env("TASKLUMEN_TRAY", "refused")
            .env("TASKLUMEN_CRASH", end)
            .env_remove("TASKLUMEN_REPORTS");
        if let Some(server) = server {
            command.env("TASKLUMEN_REPORTS", server);
        }
        let child = command.spawn().unwrap();
        Self { name, files, child }
    }

    fn ends(&mut self) -> ExitStatus {
        let start = Instant::now();
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                return status;
            }
            assert!(start.elapsed() < Duration::from_secs(60), "it goes on");
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Closes it as Windows does at a sign-out, once it answers.
    fn close(&mut self) {
        let start = Instant::now();
        loop {
            if let Ok(Found::Running(running)) = find_at(&self.name)
                && let Ok(AppReply::Status(_)) =
                    running.ask(&AppRequest::Status, Duration::from_secs(2))
            {
                assert!(running.close(Duration::from_secs(10)).unwrap());
                break;
            }
            assert!(start.elapsed() < Duration::from_secs(60), "no answer");
            std::thread::sleep(Duration::from_millis(50));
        }
        assert_eq!(self.ends().code(), Some(0));
    }

    fn record(&self) -> Option<String> {
        record(self.files.path())
    }
}

/// Also when the test fails.
impl Drop for App {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn record(folder: &Path) -> Option<String> {
    fs::read_to_string(folder.join("crash.json")).ok()
}

/// The record holds what it may, and nothing of the text of the panic or of this PC.
fn read(record: &str) -> Report {
    let report = Report::parse(record).unwrap_or_else(|| panic!("no report: {record}"));
    assert_eq!(Some(report.program.version), Version::this());
    assert_eq!(Some(report.program.arch), Arch::this());
    assert!(report.program.windows.build >= 19_045, "{record}");
    let user = std::env::var("USERNAME").unwrap_or_default();
    let pc = std::env::var("COMPUTERNAME").unwrap_or_default();
    for private in ["Somebody", "letter", "simulated", &user, &pc] {
        // A short name can be a part of a word that has nothing to do with it.
        if private.len() > 5 {
            assert!(!record.contains(private), "{private} is in {record}");
        }
    }
    report
}

#[test]
fn a_panic_leaves_its_place_and_not_its_text() {
    let mut app = App::start("Panic", Some(SERVER), "ask", "panics");
    assert!(!app.ends().success());
    let report = read(&app.record().expect("a record"));
    // The panic itself, not the place where it could not go on.
    assert!(matches!(report.place, Place::Code { .. }), "{report}");
    let place = r#""file":"apps/tasklumen/src/faults.rs""#;
    assert!(report.to_string().contains(place), "{report}");
}

#[test]
fn a_crash_leaves_its_distance_from_the_start_of_the_program() {
    for end in ["crashes", "overflows"] {
        let mut app = App::start(end, Some(SERVER), "always", end);
        assert!(!app.ends().success());
        let report = read(&app.record().unwrap_or_else(|| panic!("{end}: no record")));
        let Place::Module { module, offset } = report.place else {
            panic!("{end}: {report}");
        };
        assert_eq!(module, Module::Tasklumen, "{end}");
        assert!(offset > 0);
    }
}

#[test]
fn a_crash_leaves_nothing_after_never() {
    let mut app = App::start("Never", Some(SERVER), "never", "crashes");
    assert!(!app.ends().success());
    assert_eq!(app.record(), None);
}

#[test]
fn a_crash_leaves_nothing_without_a_server() {
    let mut app = App::start("NoServer", None, "always", "panics");
    assert!(!app.ends().success());
    assert_eq!(app.record(), None);
}

#[test]
fn a_reader_that_panics_does_not_end_the_app_and_leaves_nothing() {
    let mut app = App::start("Reader", Some(SERVER), "always", "reader-panics");
    app.close();
    assert_eq!(app.record(), None);
}

/// Only "always" goes to the server without a question. What did not arrive stays for the next start,
/// and "never" deletes it.
#[test]
fn the_next_start_does_what_the_user_chose() {
    let text =
        r#"{"format":1,"version":"0.1.0","arch":"x64","windows":"26100.4652","module":"other"}"#;
    for (choice, sends, left) in [
        ("never", false, None),
        ("ask", false, Some(text)),
        ("always", true, Some(text)),
    ] {
        // It takes a connection and says nothing, so no report arrives.
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        server.set_nonblocking(true).unwrap();
        let address = format!("https://{}/v1/crashes", server.local_addr().unwrap());
        let files = tempfile::tempdir().unwrap();
        let path = files.path().join("crash.json");
        fs::write(&path, text).unwrap();
        let name = format!("Next.{choice}");
        let mut app = App::start_in(files, &name, Some(&address), choice, "");
        let start = Instant::now();
        let mut came = false;
        while (sends && !came) || (left.is_none() && path.exists()) {
            came |= server.accept().is_ok();
            assert!(start.elapsed() < Duration::from_secs(60), "{choice}");
            std::thread::sleep(Duration::from_millis(50));
        }
        app.close();
        came |= server.accept().is_ok();
        assert_eq!(came, sends, "{choice}");
        assert_eq!(app.record().as_deref(), left, "{choice}");
    }
}

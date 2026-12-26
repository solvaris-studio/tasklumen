//! The app that somebody starts as administrator. That needs administrator rights, and it opens the
//! one Tasklumen of the user, so this runs on a disposable machine and nowhere else.
#![cfg(windows)]

use std::fs;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};
use tasklumen_ipc::names::{file, object};
use tasklumen_ipc::win::event::Event;
use tasklumen_ipc::win::folders::program_files;
use tasklumen_ipc::win::instance::{Found, Running, find};
use tasklumen_ipc::win::process::Process;
use tasklumen_ipc::win::random;
use tasklumen_ipc::win::shell::{self, Shell};
use tasklumen_ipc::win::testing::{self, NormalUser, only_on_a_disposable_machine};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Security::TOKEN_ACCESS_MASK;
use windows::Win32::System::Threading::{
    GetPriorityClass, HIGH_PRIORITY_CLASS, NORMAL_PRIORITY_CLASS,
};

/// Long enough on a busy PC.
const LONG: Duration = Duration::from_secs(60);

/// A program of the app. Whatever happens in the test, none of its processes stays behind.
struct App(PathBuf);

impl Drop for App {
    fn drop(&mut self) {
        for process in testing::running(&self.0) {
            let _ = process.terminate(1);
            let _ = process.wait(Some(LONG));
        }
    }
}

impl App {
    /// As the launcher does, at high priority. Nothing of it holds the output of this test, for
    /// which cargo waits.
    fn start(&self, words: &[&str]) -> Child {
        let mut app = Command::new(&self.0);
        app.args(words)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(HIGH_PRIORITY_CLASS.0);
        app.spawn().unwrap()
    }

    /// Starts it as administrator, once as the launcher does and then again, and closes it.
    /// `keeps`: it has to go on with our rights.
    fn open_and_close(&self, keeps: bool) {
        let nonce = random::nonce().unwrap();
        let ready = Event::create(&object::ready(nonce)).unwrap().event;
        let mut first = self.start(&["--page", "processes", "--ready", &nonce.to_string()]);
        assert!(ready.wait(LONG).unwrap(), "no window");

        let app = running();
        let facts = app.process.token(TOKEN_ACCESS_MASK(0)).unwrap().facts();
        assert_eq!(facts.unwrap().elevated, keeps);
        assert_eq!(app.info.process.pid == first.id(), keeps);
        if !keeps {
            assert_eq!(end_of(&mut first), Some(0));
        }
        assert_eq!(testing::running(&self.0).len(), 1);
        let until = Instant::now() + LONG;
        while priority(&app.process) != NORMAL_PRIORITY_CLASS.0 {
            assert!(Instant::now() < until, "it stays at high priority");
            sleep(Duration::from_millis(50));
        }
        // They find the one that runs, and there is never a second one.
        for words in [&["--page", "details"][..], &["--tray"]] {
            assert_eq!(end_of(&mut self.start(words)), Some(0), "{words:?}");
            assert_eq!(running().info, app.info);
            // One with the rights of the user tells ours as soon as the running one has accepted, and
            // waits for its window. So it can end a moment after ours. It has no window itself.
            let until = Instant::now() + LONG;
            while testing::running(&self.0).len() != 1 {
                assert!(Instant::now() < until, "a second one stays");
                sleep(Duration::from_millis(50));
            }
        }
        assert!(app.close(Duration::from_secs(10)).unwrap());
        assert_eq!(end_of(&mut first), Some(0));
    }
}

fn end_of(app: &mut Child) -> Option<i32> {
    let until = Instant::now() + LONG;
    loop {
        if let Some(end) = app.try_wait().unwrap() {
            return end.code();
        }
        assert!(Instant::now() < until, "it does not end");
        sleep(Duration::from_millis(50));
    }
}

fn running() -> Running {
    match find() {
        Ok(Found::Running(running)) => running,
        other => panic!("{other:?}"),
    }
}

fn priority(process: &Process) -> u32 {
    use std::os::windows::io::AsHandle;
    // SAFETY: the process is open during the call.
    unsafe { GetPriorityClass(HANDLE(process.as_handle().as_raw_handle())) }
}

/// A folder in Program Files that goes with this value.
struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
#[ignore = "changes the PC"]
fn machine_the_app_gives_up_the_rights_of_an_administrator() {
    only_on_a_disposable_machine();
    let built = Path::new(env!("CARGO_BIN_EXE_tasklumen"));
    let app = App(built.to_owned());
    // As this machine is: without UAC everybody is an administrator, and the window comes anyway.
    let is_normal = matches!(shell::find(), Shell::Medium(_));
    println!("somebody with the rights of a normal user is there: {is_normal}");
    app.open_and_close(!is_normal);
    // With a program of a normal user, as on a PC with UAC.
    let _user = NormalUser::new("taskhostw.exe");
    assert!(matches!(shell::find(), Shell::Medium(_)));
    app.open_and_close(false);

    // A portable copy whose settings and history only an administrator can write.
    let folder = Folder(program_files().unwrap().join("Tasklumen portable test"));
    fs::create_dir(&folder.0).unwrap();
    fs::write(folder.0.join(file::PORTABLE), b"").unwrap();
    let copy = App(folder.0.join(file::APP));
    fs::copy(built, &copy.0).unwrap();
    copy.open_and_close(true);
}

//! The app that somebody starts as administrator. That needs administrator rights, and it opens the
//! one Tasklumen of the user, so this runs on a disposable machine and nowhere else.
#![cfg(windows)]

use std::process::{Child, Command};
use std::time::Duration;
use tasklumen_ipc::names::object;
use tasklumen_ipc::win::event::Event;
use tasklumen_ipc::win::instance::{Found, Running, find};
use tasklumen_ipc::win::random;
use tasklumen_ipc::win::shell::{self, Shell};
use tasklumen_ipc::win::testing::{NormalUser, only_on_a_disposable_machine};
use windows::Win32::Security::TOKEN_ACCESS_MASK;

/// Long enough on a busy PC.
const LONG: Duration = Duration::from_secs(60);

fn start(words: &[&str]) -> Child {
    let mut app = Command::new(env!("CARGO_BIN_EXE_tasklumen"));
    app.args(words).spawn().unwrap()
}

fn running() -> Running {
    match find() {
        Ok(Found::Running(running)) => running,
        other => panic!("{other:?}"),
    }
}

/// Starts the app as administrator, once as the launcher does and once more, and closes it.
/// `keeps`: nobody with fewer rights is there, so it has to go on with ours.
fn open_and_close(keeps: bool) {
    assert_eq!(!matches!(shell::find(), Shell::Medium(_)), keeps);
    let nonce = random::nonce().unwrap();
    let ready = Event::create(&object::ready(nonce)).unwrap().event;
    let mut first = start(&["--page", "processes", "--ready", &nonce.to_string()]);
    assert!(ready.wait(LONG).unwrap(), "no window");

    let app = running();
    let facts = app.process.token(TOKEN_ACCESS_MASK(0)).unwrap().facts();
    assert_eq!(facts.unwrap().elevated, keeps);
    assert_eq!(app.info.process.pid == first.id(), keeps);
    if !keeps {
        assert_eq!(first.wait().unwrap().code(), Some(0));
    }
    // They find the one that runs, and there is never a second one.
    for words in [&["--page", "details"][..], &["--tray"]] {
        assert_eq!(start(words).wait().unwrap().code(), Some(0), "{words:?}");
        assert_eq!(running().info, app.info);
    }
    assert!(app.close(Duration::from_secs(10)).unwrap());
    assert_eq!(first.wait().unwrap().code(), Some(0));
}

#[test]
#[ignore = "changes the PC"]
fn machine_the_app_gives_up_the_rights_of_an_administrator() {
    only_on_a_disposable_machine();
    // As this machine is: without UAC everybody is an administrator, and the window comes anyway.
    let is_normal = matches!(shell::find(), Shell::Medium(_));
    println!("somebody with the rights of a normal user is there: {is_normal}");
    open_and_close(!is_normal);
    // With a program of a normal user, as on a PC with UAC.
    let _user = NormalUser::new("taskhostw.exe");
    open_and_close(false);
}

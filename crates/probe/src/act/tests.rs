use super::{ask_to_close, efficiency, end, show_file};
use crate::win::{Process, own_process, system_folder};
use std::os::windows::process::CommandExt as _;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use tasklumen_core::model::{ProcId, Refused};
use windows::Win32::System::Threading::{
    CREATE_NO_WINDOW, GetPriorityClass, GetProcessInformation, IDLE_PRIORITY_CLASS,
    NORMAL_PRIORITY_CLASS, PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
    PROCESS_POWER_THROTTLING_STATE, PROCESS_QUERY_LIMITED_INFORMATION, ProcessPowerThrottling,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DispatchMessageW, MSG, PM_REMOVE, PeekMessageW, WM_CLOSE, WS_EX_NOACTIVATE,
    WS_POPUP, WS_VISIBLE,
};
use windows::core::w;

const LONG: Duration = Duration::from_secs(30);

/// A program of this test that waits half a minute and has no window.
fn waiting() -> (Child, ProcId) {
    let child = Command::new(std::path::Path::new(system_folder()).join("ping.exe"))
        .args(["-n", "30", "127.0.0.1"])
        .creation_flags(CREATE_NO_WINDOW.0)
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let id = id_of(&child);
    (child, id)
}

fn id_of(child: &Child) -> ProcId {
    let start = Process::open(child.id(), PROCESS_QUERY_LIMITED_INFORMATION)
        .and_then(|process| process.start())
        .unwrap();
    ProcId {
        pid: child.id(),
        start,
    }
}

/// The next test starts this one as a program of its own, with this in its environment.
const WITH_A_WINDOW: &str = "TASKLUMEN_TEST_WINDOW";
/// How that program ends if it was asked to close. Nobody else ends it this way.
const WAS_ASKED: i32 = 77;

#[test]
#[ignore = "the program that the next test starts"]
fn a_window_that_waits_to_be_asked() {
    if std::env::var_os(WITH_A_WINDOW).is_none() {
        return;
    }
    // SAFETY: the class is one of Windows, and nothing is passed that has to live on. The window is
    // beside the screen and does not take the focus.
    let window = unsafe {
        CreateWindowExW(
            WS_EX_NOACTIVATE,
            w!("STATIC"),
            w!("Tasklumen test"),
            WS_POPUP | WS_VISIBLE,
            -4000,
            -4000,
            100,
            50,
            None,
            None,
            None,
            None,
        )
    };
    window.unwrap();
    let start = Instant::now();
    while start.elapsed() < LONG {
        let mut message = MSG::default();
        // SAFETY: Windows writes the message into this place.
        while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
            if message.message == WM_CLOSE {
                std::process::exit(WAS_ASKED);
            }
            // SAFETY: the message came from Windows.
            unsafe { DispatchMessageW(&message) };
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_program_with_a_window_is_asked_and_ends_by_itself() {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact"])
        .arg("act::tests::a_window_that_waits_to_be_asked")
        .env(WITH_A_WINDOW, "1")
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let id = id_of(&child);
    // The window comes a moment after the start.
    let start = Instant::now();
    while let Err(refused) = ask_to_close(&[id]) {
        assert_eq!(refused, Refused::NotFound);
        assert!(start.elapsed() < LONG);
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(child.wait().unwrap().code(), Some(WAS_ASKED));
}

#[test]
fn a_process_of_the_user_ends_and_only_that_one() {
    let (mut child, id) = waiting();
    // The same number with another start is another process.
    let other = ProcId {
        start: id.start + 1,
        ..id
    };
    assert!(end(other).is_err());
    assert!(child.try_wait().unwrap().is_none());

    end(id).unwrap();
    assert_eq!(child.wait().unwrap().code(), Some(1));
    assert_eq!(end(id), Err(Refused::Ended));
}

#[test]
fn tasklumen_never_ends_itself_and_a_program_without_a_window_is_not_asked() {
    assert_eq!(end(own_process().unwrap()), Err(Refused::AccessDenied));
    let (mut child, id) = waiting();
    assert_eq!(ask_to_close(&[id]), Err(Refused::NotFound));
    assert!(child.try_wait().unwrap().is_none());
    end(id).unwrap();
    child.wait().unwrap();
}

/// The priority class and whether Windows saves power on the process.
fn eco_of(id: ProcId) -> (u32, bool) {
    let process = Process::open_same(id, PROCESS_QUERY_LIMITED_INFORMATION).unwrap();
    // SAFETY: the handle is open with the right to read this.
    let class = unsafe { GetPriorityClass(process.raw()) };
    let mut state = PROCESS_POWER_THROTTLING_STATE {
        Version: windows::Win32::System::Threading::PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        ..Default::default()
    };
    // SAFETY: the handle is open, and Windows writes one value of exactly this size.
    unsafe {
        GetProcessInformation(
            process.raw(),
            ProcessPowerThrottling,
            (&raw mut state).cast(),
            size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
        )
    }
    .unwrap();
    let throttled = state.StateMask & PROCESS_POWER_THROTTLING_EXECUTION_SPEED != 0;
    (class, throttled)
}

#[test]
fn efficiency_mode_saves_power_and_lowers_the_priority_until_it_is_turned_off() {
    let (mut child, id) = waiting();
    efficiency(id, true).unwrap();
    assert_eq!(eco_of(id), (IDLE_PRIORITY_CLASS.0, true));
    efficiency(id, false).unwrap();
    assert_eq!(eco_of(id), (NORMAL_PRIORITY_CLASS.0, false));
    // Another process with the same number is left alone.
    let other = ProcId {
        start: id.start + 1,
        ..id
    };
    assert!(efficiency(other, true).is_err());
    end(id).unwrap();
    child.wait().unwrap();
    assert_eq!(efficiency(id, true), Err(Refused::Ended));
}

#[test]
fn only_a_whole_path_of_a_file_that_is_there_is_shown() {
    // Nothing here opens File Explorer: each path is refused before it would.
    for path in [
        r"explorer.exe",
        r"C:\Windows\no such file.exe",
        r"C:\Windows",
        r#"C:\Windows\explorer.exe" /root,"C:\"#,
    ] {
        assert_eq!(show_file(path), Err(Refused::NotFound), "{path}");
    }
}

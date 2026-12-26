//! The window has the rights of the user, also when somebody starts this program as administrator
//! (`contracts.md` 5.1, step 2): then it starts itself again as the user who is signed in, and ends
//! as soon as the new one has taken over.
//!
//! If that does not work in time, it goes on with the rights that it has, because whoever asks for a
//! task manager gets one.

use crate::{app::Args, startup};
use anyhow::{anyhow, bail};
use parking_lot::Mutex;
use std::os::windows::io::AsHandle;
use std::path::Path;
use std::sync::{Arc, mpsc};
use std::time::Duration;
use std::{mem, thread};
use tasklumen_ipc::names::{arg, exit, file, object};
use tasklumen_ipc::win::event::Event;
use tasklumen_ipc::win::impersonation::with_token;
use tasklumen_ipc::win::process::Process;
use tasklumen_ipc::win::shell::{self, Shell, Speed, prepare_as_user};
use tasklumen_ipc::win::token::Token;
use tasklumen_ipc::win::wait::wait_any;
use tasklumen_ipc::win::{error, folders, random};
use windows::Win32::Security::TOKEN_DUPLICATE;

/// The time for everything here. Nothing is on the screen yet, and an antivirus can hold the new
/// program.
const TAKES_OVER_WITHIN: Duration = Duration::from_secs(5);

/// How long a program that was ended may need until it is gone.
const GONE_WITHIN: Duration = Duration::from_secs(1);

/// The exit code for this process, or `None` if it goes on because nobody has fewer rights.
type End = Option<u32>;

/// Ends this process if the program runs with the rights of the user instead. A start without
/// administrator rights pays for one look at its own token and no more.
pub(crate) fn give_up(args: &Args) {
    let facts = Token::of_this_process().and_then(|token| token.facts());
    if !facts.is_ok_and(|facts| facts.elevated) {
        return;
    }
    // A measurement prints to the terminal that started it, which the new program would not have.
    // And the new program never starts another one, whatever its rights are.
    if args.startup_bench || args.page_bench || args.takes_over.is_some() {
        return;
    }
    #[cfg(feature = "fault-switches")]
    if crate::faults::any() {
        return;
    }
    let words = args.words();
    let end = within(TAKES_OVER_WITHIN, move |step| {
        again(&shell::find(), &std::env::current_exe()?, &words, step)
    });
    match end {
        Ok(Some(code)) => startup::end_process(code),
        Ok(None) => {}
        Err(error) => eprintln!("Tasklumen keeps its administrator rights: {error:#}"),
    }
}

/// How far the new program is.
enum Step {
    NotStarted,
    Runs(Arc<Process>),
    /// This process goes on itself, so the other one must not run any more.
    NotWanted,
}

/// Does `work` on a thread of its own, because Windows may hold it for any time. After an error, a
/// panic or the limit, no program that it has started runs, and none starts later: there are never
/// two windows.
///
/// If this process ends while Windows still makes the new one, that one can stay behind. It has not
/// run a single instruction and never will, but nobody ends it before the user signs out.
fn within(
    limit: Duration,
    work: impl FnOnce(&Mutex<Step>) -> anyhow::Result<End> + Send + 'static,
) -> anyhow::Result<End> {
    let step = Arc::new(Mutex::new(Step::NotStarted));
    let (tell, told) = mpsc::channel();
    let its_step = step.clone();
    thread::Builder::new()
        .name("start-as-user".into())
        .spawn(move || {
            let _ = tell.send(work(&its_step));
        })?;
    let end = match told.recv_timeout(limit) {
        Ok(end) => end,
        Err(mpsc::RecvTimeoutError::Timeout) => {
            Err(anyhow!("nobody has taken over within {limit:?}"))
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => Err(anyhow!("the second start has panicked")),
    };
    if !matches!(end, Ok(Some(_)))
        && let Step::Runs(process) = mem::replace(&mut *step.lock(), Step::NotWanted)
    {
        // It may have ended by itself.
        let _ = process.terminate(1);
        let _ = process.wait(Some(GONE_WITHIN));
    }
    end
}

/// `None`: it is too late, and nothing was started.
fn let_go(
    step: &Mutex<Step>,
    start: impl FnOnce() -> error::Result<Process>,
) -> error::Result<Option<Arc<Process>>> {
    let mut step = step.lock();
    if matches!(*step, Step::NotWanted) {
        return Ok(None);
    }
    let process = Arc::new(start()?);
    *step = Step::Runs(process.clone());
    Ok(Some(process))
}

/// Starts the program as the user and waits until it has taken over.
fn again(
    shell: &Shell,
    program: &Path,
    words: &[String],
    step: &Mutex<Step>,
) -> anyhow::Result<End> {
    // Only this one gives fewer rights than ours, and Windows is asked for them again before the
    // program runs. With the same rights it would start itself again and again.
    let user = match shell {
        Shell::Medium(user) => user,
        Shell::AlsoElevated => return Ok(None),
        Shell::Missing(error) => return Err((*error).into()),
    };
    if let Some(folder) = folders::portable(program)
        && only_we_can_write(user, &folder)?
    {
        bail!(
            "the settings and the history of this copy lie where only an administrator can write"
        );
    }
    let nonce = random::nonce()?;
    let taken_over = Event::create(&object::ready(nonce))?.event;
    let nonce = nonce.to_string();
    let words = words.iter().map(String::as_str);
    let words: Vec<&str> = words.chain([arg::TAKES_OVER, &nonce]).collect();
    let prepared = prepare_as_user(shell, program, &words, Speed::Normal)?;
    let Some(process) = let_go(step, || prepared.let_go())? else {
        return Ok(None);
    };
    if wait_any(&[taken_over.as_handle(), process.as_handle()], None)? == Some(0) {
        return Ok(Some(exit::OK));
    }
    end_with(process.exit_code()?)
}

/// A portable copy keeps the files of its user beside itself. If only we can write there, a program
/// with fewer rights would begin with empty ones somewhere else, or could not change those that are
/// there.
fn only_we_can_write(user: &Process, folder: &Path) -> error::Result<bool> {
    if !takes_our_files(folder) {
        return Ok(false);
    }
    // An administrator may not open the token of another account in this way. Then nobody can say
    // what that user may do, and the window has the rights of the user as everywhere else.
    let Ok(token) = user.token(TOKEN_DUPLICATE) else {
        return Ok(false);
    };
    let user_can = with_token(&token.to_act_with()?, || takes_our_files(folder))?;
    Ok(!user_can)
}

/// Whether this thread can make the settings and the history in a folder, and change those that are
/// there. In `C:\ProgramData` everybody can make files, but not change those of an administrator.
fn takes_our_files(folder: &Path) -> bool {
    let history = ["", "-wal", "-shm"].map(|end| format!("{}{end}", file::HISTORY));
    let mut files = history.iter().map(String::as_str).chain([file::SETTINGS]);
    folders::takes_files(folder) && files.all(|name| folders::lets_change(&folder.join(name)))
}

/// `code`: that of the new program, which has ended before it took over.
fn end_with(code: Option<u32>) -> anyhow::Result<End> {
    match code {
        // It has handed the request to the one that runs, or has opened Windows Task Manager.
        Some(code @ (exit::OK | exit::OPENED_WINDOWS_TASK_MANAGER)) => Ok(Some(code)),
        // Also `NO_WINDOW`: that can mean that Windows Task Manager did not open either.
        Some(code) => bail!("the second start has ended with {code:#x}"),
        None => bail!("nobody knows how the second start goes"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use tasklumen_ipc::win::error::WinError;
    use tasklumen_ipc::win::testing::{NormalUser, only_for_administrators};
    use windows::Win32::Foundation::ERROR_NOT_FOUND;
    use windows::Win32::System::Threading::{CREATE_NO_WINDOW, PROCESS_TERMINATE};

    const LONG: Duration = Duration::from_secs(60);

    fn not_started() -> Mutex<Step> {
        Mutex::new(Step::NotStarted)
    }

    #[test]
    fn without_lower_rights_nothing_is_started() {
        // A start would be another error, because there is no such program.
        let program = Path::new(r"C:\no such folder\tasklumen.exe");
        let end = again(&Shell::AlsoElevated, program, &[], &not_started());
        assert_eq!(end.unwrap(), None);
        let missing = WinError::new("a test", ERROR_NOT_FOUND);
        let end = again(&Shell::Missing(missing), program, &[], &not_started());
        assert_eq!(end.unwrap_err().to_string(), missing.to_string());
    }

    #[test]
    fn a_program_that_cannot_be_started_is_an_error() {
        // On a machine without a normal user there is nothing to try.
        if let shell @ Shell::Medium(_) = shell::find() {
            let program = Path::new(r"C:\no such folder\tasklumen.exe");
            assert!(again(&shell, program, &["--tray".to_owned()], &not_started()).is_err());
        }
    }

    #[test]
    fn whoever_asks_for_a_task_manager_gets_one() {
        assert_eq!(end_with(Some(0)).unwrap(), Some(0));
        assert_eq!(end_with(Some(12)).unwrap(), Some(12));
        // No window and perhaps no Windows Task Manager, STATUS_ACCESS_DENIED, or a crash.
        for code in [1, 10, 0xC000_0022, 0xC000_0005] {
            assert!(end_with(Some(code)).is_err(), "{code:#x}");
        }
    }

    #[test]
    fn a_start_that_comes_late_does_not_run() {
        let (go_on, late) = mpsc::channel();
        let (tell, told) = mpsc::channel();
        let end = within(Duration::from_millis(50), move |step| {
            late.recv()?;
            let started = let_go(step, || panic!("it ran"))?;
            tell.send(started.is_none())?;
            Ok(None)
        });
        assert!(end.is_err());
        go_on.send(()).unwrap();
        assert!(told.recv_timeout(LONG).unwrap());
    }

    #[test]
    fn a_program_that_does_not_take_over_is_ended() {
        // It waits for a key that never comes.
        let mut held = Command::new(folders::system32().unwrap().join("cmd.exe"))
            .args(["/d", "/c", "pause"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW.0)
            .spawn()
            .unwrap();
        let pid = held.id();
        let end = within(Duration::from_millis(500), move |step| {
            let process = let_go(step, || Process::open(pid, PROCESS_TERMINATE))?;
            process.unwrap().wait(None)?;
            // Only after it was ended, when nobody listens any more.
            Ok(Some(exit::OK))
        });
        assert!(end.is_err());
        assert_eq!(held.wait().unwrap().code(), Some(1));
    }

    #[test]
    fn a_panic_is_an_error_and_the_start_goes_on() {
        assert!(within(LONG, |_| panic!("on purpose")).is_err());
        assert_eq!(within(LONG, |_| Ok(Some(12))).unwrap(), Some(12));
    }

    /// Whether we, and whether the user can keep the files of a copy in this folder.
    fn who_can(user: &Process, folder: &Path) -> [bool; 2] {
        let token = user.token(TOKEN_DUPLICATE).unwrap().to_act_with().unwrap();
        let user_can = with_token(&token, || takes_our_files(folder)).unwrap();
        [takes_our_files(folder), user_can]
    }

    #[test]
    fn a_folder_of_the_administrators_is_not_for_the_user() {
        let user = NormalUser::new("cmd.exe");
        let user = user.process();
        // Without administrator rights we are only the user.
        let elevated = Token::of_this_process().unwrap().facts().unwrap().elevated;
        let programs = folders::program_files().unwrap();
        assert_eq!(who_can(user, &programs), [elevated, false]);
        assert_eq!(only_we_can_write(user, &programs), Ok(elevated));

        let own = tempfile::tempdir().unwrap();
        let settings = own.path().join(file::SETTINGS);
        assert_eq!(who_can(user, own.path()), [true, true]);
        std::fs::write(&settings, "{}").unwrap();
        assert_eq!(who_can(user, own.path()), [true, true]);
        assert_eq!(only_we_can_write(user, own.path()), Ok(false));

        // The user can still make files there, but the settings are for the administrators.
        let before = rights_of(&settings);
        only_for_administrators(&settings).unwrap();
        let after = rights_of(&settings);
        let who = who_can(user, own.path());
        assert_eq!(who, [elevated, false], "{before}, then {after}");
        assert_eq!(only_we_can_write(user, own.path()), Ok(elevated));
    }

    /// In the words of Windows, for a test that fails.
    fn rights_of(file: &Path) -> String {
        let icacls = Command::new(folders::system32().unwrap().join("icacls.exe"))
            .arg(file)
            .creation_flags(CREATE_NO_WINDOW.0)
            .output()
            .unwrap();
        String::from_utf8_lossy(&icacls.stdout).into_owned()
    }
}

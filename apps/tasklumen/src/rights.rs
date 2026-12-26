//! The window has the rights of the user, also when somebody starts this program as administrator
//! (`contracts.md` 5.1, step 2): then it starts itself again as the user who is signed in, and ends.
//!
//! If that does not work, it goes on with the rights that it has, because whoever asks for a task
//! manager gets one.

use crate::{app::Args, startup};
use std::path::Path;
use std::time::Duration;
use tasklumen_ipc::names::exit;
use tasklumen_ipc::win::error::Result;
use tasklumen_ipc::win::shell::{self, Shell, Speed, start_as_user};
use tasklumen_ipc::win::token::Token;

/// A program that Windows does not let this user run ends well within this time. One that hangs
/// gives the user Windows Task Manager by itself.
const FAILS_WITHIN: Duration = Duration::from_secs(2);

/// Ends this process if the program runs with the rights of the user instead. A start without
/// administrator rights pays for one look at its own token and no more.
pub(crate) fn give_up(args: &Args) {
    let facts = Token::of_this_process().and_then(|token| token.facts());
    if !facts.is_ok_and(|facts| facts.elevated) {
        return;
    }
    // A measurement prints to the terminal that started it, which the new program would not have.
    if args.startup_bench || args.page_bench {
        return;
    }
    #[cfg(feature = "fault-switches")]
    if crate::faults::any() {
        return;
    }
    let again = std::env::current_exe()
        .map_err(|error| error.to_string())
        .and_then(|program| {
            again(&shell::find(), &program, &args.words()).map_err(|error| error.to_string())
        });
    match again {
        Ok(Some(code)) => startup::end_process(code),
        Ok(None) => {}
        Err(error) => eprintln!("Tasklumen keeps its administrator rights: {error}"),
    }
}

/// Starts the program as the user. Returns the exit code for this process, or `None` if it has to
/// go on itself.
fn again(shell: &Shell, program: &Path, words: &[String]) -> Result<Option<u32>> {
    // Only this one gives fewer rights than ours, and `start_as_user` checks them before the program
    // runs. With the same rights it would start itself again and again.
    if !matches!(shell, Shell::Medium(_)) {
        return Ok(None);
    }
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let program = start_as_user(shell, program, &words, Speed::Normal)?;
    program.wait(Some(FAILS_WITHIN))?;
    Ok(end_with(program.exit_code()?))
}

/// `code`: that of the new program, or `None` while it runs.
fn end_with(code: Option<u32>) -> Option<u32> {
    match code {
        None => Some(exit::OK),
        // It has handed the request to the one that runs, or has opened Windows Task Manager.
        Some(code @ (exit::OK | exit::NO_WINDOW | exit::OPENED_WINDOWS_TASK_MANAGER)) => Some(code),
        // It never got as far as that.
        Some(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tasklumen_ipc::win::error::WinError;
    use windows::Win32::Foundation::ERROR_NOT_FOUND;

    #[test]
    fn without_lower_rights_nothing_is_started() {
        // A start would be an error, because there is no such program.
        let program = Path::new(r"C:\no such folder\tasklumen.exe");
        let missing = Shell::Missing(WinError::new("a test", ERROR_NOT_FOUND));
        for shell in [Shell::AlsoElevated, missing] {
            assert_eq!(again(&shell, program, &[]), Ok(None), "{shell:?}");
        }
    }

    #[test]
    fn a_program_that_cannot_be_started_is_an_error() {
        // On a machine without a normal user there is nothing to try.
        if let shell @ Shell::Medium(_) = shell::find() {
            let program = Path::new(r"C:\no such folder\tasklumen.exe");
            assert!(again(&shell, program, &["--tray".to_owned()]).is_err());
        }
    }

    #[test]
    fn whoever_asks_for_a_task_manager_gets_one() {
        assert_eq!(end_with(None), Some(0));
        assert_eq!(end_with(Some(0)), Some(0));
        assert_eq!(end_with(Some(10)), Some(10));
        assert_eq!(end_with(Some(12)), Some(12));
        // Such as STATUS_ACCESS_DENIED, or a crash.
        for code in [1, 0xC000_0022, 0xC000_0005] {
            assert_eq!(end_with(Some(code)), None);
        }
    }
}

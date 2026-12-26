//! Which programs have a file open, so that the user can close them.

use std::path::Path;
use tasklumen_core::shown;
use tasklumen_ipc::win::error::{Context, Result};
use tasklumen_ipc::win::handle::Com;
use tasklumen_ipc::win::wide::{Wide, from_units};
use windows::Win32::Foundation::ERROR_MORE_DATA;
use windows::Win32::System::RestartManager::{
    CCH_RM_SESSION_KEY, RM_PROCESS_INFO, RmEndSession, RmGetList, RmRegisterResources,
    RmStartSession,
};
use windows::core::PWSTR;

/// More than anybody wants to read.
const MOST: usize = 5;

/// Their names as the user knows them, each one once. Empty if nobody knows: this is only for a
/// message.
pub fn of(path: &Path) -> Vec<String> {
    fit_to_show(&find(path).unwrap_or_default())
}

/// Any program can have a file open, and it chooses its name itself.
fn fit_to_show(names: &[String]) -> Vec<String> {
    let names = names.iter().map(|name| shown::name(name).into_owned());
    let mut names: Vec<_> = names.filter(|name| !name.is_empty()).collect();
    names.sort();
    names.dedup();
    names.truncate(MOST);
    names
}

/// The Restart Manager of Windows only answers here. It closes nothing unless somebody asks for it.
struct Session(u32);

impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: `find` has begun this session, and it ends only here.
        let _ = unsafe { RmEndSession(self.0) };
    }
}

fn find(path: &Path) -> Result<Vec<String>> {
    let what = "ask who has a file open";
    // Windows uses the shell for the answer, but does not keep COM for that. If another thread were
    // the last one to leave COM meanwhile, the libraries that run here would be unloaded.
    let _com = Com::new()?;
    let path = Wide::new(path)?;
    let mut number = 0;
    // Windows writes the name of the session here. Nobody else needs it.
    let mut key = [0_u16; CCH_RM_SESSION_KEY as usize + 1];
    // SAFETY: the number outlives the call, and the name has the length that Windows prescribes.
    unsafe { RmStartSession(&raw mut number, None, PWSTR(key.as_mut_ptr())) }.context(what)?;
    let session = Session(number);
    // SAFETY: the path ends with a 0 and outlives the call.
    unsafe { RmRegisterResources(session.0, Some(&[path.pcwstr()]), None, None) }.context(what)?;

    let mut list = vec![RM_PROCESS_INFO::default(); 8];
    // Programs come and go between two calls.
    for _ in 0..5 {
        let (mut needed, mut reasons) = (0, 0);
        let mut count = u32::try_from(list.len()).unwrap_or(u32::MAX);
        // SAFETY: the list has as many entries as the number says, and all of them outlive the
        // call.
        let result = unsafe {
            RmGetList(
                session.0,
                &raw mut needed,
                &raw mut count,
                Some(list.as_mut_ptr()),
                &raw mut reasons,
            )
        };
        if result == ERROR_MORE_DATA {
            list = vec![RM_PROCESS_INFO::default(); (needed as usize).saturating_add(4)];
            continue;
        }
        result.context(what)?;
        list.truncate(count as usize);
        let names = list.iter().map(|one| from_units(&one.strAppName));
        return Ok(names
            .map(|name| name.to_string_lossy().into_owned())
            .collect());
    }
    Ok(Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;

    #[test]
    fn a_name_cannot_hide_or_turn_anything() {
        let long = "x".repeat(5000);
        let names = [
            "Reader",
            "Rea\u{200b}der",
            "\u{202e}exe.\r\nsetup\u{e0041}",
            "\u{200b}\u{3164}",
            "",
            &long,
        ];
        let names = fit_to_show(&names.map(str::to_owned));
        assert_eq!(names[..2], ["Reader", "exe. setup"]);
        assert_eq!(names.len(), 3, "{names:?}");
        assert_eq!(names[2].chars().count(), shown::LONGEST);
    }

    #[test]
    fn whoever_has_a_file_open_is_found() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("file");
        let file = File::create(&path).unwrap();
        let names = of(&path);
        assert_eq!(names.len(), 1, "{names:?}");
        drop(file);
        assert!(of(&path).is_empty());
        assert!(of(&folder.path().join("missing")).is_empty());
    }
}

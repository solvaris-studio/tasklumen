//! The folders of Windows. They are asked for and never guessed, and no environment variable
//! counts, because the one who starts a program chooses its environment.

use super::error::{Context, Result, WinError};
use super::handle::CoMem;
use super::wide::{from_pwstr, from_units};
use crate::names::file;
use std::fs::OpenOptions;
use std::io::ErrorKind;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use windows::Win32::Storage::FileSystem::{
    DELETE, FILE_ADD_FILE, FILE_FLAG_BACKUP_SEMANTICS, FILE_GENERIC_READ, FILE_GENERIC_WRITE,
};
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows::Win32::UI::Shell::{
    FOLDERID_CommonPrograms, FOLDERID_LocalAppData, FOLDERID_ProgramFiles, FOLDERID_Programs,
    KF_FLAG_DEFAULT, SHGetKnownFolderPath,
};
use windows::core::GUID;

/// `C:\Windows\System32` on most PCs. This does not load the library of the shell, as the
/// functions below do.
pub fn system32() -> Result<PathBuf> {
    let what = "find the folder System32";
    let mut path = [0_u16; 260];
    // SAFETY: the call writes only into the buffer. It returns 0 after an error, and the length
    // that it needs if the buffer is too short.
    let length = unsafe { GetSystemDirectoryW(Some(&mut path)) } as usize;
    if length == 0 || length >= path.len() {
        return Err(WinError::last(what));
    }
    Ok(PathBuf::from(from_units(&path)))
}

/// The folder for programs of the whole PC, `C:\Program Files` on most PCs.
pub fn program_files() -> Result<PathBuf> {
    known(&FOLDERID_ProgramFiles)
}

/// The folder for the data of programs, of the user of this process.
pub fn local_app_data() -> Result<PathBuf> {
    known(&FOLDERID_LocalAppData)
}

/// The start menu of the user of this process.
pub fn start_menu() -> Result<PathBuf> {
    known(&FOLDERID_Programs)
}

/// The start menu that all users of the PC have in common.
pub fn common_start_menu() -> Result<PathBuf> {
    known(&FOLDERID_CommonPrograms)
}

/// The folder of this program if it is a portable copy, which keeps the files of its user beside
/// itself.
pub fn portable(program: &Path) -> Option<PathBuf> {
    let folder = program.parent()?;
    let is_portable = folder.join(file::PORTABLE).is_file();
    is_portable.then(|| folder.to_owned())
}

/// Whether Windows lets this thread make files in a folder. Nothing is written to find out.
pub fn takes_files(folder: &Path) -> bool {
    let mut open = OpenOptions::new();
    // Without this flag Windows opens only files.
    open.access_mode(FILE_ADD_FILE.0)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS.0);
    open.open(folder).is_ok()
}

/// Whether Windows lets this thread read, change and replace a file. Nothing is written to find
/// out. A file that is not there, or that somebody uses at the moment, is no obstacle.
pub fn lets_change(file: &Path) -> bool {
    let rights = FILE_GENERIC_READ | FILE_GENERIC_WRITE | DELETE;
    let opened = OpenOptions::new().access_mode(rights.0).open(file);
    !opened.is_err_and(|error| error.kind() == ErrorKind::PermissionDenied)
}

fn known(folder: &GUID) -> Result<PathBuf> {
    // SAFETY: the number of the folder outlives the call.
    let path =
        unsafe { SHGetKnownFolderPath(folder, KF_FLAG_DEFAULT, None) }.context("find a folder")?;
    // SAFETY: the function's result is freed with `CoTaskMemFree`, and nobody else has it.
    let _memory = unsafe { CoMem::own(path.0.cast()) };
    // SAFETY: the function has returned a text with a 0 at the end, and `_memory` still lives.
    Ok(PathBuf::from(unsafe { from_pwstr(path) }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_that_is_protected_cannot_be_changed() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("a file");
        assert!(lets_change(&file));
        std::fs::write(&file, "text").unwrap();
        assert!(lets_change(&file));
        let used = OpenOptions::new().read(true).share_mode(0).open(&file);
        assert!(lets_change(&file));
        drop(used.unwrap());

        let protect = |protected| {
            let mut rights = std::fs::metadata(&file).unwrap().permissions();
            rights.set_readonly(protected);
            std::fs::set_permissions(&file, rights).unwrap();
        };
        protect(true);
        assert!(!lets_change(&file));
        protect(false);
        assert_eq!(std::fs::read(&file).unwrap(), b"text");
    }

    #[test]
    fn every_folder_exists() {
        assert!(system32().unwrap().join("ntdll.dll").is_file());
        for folder in [
            program_files(),
            local_app_data(),
            start_menu(),
            common_start_menu(),
        ] {
            let folder = folder.unwrap();
            assert!(folder.is_absolute() && folder.is_dir(), "{folder:?}");
        }
        assert!(takes_files(&local_app_data().unwrap()));
        assert!(!takes_files(
            &local_app_data().unwrap().join("no such folder")
        ));
        // Not the one for 32-bit programs.
        assert!(!program_files().unwrap().ends_with("Program Files (x86)"));
    }
}

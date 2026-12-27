//! `--uninstall`: setup removes the installed copy, and before that the app asks the signed-in user
//! about their settings and history (`service.md` 10.4). Setup has administrator rights, perhaps
//! those of another account, and such a program deletes nothing inside a profile.
//!
//! A copy for one user has no setup program, and removes itself ([`own`]).

mod own;

use crate::{autostart, files, language};
use std::{fs, io, path::Path};
use tasklumen_ipc::{
    names::{PRODUCT, exit},
    win::{language::embedded, wide::Wide},
};
use tasklumen_ui::{Texts, Value};
use tasklumen_update::win::store;
use windows::Win32::UI::WindowsAndMessaging::{
    IDCANCEL, IDYES, MB_DEFBUTTON2, MB_ICONWARNING, MB_RIGHT, MB_RTLREADING, MB_SETFOREGROUND,
    MB_TOPMOST, MB_YESNO, MESSAGEBOX_RESULT, MESSAGEBOX_STYLE, MessageBoxW,
};

/// Whether this program is a copy for one user, in the folder in which setup puts it.
pub(crate) fn is_copy_for_one_user() -> bool {
    own::of_this_program().is_some()
}

/// Returns the exit code: whether nothing of the user is left. `may_ask`: somebody is there.
pub(crate) fn run(may_ask: bool) -> u32 {
    if let Some(copy) = own::of_this_program() {
        return own::remove(&own::Desktop::new(), &copy, may_ask);
    }
    // The program goes, so nothing may start it any more, whatever the answer is.
    autostart::set(false);
    let Some(folder) = files::folder() else {
        return exit::DATA_STAYS;
    };
    match has_files(&folder) {
        Ok(true) if !may_ask || !wants_to_delete(&folder) => return exit::DATA_STAYS,
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => return exit::OK,
        Err(error) => {
            eprintln!("The folder of the user cannot be read: {error}");
            return exit::DATA_STAYS;
        }
    }
    match delete(&folder) {
        Ok(()) => exit::OK,
        Err(error) => {
            eprintln!("Settings and history could not be deleted: {error}");
            exit::DATA_STAYS
        }
    }
}

/// Only what the app writes itself: the settings, the record of a crash, and the history with the
/// files that SQLite keeps beside it and those that were set aside because they were damaged.
fn is_ours(name: &str) -> bool {
    matches!(
        name,
        "settings.json" | "settings.json.new" | "settings.json.end" | "crash.json"
    ) || name.starts_with("history.db")
        || (name.starts_with("history.bad-") && name.contains(".db"))
        || crate::settings::is_set_aside(name)
}

/// The folder in which the app keeps what it knows of new versions, and their packages.
fn update(folder: &Path) -> std::path::PathBuf {
    folder.join(crate::updates::FOLDER)
}

fn ours(folder: &Path) -> io::Result<Vec<fs::DirEntry>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        // Not a link: what it leads to belongs to somebody else.
        if entry.file_type()?.is_file() && entry.file_name().to_str().is_some_and(is_ours) {
            found.push(entry);
        }
    }
    Ok(found)
}

fn has_files(folder: &Path) -> io::Result<bool> {
    let has_files = !ours(folder)?.is_empty();
    Ok(has_files || store::has_files(&update(folder)).map_err(io::Error::other)?)
}

/// Tries every file, also after one that cannot be deleted.
fn delete(folder: &Path) -> io::Result<()> {
    let mut result = Ok(());
    for file in ours(folder)? {
        if let Err(error) = fs::remove_file(file.path()) {
            result = Err(error);
        }
    }
    if let Err(error) = store::remove_all(&update(folder)) {
        result = Err(io::Error::other(error));
    }
    // Only if it is empty. Beside a portable copy it never is.
    let _ = fs::remove_dir(folder);
    result
}

/// "No" is the button for Enter, because a history that is deleted does not come back.
fn wants_to_delete(folder: &Path) -> bool {
    let texts = language::texts();
    let args = [("folder", named(&texts, &folder.display().to_string()))];
    let word = |id: &str| texts.text(id, &args).unwrap_or_else(|| id.to_owned());
    let text = format!("{}\n\n{}", word("uninstall-ask"), word("uninstall-text"));
    show(&texts, &text, MB_YESNO | MB_DEFBUTTON2 | MB_ICONWARNING) == IDYES
}

/// A window with a question or a message, in the direction in which its language is read. "Cancel"
/// if it cannot be shown.
fn show(texts: &Texts, text: &str, style: MESSAGEBOX_STYLE) -> MESSAGEBOX_RESULT {
    let (Ok(text), Ok(title)) = (Wide::new(text), Wide::new(PRODUCT)) else {
        return IDCANCEL;
    };
    let mut style = style | MB_SETFOREGROUND | MB_TOPMOST;
    if texts.is_rtl() {
        style |= MB_RTLREADING | MB_RIGHT;
    }
    // SAFETY: both texts end with a 0 and outlive the call.
    unsafe { MessageBoxW(None, text.pcwstr(), title.pcwstr(), style) }
}

/// The name of a file or of a folder for such a window.
fn named(texts: &Texts, name: &str) -> Value {
    Value::Text(if texts.is_rtl() {
        embedded(name)
    } else {
        name.to_owned()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_our_own_files_are_deleted() {
        let folder = tempfile::tempdir().unwrap();
        let folder = folder.path().join("Tasklumen");
        fs::create_dir(&folder).unwrap();
        let ours = [
            "settings.json",
            "settings.json.new",
            "settings.json.end",
            "crash.json",
            "history.db",
            "history.db-wal",
            "history.db-shm",
            "history.bad-1766000000.db",
            "history.bad-1766000000.db-wal",
        ];
        let others = ["history.txt", "my settings.json", "history.bad-idea.txt"];
        for name in ours.iter().chain(&others) {
            fs::write(folder.join(name), "x").unwrap();
        }
        fs::create_dir(folder.join("history.db-copies")).unwrap();
        assert!(has_files(&folder).unwrap());
        delete(&folder).unwrap();
        assert!(!has_files(&folder).unwrap());
        let mut left: Vec<_> = fs::read_dir(&folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        left.sort();
        assert_eq!(
            left,
            [
                "history.bad-idea.txt",
                "history.db-copies",
                "history.txt",
                "my settings.json"
            ]
        );
    }

    #[test]
    fn a_damaged_file_that_was_set_aside_goes_too() {
        let folder = tempfile::tempdir().unwrap();
        let folder = folder.path().join("Tasklumen");
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("settings.bad-1766000000.json"), "{").unwrap();
        fs::write(folder.join("settings.bad-idea.json"), "{").unwrap();
        assert!(has_files(&folder).unwrap());
        delete(&folder).unwrap();
        let left: Vec<_> = fs::read_dir(&folder).unwrap().collect();
        assert_eq!(left.len(), 1);
        assert!(folder.join("settings.bad-idea.json").exists());
    }

    /// What the update check has kept is reason enough to ask, and goes with the rest.
    #[test]
    fn what_the_update_check_kept_goes_too() {
        use std::os::windows::fs::OpenOptionsExt as _;
        let folder = tempfile::tempdir().unwrap();
        let folder = folder.path().join("Tasklumen");
        let seen = folder.join("update").join("seen");
        fs::create_dir_all(folder.join("update")).unwrap();
        assert!(!has_files(&folder).unwrap());
        fs::write(&seen, "x").unwrap();
        assert!(has_files(&folder).unwrap());

        // Setup hears that something of the user is still there.
        let held = fs::File::options().read(true).share_mode(0).open(&seen);
        assert!(delete(&folder).is_err() && seen.exists());
        drop(held);
        delete(&folder).unwrap();
        assert!(!folder.exists());
    }

    #[test]
    fn an_empty_folder_goes_too() {
        let folder = tempfile::tempdir().unwrap();
        let folder = folder.path().join("Tasklumen");
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("settings.json"), "{}").unwrap();
        delete(&folder).unwrap();
        assert!(!folder.exists());
        assert_eq!(
            has_files(&folder).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
    }
}

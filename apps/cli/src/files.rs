//! The files of the user that the app writes and this program only reads.

use std::path::PathBuf;
use tasklumen_ipc::{
    names::{PRODUCT, file},
    win::folders,
};

/// Where the app of this copy writes a file.
pub(crate) fn find(name: &str) -> Option<PathBuf> {
    let program = std::env::current_exe().ok();
    let beside = program.as_deref().and_then(folders::portable);
    let others = || Some(folders::local_app_data().ok()?.join(PRODUCT));
    Some(folder(beside, others)?.join(name))
}

/// The folder beside a portable copy, if its app has written there, and else the one for the data of
/// programs. All files come from the same one: what the user allowed for one copy says nothing about the
/// history of another.
fn folder(beside: Option<PathBuf>, others: impl FnOnce() -> Option<PathBuf>) -> Option<PathBuf> {
    let written = |folder: &PathBuf| {
        let names = [file::SETTINGS, file::HISTORY];
        names.iter().any(|name| folder.join(name).is_file())
    };
    beside.filter(written).or_else(others)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn all_files_come_from_one_copy() {
        let (beside, others) = (tempfile::tempdir().unwrap(), PathBuf::from("others"));
        let found = || folder(Some(beside.path().to_owned()), || Some(others.clone()));
        // The app could not write beside itself, or never ran.
        assert_eq!(found(), Some(others.clone()));
        // Its history is off. Then there is none, and never that of another copy.
        fs::write(beside.path().join(file::SETTINGS), "{}").unwrap();
        assert_eq!(found().as_deref(), Some(beside.path()));
        fs::remove_file(beside.path().join(file::SETTINGS)).unwrap();
        fs::write(beside.path().join(file::HISTORY), "").unwrap();
        assert_eq!(found().as_deref(), Some(beside.path()));
        assert_eq!(folder(None, || Some(others.clone())), Some(others.clone()));
    }
}

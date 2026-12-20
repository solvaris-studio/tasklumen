//! Switches an entry of the user that starts by itself on or off, the way Windows does it.

use crate::{
    query::path_filter::LocalPath,
    win::{
        calendar, refused,
        startup::{APPROVED, RUN, known_folder},
    },
};
use std::fs;
use tasklumen_core::model::{Refused, StartupSource, switched};
use windows::Win32::UI::Shell::FOLDERID_Startup;
use windows_registry::{CURRENT_USER, Key, Type};

pub(crate) fn switch_startup(source: StartupSource, entry: &str, on: bool) -> Result<(), Refused> {
    let (kind, is_there) = match source {
        StartupSource::UserRun => ("Run", is_value(CURRENT_USER, entry)),
        StartupSource::UserFolder => ("StartupFolder", is_file(entry)),
        // The others need an administrator, or Windows keeps their switch elsewhere.
        _ => return Err(Refused::AccessDenied),
    };
    // Nothing is written for an entry that is gone by now, or has another name than it seems.
    if !is_there {
        return Err(Refused::NotFound);
    }
    switch(CURRENT_USER, kind, entry, on, calendar())
}

fn is_value(root: &Key, entry: &str) -> bool {
    let key = root.open(RUN);
    !entry.contains('\0') && key.is_ok_and(|key| key.get_type(entry).is_ok())
}

fn is_file(entry: &str) -> bool {
    if entry.is_empty() || entry.contains(['\\', '/', ':', '\0']) {
        return false;
    }
    let folder = known_folder(&FOLDERID_Startup).ok();
    let path = folder.and_then(|folder| LocalPath::check(&format!(r"{folder}\{entry}")).ok());
    path.is_some_and(|path| fs::metadata(path.as_str()).is_ok_and(|file| file.is_file()))
}

fn switch(root: &Key, kind: &str, entry: &str, on: bool, now: u64) -> Result<(), Refused> {
    let path = format!(r"{APPROVED}\{kind}");
    let value = match root.open(&path).and_then(|key| key.get_value(entry)) {
        Ok(value) if value.ty() == Type::Bytes => Some(value.to_vec()),
        // Something that we do not understand is not changed.
        Ok(_) => return Err(Refused::Failed(0)),
        Err(error) => match refused(&error) {
            Refused::NotFound => None,
            other => return Err(other),
        },
    };
    let bytes = switched(value.as_deref(), on, now).map_err(|_| Refused::Failed(0))?;
    let Some(bytes) = bytes else { return Ok(()) };
    // The key is missing until something has been switched for the first time.
    let key = root.create(&path).map_err(|error| refused(&error))?;
    let written = key.set_bytes(entry, Type::Bytes, &bytes);
    written.map_err(|error| refused(&error))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A key of this test alone, which goes when the test ends.
    struct Own(Key, String);

    impl Own {
        fn new(name: &str) -> Self {
            let path = format!(r"Software\Tasklumen test {name} {}", std::process::id());
            Self(CURRENT_USER.create(&path).unwrap(), path)
        }
    }

    impl Drop for Own {
        fn drop(&mut self) {
            let _ = CURRENT_USER.remove_tree(&self.1);
        }
    }

    #[test]
    fn an_entry_goes_off_and_on_again_and_the_others_stay() {
        let own = Own::new("switch");
        let root = &own.0;
        let read = |kind: &str, entry: &str| {
            let key = root.open(format!(r"{APPROVED}\{kind}")).ok()?;
            Some(key.get_value(entry).ok()?.to_vec())
        };
        let set = |on, now| switch(root, "Run", "Harbor Sync", on, now);
        // Nobody has ever switched it off, so there is nothing to write.
        assert_eq!(set(true, 5), Ok(()));
        assert!(root.open(APPROVED).is_err());
        assert_eq!(set(false, 5), Ok(()));
        let off = vec![3, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(read("Run", "Harbor Sync"), Some(off.clone()));
        // It stays off since then.
        assert_eq!(set(false, 9), Ok(()));
        assert_eq!(read("Run", "Harbor Sync"), Some(off));
        assert_eq!(set(true, 9), Ok(()));
        let on = vec![2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(read("Run", "Harbor Sync"), Some(on));
        assert_eq!(read("Run", "Other"), None);
        assert_eq!(read("StartupFolder", "Harbor Sync"), None);
    }

    #[test]
    fn a_value_of_somebody_else_is_not_changed() {
        let own = Own::new("foreign");
        let key = own.0.create(format!(r"{APPROVED}\Run")).unwrap();
        key.set_string("text", "aaaaa").unwrap();
        key.set_bytes("short", Type::Bytes, &[2; 11]).unwrap();
        for entry in ["text", "short"] {
            let refused = Err(Refused::Failed(0));
            assert_eq!(switch(&own.0, "Run", entry, false, 5), refused);
        }
        assert_eq!(key.get_string("text").unwrap(), "aaaaa");
        assert_eq!(key.get_value("short").unwrap().to_vec(), vec![2; 11]);
    }

    #[test]
    fn what_is_not_there_or_needs_an_administrator_is_refused() {
        let set = |source, entry| switch_startup(source, entry, false);
        let gone = "Tasklumen test, no such entry";
        for source in [StartupSource::UserRun, StartupSource::UserFolder] {
            assert_eq!(set(source, gone), Err(Refused::NotFound));
        }
        for entry in ["", "..", r"..\a.lnk", "a:b", "a\0b"] {
            assert_eq!(
                set(StartupSource::UserFolder, entry),
                Err(Refused::NotFound)
            );
        }
        for source in [
            StartupSource::MachineRun,
            StartupSource::MachineRun32,
            StartupSource::CommonFolder,
            StartupSource::ScheduledTask,
            StartupSource::Package,
        ] {
            assert_eq!(set(source, gone), Err(Refused::AccessDenied));
        }
    }
}

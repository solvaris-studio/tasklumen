//! What a copy of the user finishes after its files were exchanged (`service.md` 11.6, P5). Setup
//! exchanges them when it installs over a per-user copy, and the app when it updates itself
//! ([`super::own`]). Both may be interrupted, and the version before may still wait for this one to prove
//! itself.
//!
//! Once the version before has ended, what is left of it goes, or the old files come back after an
//! exchange that did not end ([`exchange::tidy`]). A per-user copy then corrects the version in its
//! entry in Settings > Apps, which still names the version before if setup could not write it.

use crate::uninstall;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;
use tasklumen_ipc::names::registry;
use tasklumen_ipc::version::AppVersion;
use tasklumen_ipc::win::error::Result;
use tasklumen_ipc::win::registry::{Hive, Registry, Value};
use tasklumen_ipc::win::token::Token;
use tasklumen_update::win::{copy, exchange};

/// How often to look whether the version before has ended, once a second. It waits at most 30
/// seconds for the proof of this one ([`tasklumen_update::win::proof::TIME`]), and ends right after
/// it.
const LOOKS: u32 = 60;
const PAUSE: Duration = Duration::from_secs(1);

/// A copy that changes its own files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// It has an entry in Settings > Apps.
    ForOneUser,
    Portable,
}

/// Begins on a thread of its own, if this program is such a copy. Once the start is settled.
pub(super) fn settled() {
    let Some((folder, kind)) = this_copy() else {
        return;
    };
    let work = move || {
        let Ok(own) = AppVersion::this() else {
            return;
        };
        finish(
            &Folder { folder, kind },
            &Hive::current_user(),
            own.as_str(),
        );
    };
    if let Err(error) = thread::Builder::new().name("exchange".into()).spawn(work) {
        eprintln!("What an update has left is not tidied up: {error}");
    }
}

/// The folder of this program and its kind. Setup updates the installed copy, and Scoop those that
/// it has installed.
///
/// `None` also while this program has administrator rights: the folder belongs to the user, so any of
/// his programs could lead the renames somewhere else. The next normal start does the work.
pub(super) fn this_copy() -> Option<(PathBuf, Kind)> {
    // Unknown counts as yes.
    let facts = Token::of_this_process().and_then(|token| token.facts());
    if facts.ok().is_none_or(|facts| facts.elevated) {
        return None;
    }
    let program = std::env::current_exe().ok()?;
    let folder = program.parent()?.to_owned();
    if copy::is_from_scoop(&folder).unwrap_or(true) {
        return None;
    }
    let kind = if uninstall::is_copy_for_one_user() {
        Kind::ForOneUser
    } else if copy::is_portable(&folder).unwrap_or(false) {
        Kind::Portable
    } else {
        return None;
    };
    Some((folder, kind))
}

/// The folder of a copy. Tests have one of their own.
trait Place {
    fn kind(&self) -> Kind;
    /// See [`exchange::is_unfinished`].
    fn is_unfinished(&self) -> Result<bool>;
    fn pause(&self);
    fn tidy(&self) -> Result<()>;
}

struct Folder {
    folder: PathBuf,
    kind: Kind,
}

impl Place for Folder {
    fn kind(&self) -> Kind {
        self.kind
    }

    fn is_unfinished(&self) -> Result<bool> {
        exchange::is_unfinished(&self.folder)
    }

    fn pause(&self) {
        thread::sleep(PAUSE);
    }

    fn tidy(&self) -> Result<()> {
        exchange::tidy(&self.folder)
    }
}

/// How far [`finish`] got.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Finished {
    Done,
    /// The version before still runs, or a program still uses its file. A later start goes on.
    Waits,
    Failed,
}

/// `user` is `HKEY_CURRENT_USER`, and `own` the version of this program.
fn finish(place: &impl Place, user: &dyn Registry, own: &str) -> Finished {
    let mut looks = 0;
    loop {
        match place.is_unfinished() {
            Ok(false) => break,
            Ok(true) if looks < LOOKS => {
                looks += 1;
                place.pause();
            }
            Ok(true) => return Finished::Waits,
            Err(error) => {
                eprintln!("Whether an update has ended is not known: {error}");
                return Finished::Failed;
            }
        }
    }
    if let Err(error) = place.tidy() {
        eprintln!("What an update has left is still there: {error}");
        return Finished::Failed;
    }
    if place.kind() == Kind::ForOneUser
        && let Err(error) = correct_entry(user, own)
    {
        eprintln!("Settings > Apps may show another version: {error}");
        return Finished::Failed;
    }
    Finished::Done
}

/// Writes the version of this program into the entry, if it names another one. A copy without an
/// entry gets none.
fn correct_entry(user: &dyn Registry, own: &str) -> Result<()> {
    let named = user.text(registry::UNINSTALL, registry::DISPLAY_VERSION)?;
    match named {
        Some(named) if named != own => user.write(
            registry::UNINSTALL,
            registry::DISPLAY_VERSION,
            &Value::from_text(own),
        ),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::fs;
    use tasklumen_ipc::names::file;
    use tasklumen_ipc::win::error::WinError;
    use tasklumen_ipc::win::registry::Lasting;
    use tasklumen_ipc::win::testing::FakeRegistry;
    use tasklumen_update::package::PackedFile;
    use tasklumen_update::win::exchange::Exchange;
    use windows::Win32::Foundation::ERROR_ACCESS_DENIED;

    const OWN: &str = "0.1.0-beta.9";
    const BEFORE: &str = "0.1.0-beta.8";

    /// A folder in which the version before ends after so many looks, if ever.
    struct Fake {
        kind: Kind,
        ends_after: Option<u32>,
        looks: Cell<u32>,
        tidied: Cell<bool>,
        tidy_fails: bool,
    }

    impl Fake {
        fn new(kind: Kind, ends_after: Option<u32>) -> Self {
            Self {
                kind,
                ends_after,
                looks: Cell::new(0),
                tidied: Cell::new(false),
                tidy_fails: false,
            }
        }
    }

    impl Place for Fake {
        fn kind(&self) -> Kind {
            self.kind
        }

        fn is_unfinished(&self) -> Result<bool> {
            Ok(self.ends_after.is_none_or(|ends| self.looks.get() < ends))
        }

        fn pause(&self) {
            self.looks.set(self.looks.get() + 1);
        }

        fn tidy(&self) -> Result<()> {
            if self.tidy_fails {
                return Err(WinError::new("delete a file", ERROR_ACCESS_DENIED));
            }
            self.tidied.set(true);
            Ok(())
        }
    }

    /// The entry of a per-user copy, as setup has written it.
    fn entry(version: &str) -> FakeRegistry {
        let user = FakeRegistry::new();
        user.create_key(registry::UNINSTALL, Lasting::Always)
            .unwrap();
        let version = Value::from_text(version);
        user.write(registry::UNINSTALL, registry::DISPLAY_VERSION, &version)
            .unwrap();
        user
    }

    fn named(user: &FakeRegistry) -> Option<String> {
        user.text(registry::UNINSTALL, registry::DISPLAY_VERSION)
            .unwrap()
    }

    #[test]
    fn what_is_left_goes_once_the_version_before_has_ended() {
        let place = Fake::new(Kind::ForOneUser, Some(3));
        let user = entry(BEFORE);
        assert_eq!(finish(&place, &user, OWN), Finished::Done);
        assert_eq!(place.looks.get(), 3);
        assert!(place.tidied.get());
        assert_eq!(named(&user).as_deref(), Some(OWN));

        // Nothing waits after a normal start.
        let place = Fake::new(Kind::ForOneUser, Some(0));
        let user = entry(OWN);
        assert_eq!(finish(&place, &user, OWN), Finished::Done);
        assert_eq!(place.looks.get(), 0);
        assert_eq!(named(&user).as_deref(), Some(OWN));
    }

    #[test]
    fn a_version_before_that_does_not_end_is_left_to_a_later_start() {
        let place = Fake::new(Kind::ForOneUser, None);
        let user = entry(BEFORE);
        assert_eq!(finish(&place, &user, OWN), Finished::Waits);
        assert_eq!(place.looks.get(), LOOKS);
        assert!(!place.tidied.get());
        assert_eq!(named(&user).as_deref(), Some(BEFORE));
    }

    #[test]
    fn only_the_entry_of_a_copy_for_one_user_is_corrected() {
        // A portable copy leaves no traces in Windows.
        let place = Fake::new(Kind::Portable, Some(0));
        let user = entry(BEFORE);
        assert_eq!(finish(&place, &user, OWN), Finished::Done);
        assert!(place.tidied.get());
        assert_eq!(named(&user).as_deref(), Some(BEFORE));

        // A copy for one user without an entry does not get one.
        let place = Fake::new(Kind::ForOneUser, Some(0));
        let user = FakeRegistry::new();
        assert_eq!(finish(&place, &user, OWN), Finished::Done);
        assert_eq!(named(&user), None);
        assert!(user.keys(r"SOFTWARE\Microsoft").unwrap().is_empty());

        // Files that may be the old ones again: the entry stays as it was.
        let mut place = Fake::new(Kind::ForOneUser, Some(0));
        place.tidy_fails = true;
        let user = entry(BEFORE);
        assert_eq!(finish(&place, &user, OWN), Finished::Failed);
        assert_eq!(named(&user).as_deref(), Some(BEFORE));
    }

    #[test]
    fn the_files_of_the_version_before_go_from_a_real_folder() {
        let folder = tempfile::tempdir().unwrap();
        let dll = "tasklumen-help.dll";
        fs::write(folder.path().join(file::APP), "old app").unwrap();
        fs::write(folder.path().join(dll), "old help").unwrap();
        let files = [
            PackedFile {
                name: file::APP,
                bytes: b"new app",
            },
            PackedFile {
                name: dll,
                bytes: b"new help",
            },
        ];
        drop(Exchange::new(folder.path(), &files).unwrap());
        let names = || {
            let mut names: Vec<_> = fs::read_dir(folder.path())
                .unwrap()
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .collect();
            names.sort();
            names
        };
        assert!(names().len() > 2, "{:?}", names());

        let place = Folder {
            folder: folder.path().to_owned(),
            kind: Kind::Portable,
        };
        assert_eq!(finish(&place, &FakeRegistry::new(), OWN), Finished::Done);
        assert_eq!(names(), [dll, file::APP]);
        let app = fs::read(folder.path().join(file::APP)).unwrap();
        assert_eq!(app, b"new app");
    }
}

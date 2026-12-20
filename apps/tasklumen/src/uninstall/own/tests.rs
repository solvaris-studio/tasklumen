use super::*;
use std::{cell::RefCell, fs::File, os::windows::fs::OpenOptionsExt};
use tasklumen_ipc::win::registry::{Lasting, Value as RegistryValue};
use tasklumen_ipc::win::testing::FakeRegistry;

/// A desktop that writes down what was done.
struct Fake {
    user: FakeRegistry,
    data: Option<PathBuf>,
    /// What the user answers. `None`: nobody may ask.
    answer: Option<Answer>,
    /// The app of the copy does not end.
    stays_running: bool,
    later_fails: bool,
    done: RefCell<Vec<String>>,
}

impl Fake {
    fn new(answer: Option<Answer>) -> Self {
        Self {
            user: FakeRegistry::new(),
            data: None,
            answer,
            stays_running: false,
            later_fails: false,
            done: RefCell::default(),
        }
    }

    fn did(&self, what: impl Into<String>) {
        self.done.borrow_mut().push(what.into());
    }

    fn done(&self) -> Vec<String> {
        self.done.borrow().clone()
    }
}

impl Place for Fake {
    fn user(&self) -> Option<&dyn Registry> {
        Some(&self.user)
    }

    fn data(&self) -> Option<PathBuf> {
        self.data.clone()
    }

    fn ask(&self, data: Option<&Path>) -> Answer {
        self.did(format!("ask, data: {}", data.is_some()));
        self.answer.expect("nobody may ask")
    }

    fn close(&self, _: &Path) -> bool {
        self.did("close");
        !self.stays_running
    }

    fn tell(&self, stays: &Stays) {
        self.did(format!("tell {stays:?}"));
    }

    fn delete_data(&self, _: &Path) {
        self.did("delete data");
    }

    fn turn_off_autostart(&self) {
        self.did("autostart off");
    }

    fn remove_shortcut(&self) {
        self.did("shortcut");
    }

    fn delete_later(&self, _: &Copy) -> io::Result<()> {
        self.did("later");
        if self.later_fails {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok(())
    }
}

/// A copy as setup leaves it, with a folder of the user's own in it.
fn copy() -> (tempfile::TempDir, Copy) {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("Programs").join(PRODUCT);
    fs::create_dir_all(folder.join("mine")).unwrap();
    for name in [file::APP, file::CLI, "license-mit.txt", "tasklumen.exe.old"] {
        fs::write(folder.join(name), name).unwrap();
    }
    fs::write(folder.join("mine").join("notes.txt"), "mine").unwrap();
    let app = folder.join(file::APP);
    (root, Copy { folder, app })
}

fn write_entry(user: &FakeRegistry, folder: &Path) {
    let text = |text: &str| RegistryValue::from_text(text);
    user.create_key(registry::UNINSTALL, Lasting::Always)
        .unwrap();
    user.write(registry::UNINSTALL, "DisplayName", &text(PRODUCT))
        .unwrap();
    let location = folder.display().to_string();
    user.write(registry::UNINSTALL, LOCATION, &text(&location))
        .unwrap();
}

fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

fn has_entry(user: &FakeRegistry) -> bool {
    user.text(registry::UNINSTALL, LOCATION).unwrap().is_some()
}

#[test]
fn a_copy_goes_with_its_files_and_its_entry() {
    let (_root, copy) = copy();
    let mut fake = Fake::new(Some(Answer::Remove { data: true }));
    fake.data = Some(copy.folder.join("data"));
    write_entry(&fake.user, &copy.folder);
    assert_eq!(remove(&fake, &copy, true), exit::OK);
    assert_eq!(
        fake.done(),
        [
            "ask, data: true",
            "close",
            "autostart off",
            "shortcut",
            "delete data",
            "later"
        ]
    );
    // The running app goes after this process, and what the user put there stays.
    assert_eq!(names(&copy.folder), ["mine", file::APP]);
    assert!(!has_entry(&fake.user));
    assert_eq!(
        fake.user.keys(registry::UNINSTALL).unwrap(),
        Vec::<String>::new()
    );
}

#[test]
fn nothing_changes_without_a_yes() {
    let (_root, copy) = copy();
    let fake = Fake::new(Some(Answer::Keep));
    write_entry(&fake.user, &copy.folder);
    let before = names(&copy.folder);
    assert_eq!(remove(&fake, &copy, true), exit::NOT_REMOVED);
    assert_eq!(fake.done(), ["ask, data: false"]);
    assert_eq!(names(&copy.folder), before);
    assert!(has_entry(&fake.user));
}

#[test]
fn an_app_that_does_not_end_keeps_everything() {
    let (_root, copy) = copy();
    let mut fake = Fake::new(Some(Answer::Remove { data: true }));
    fake.stays_running = true;
    write_entry(&fake.user, &copy.folder);
    let before = names(&copy.folder);
    assert_eq!(remove(&fake, &copy, true), exit::NOT_REMOVED);
    assert_eq!(fake.done(), ["ask, data: false", "close", "tell Running"]);
    assert_eq!(names(&copy.folder), before);
    assert!(has_entry(&fake.user));
}

#[test]
fn a_file_in_use_keeps_the_rest_of_the_copy() {
    let (_root, copy) = copy();
    let fake = Fake::new(Some(Answer::Remove { data: false }));
    write_entry(&fake.user, &copy.folder);
    // As a running `tl.exe` holds it: nobody may delete it.
    let held = File::options()
        .read(true)
        .share_mode(0)
        .open(copy.folder.join(file::CLI))
        .unwrap();
    assert_eq!(remove(&fake, &copy, true), exit::NOT_REMOVED);
    drop(held);
    assert_eq!(
        fake.done(),
        [
            "ask, data: false",
            "close",
            &format!("tell InUse([{:?}])", file::CLI)
        ]
    );
    // The app still works, and the entry is there to try again.
    assert_eq!(names(&copy.folder), ["mine", file::APP, file::CLI]);
    assert!(has_entry(&fake.user));
}

#[test]
fn without_a_question_the_settings_and_the_history_stay() {
    let (_root, copy) = copy();
    let mut fake = Fake::new(None);
    fake.data = Some(copy.folder.join("data"));
    fake.later_fails = true;
    write_entry(&fake.user, &copy.folder);
    // Nobody is told either.
    assert_eq!(remove(&fake, &copy, false), exit::NOT_REMOVED);
    assert_eq!(fake.done(), ["close", "autostart off", "shortcut", "later"]);
    fake.later_fails = false;
    assert_eq!(remove(&fake, &copy, false), exit::OK);
}

#[test]
fn the_entry_of_another_folder_stays() {
    let (root, copy) = copy();
    let fake = Fake::new(Some(Answer::Remove { data: false }));
    let other = root.path().join("Other");
    fs::create_dir(&other).unwrap();
    fs::write(other.join(file::APP), "other").unwrap();
    write_entry(&fake.user, &other);
    assert_eq!(remove(&fake, &copy, true), exit::OK);
    assert!(has_entry(&fake.user));
}

#[test]
fn the_command_reads_the_paths_from_its_variables() {
    for name in [APP, FOLDER] {
        assert!(LATER.contains(&format!("\"%{name}%\"")), "{name}");
    }
    // `/s`: cmd takes away the first and the last quote, and keeps those inside.
    assert!(LATER.starts_with("/d /q /s /c \"") && LATER.ends_with('"'));
}

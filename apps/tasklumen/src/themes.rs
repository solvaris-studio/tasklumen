//! The theme of the windows (`system.md` 2): the choice in the settings, and the folder in which the
//! user puts themes that other people have written.
//!
//! The settings are read once the start is settled, but the theme belongs to the first frame. So a
//! thread reads them ahead of the window, and only reads. A theme from a file is in the settings with
//! all its colours, so that no start reads another file for it.

use crate::{files, settings};
use parking_lot::Mutex;
use std::{
    ffi::OsString,
    fs,
    io::{self, Read as _},
    os::windows::process::CommandExt as _,
    path::Path,
    process::Command,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};
use tasklumen_ipc::win::folders;
use tasklumen_ui::{
    ThemeControl, ThemeFile, changed_file,
    theme::{self, MOST_BYTES, Refused, SharedTheme, ThemeChoice},
};

/// In the folder of the files of the user. Only a click makes it, and the app never deletes it.
const FOLDER: &str = "themes";
/// So many files are shown, the first ones by name.
const MOST_FILES: usize = 40;
/// So much of the folder is looked at.
const MOST_ENTRIES: usize = 1000;
/// The first window waits no longer than this. A choice that comes later shows as soon as it is there.
const MOST_WAIT: Duration = Duration::from_millis(50);

/// The choice as the windows show it.
static NOW: Mutex<ThemeChoice> = Mutex::new(ThemeChoice::Windows);
/// What [`read_ahead`] finds.
static AHEAD: Mutex<Option<mpsc::Receiver<ThemeChoice>>> = Mutex::new(None);
/// The files as they were read last.
static FILES: Mutex<Option<Arc<[ThemeFile]>>> = Mutex::new(None);
/// Settings asked for the files before the settings were read.
static ASKED: AtomicBool = AtomicBool::new(false);
/// Wakes the thread of the windows after a change. One waiting note is enough.
static CHANGES: Mutex<Option<async_channel::Sender<()>>> = Mutex::new(None);

/// Reads the choice while everything else for the first window is made ready. It writes nothing.
pub(crate) fn read_ahead() {
    let (found, ahead) = mpsc::sync_channel(1);
    let work = move || {
        let folder = files::folder_to_read();
        let choice = folder.map(|folder| settings::theme_in(&folder));
        let _ = found.send(choice.unwrap_or_default());
    };
    if in_background("theme-ahead", work) {
        *AHEAD.lock() = Some(ahead);
    }
}

/// On the thread of the windows, before the first one: it has the theme from its first frame on.
pub(crate) fn before_the_first_window() {
    let Some(ahead) = AHEAD.lock().take() else {
        return;
    };
    match ahead.recv_timeout(MOST_WAIT) {
        Ok(choice) => {
            *NOW.lock() = choice;
            show();
        }
        Err(error) => eprintln!("The first window does not wait for its theme: {error}"),
    }
}

/// On the thread of the windows: they have the theme that is chosen now.
pub(crate) fn show() {
    let choice = NOW.lock().clone();
    theme::choose(&choice);
}

/// What tells the thread of the windows about changes that did not come from it.
pub(crate) fn changes() -> async_channel::Receiver<()> {
    let (sender, changes) = async_channel::bounded(1);
    *CHANGES.lock() = Some(sender);
    changes
}

fn changed() {
    if let Some(changes) = CHANGES.lock().as_ref() {
        // Full: the last note is still waiting, and what it finds then is the newest.
        let _ = changes.try_send(());
    }
}

/// The start is settled: from now on the settings count. They say something else than before if they
/// were read too late, or if a portable copy may not write beside itself.
pub(crate) fn settled() {
    in_background("theme", || {
        settings::load();
        {
            let mut now = NOW.lock();
            let kept = settings::current().look.theme();
            if *now != kept {
                *now = kept;
                changed();
            }
        }
        if ASKED.swap(false, Ordering::SeqCst) {
            read_files();
        }
    });
}

/// The control that Settings uses.
#[derive(Debug)]
pub(crate) struct Control {
    /// Whether this start has the settings of the user. Without them the choice lasts until its end.
    pub(crate) keeps: bool,
}

impl ThemeControl for Control {
    fn choice(&self) -> ThemeChoice {
        NOW.lock().clone()
    }

    fn choose(&self, choice: ThemeChoice) {
        let mut now = NOW.lock();
        if !self.keeps || settings::change(|settings| settings.look.set_theme(&choice)) {
            *now = choice;
        }
    }

    fn files(&self) -> Option<Arc<[ThemeFile]>> {
        self.keeps.then(|| FILES.lock().clone().unwrap_or_default())
    }

    fn look(&self) {
        if !self.keeps {
            return;
        }
        ASKED.store(true, Ordering::SeqCst);
        // Otherwise `settled` looks.
        if settings::are_read() && ASKED.swap(false, Ordering::SeqCst) {
            in_background("themes", read_files);
        }
    }

    fn open_folder(&self) {
        if !self.keeps {
            return;
        }
        in_background("themes-folder", || {
            if let Err(error) = open_folder() {
                eprintln!("The folder for themes could not be opened: {error}");
            }
        });
    }
}

/// Returns whether it runs.
fn in_background(name: &str, work: impl FnOnce() + Send + 'static) -> bool {
    let started = thread::Builder::new().name(name.into()).spawn(work);
    if let Err(error) = &started {
        eprintln!("The thread {name} could not start: {error}");
    }
    started.is_ok()
}

/// Reads the folder again. If the file of the chosen theme has other colours now, the settings take them.
fn read_files() {
    let Some(folder) = files::folder() else {
        return;
    };
    let files: Arc<[ThemeFile]> = read_folder(&folder.join(FOLDER)).into();
    let mut is_new = {
        let before = FILES.lock().replace(files.clone());
        before.as_deref().unwrap_or_default() != &*files
    };
    {
        let mut now = NOW.lock();
        if let Some(choice) = changed_file(&now, &files)
            && settings::change(|settings| settings.look.set_theme(&choice))
        {
            *now = choice;
            is_new = true;
        }
    }
    if is_new {
        changed();
    }
}

/// Real files that end in `.json`, by name. Nothing if there is no folder.
fn read_folder(folder: &Path) -> Vec<ThemeFile> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .take(MOST_ENTRIES)
        .flatten()
        // Not a link: what it leads to may be a device or lie in the network.
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| {
            let kind = Path::new(name).extension();
            kind.is_some_and(|kind| kind.eq_ignore_ascii_case("json"))
        })
        .collect();
    names.sort_by_key(|name| name.to_lowercase());
    names.truncate(MOST_FILES);
    let read = |name: &String| ThemeFile::new(name, read_file(&folder.join(name)));
    names.iter().filter_map(read).collect()
}

fn read_file(file: &Path) -> Result<SharedTheme, Refused> {
    let mut bytes = Vec::new();
    fs::File::open(file)
        .and_then(|file| file.take(MOST_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|_| Refused::Unreadable)?;
    if bytes.len() as u64 > MOST_BYTES {
        return Err(Refused::TooLarge);
    }
    let text = std::str::from_utf8(&bytes).map_err(|_| Refused::Unreadable)?;
    SharedTheme::read(text)
}

fn open_folder() -> io::Result<()> {
    let folder = files::folder().ok_or(io::ErrorKind::NotFound)?.join(FOLDER);
    fs::create_dir_all(&folder)?;
    let system = folders::system32().map_err(io::Error::other)?;
    let windows = system.parent().ok_or(io::ErrorKind::NotFound)?;
    // The name of a folder has no quotation mark, so the path cannot leave the quotes around it.
    let mut path = OsString::from("\"");
    path.push(&folder);
    path.push("\"");
    Command::new(windows.join("explorer.exe"))
        .raw_arg(path)
        .spawn()
        .map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DUSK: &str = r#"{ "name": "Dusk", "mode": "dark" }"#;

    #[test]
    fn only_small_files_of_the_folder_itself_are_read() {
        let folder = tempfile::tempdir().unwrap();
        let folder = folder.path();
        assert_eq!(read_folder(&folder.join("missing")), []);
        fs::write(folder.join("b.json"), DUSK).unwrap();
        fs::write(folder.join("A.JSON"), DUSK).unwrap();
        fs::write(folder.join("readme.txt"), DUSK).unwrap();
        fs::create_dir(folder.join("c.json")).unwrap();
        let large = format!("{DUSK}{}", " ".repeat(MOST_BYTES as usize));
        fs::write(folder.join("large.json"), large).unwrap();
        fs::write(folder.join("picture.json"), [0xff, 0xd8, 0xff]).unwrap();
        let file = |name: &str, theme| ThemeFile::new(name, theme).unwrap();
        let dusk = || SharedTheme::read(DUSK);
        assert_eq!(
            read_folder(folder),
            [
                file("A.JSON", dusk()),
                file("b.json", dusk()),
                file("large.json", Err(Refused::TooLarge)),
                file("picture.json", Err(Refused::Unreadable)),
            ]
        );
    }

    #[test]
    fn a_folder_with_many_files_shows_the_first_ones() {
        let folder = tempfile::tempdir().unwrap();
        for at in 0..MOST_FILES + 3 {
            fs::write(folder.path().join(format!("{at:03}.json")), DUSK).unwrap();
        }
        let files = read_folder(folder.path());
        assert_eq!(files.len(), MOST_FILES);
        let first = ThemeFile::new("000.json", SharedTheme::read(DUSK)).unwrap();
        assert_eq!(files[0], first);
    }

    /// Without the settings of the user, the choice lasts until the end of this start.
    #[test]
    fn a_start_without_settings_remembers_the_choice() {
        let control = Control { keeps: false };
        assert_eq!(control.choice(), ThemeChoice::Windows);
        assert_eq!(control.files(), None);
        control.choose(ThemeChoice::Own("heather"));
        assert_eq!(control.choice(), ThemeChoice::Own("heather"));
        // Nobody has read the settings here, so a control that keeps the choice changes nothing.
        let keeps = Control { keeps: true };
        keeps.choose(ThemeChoice::Own("enamel"));
        assert_eq!(keeps.choice(), ThemeChoice::Own("heather"));
        control.choose(ThemeChoice::Windows);
    }
}

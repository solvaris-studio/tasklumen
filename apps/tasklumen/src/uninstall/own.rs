//! A copy for one user removes itself with the command of its entry in Settings > Apps
//! (`service.md` 10.4). It has no setup program and needs no administrator.
//!
//! Nothing goes before the user has answered and the running app of this copy has ended. Then the
//! files of the copy go first: if one stays, everything else stays too, and so the entry with which
//! the user can try again. The running program goes last, after its process has ended.

use super::{delete, has_files};
use crate::{autostart, files, startup};
use std::{
    fs, io,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};
use tasklumen_ipc::{
    names::{PRODUCT, exit, file, registry},
    win::{
        file::FileId,
        folders,
        instance::{self, Found},
        registry::{Hive, Registry},
        wide::Wide,
    },
};
use tasklumen_ui::{Texts, Value};
use windows::Win32::{
    System::Threading::CREATE_NO_WINDOW,
    UI::WindowsAndMessaging::{
        IDCANCEL, IDNO, IDYES, MB_DEFBUTTON1, MB_DEFBUTTON2, MB_ICONERROR, MB_ICONWARNING, MB_OK,
        MB_SETFOREGROUND, MB_TOPMOST, MB_YESNO, MB_YESNOCANCEL, MESSAGEBOX_RESULT,
        MESSAGEBOX_STYLE, MessageBoxW,
    },
};

#[cfg(test)]
mod tests;

/// How long the running app may take to save and to end.
const CLOSE: Duration = Duration::from_secs(10);

/// The value of the entry in Settings > Apps that names the folder of the copy.
const LOCATION: &str = "InstallLocation";

/// The folder of a copy for one user, and its app.
pub(super) struct Copy {
    pub(super) folder: PathBuf,
    pub(super) app: PathBuf,
}

/// The copy for one user that this program is, if it is one: the app in the folder in which setup
/// puts it, and no portable copy.
pub(super) fn of_this_program() -> Option<Copy> {
    let program = std::env::current_exe().ok()?;
    if folders::portable(&program).is_some() {
        return None;
    }
    let folder = programs()?;
    let app = folder.join(file::APP);
    is_same_file(&program, &app).then_some(Copy { folder, app })
}

fn programs() -> Option<PathBuf> {
    #[cfg(feature = "fault-switches")]
    if let Some(folder) = crate::faults::programs() {
        return Some(folder);
    }
    Some(
        folders::local_app_data()
            .ok()?
            .join("Programs")
            .join(PRODUCT),
    )
}

/// The path of a program may be another one to the same file.
fn is_same_file(one: &Path, other: &Path) -> bool {
    matches!((FileId::of_path(one), FileId::of_path(other)), (Ok(one), Ok(other)) if one == other)
}

/// What the user wants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Answer {
    /// Remove the copy. `data`: the settings and the history too.
    Remove { data: bool },
    /// Change nothing.
    Keep,
}

/// Why the copy is still there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Stays {
    /// Its app has not ended.
    Running,
    /// Programs use these files of the copy.
    InUse(Vec<String>),
    /// Everything else is gone, but Windows has not taken the program to delete it later.
    Program(PathBuf),
}

/// What removing a copy touches outside its folder. Tests have their own.
pub(super) trait Place {
    /// `HKEY_CURRENT_USER`. `None` in a test, which never touches it.
    fn user(&self) -> Option<&dyn Registry>;
    /// The folder with the settings and the history, if there are any.
    fn data(&self) -> Option<PathBuf>;
    fn ask(&self, data: Option<&Path>) -> Answer;
    /// Asks the running Tasklumen to save and to end if it is this copy. Returns whether no app
    /// of this copy runs now.
    fn close(&self, app: &Path) -> bool;
    fn tell(&self, stays: &Stays);
    fn delete_data(&self, folder: &Path);
    fn turn_off_autostart(&self);
    fn remove_shortcut(&self);
    /// Deletes the app after this process has ended, and then its folder if it is empty.
    fn delete_later(&self, copy: &Copy) -> io::Result<()>;
}

/// Returns the exit code. A copy that is gone ends with [`exit::OK`], also if the settings and the
/// history stay: whoever removes it without asking, such as winget, needs to know only that.
pub(super) fn remove(place: &impl Place, copy: &Copy, may_ask: bool) -> u32 {
    let data = place.data();
    let answer = if may_ask {
        place.ask(data.as_deref())
    } else {
        Answer::Remove { data: false }
    };
    let Answer::Remove { data: delete_data } = answer else {
        return exit::NOT_REMOVED;
    };
    let stays = |stays: Stays| {
        if may_ask {
            place.tell(&stays);
        }
        exit::NOT_REMOVED
    };
    if !place.close(&copy.app) {
        return stays(Stays::Running);
    }
    let in_use = remove_files(copy);
    if !in_use.is_empty() {
        return stays(Stays::InUse(in_use));
    }
    place.turn_off_autostart();
    place.remove_shortcut();
    if delete_data && let Some(folder) = &data {
        place.delete_data(folder);
    }
    if let Some(user) = place.user()
        && let Err(error) = remove_entry(user, copy)
    {
        eprintln!("The entry in Settings > Apps stays: {error}");
    }
    match place.delete_later(copy) {
        Ok(()) => exit::OK,
        Err(error) => {
            eprintln!("The program cannot be deleted after it has ended: {error}");
            stays(Stays::Program(copy.folder.clone()))
        }
    }
}

/// Deletes every file of the copy but its running app. Folders and links in it belong to somebody
/// else. Returns the names of the files that stay.
fn remove_files(copy: &Copy) -> Vec<String> {
    let entries = match fs::read_dir(&copy.folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Vec::new(),
        Err(_) => return vec![copy.folder.display().to_string()],
    };
    let mut stay = Vec::new();
    for entry in entries {
        let Ok(entry) = entry else {
            stay.push(copy.folder.display().to_string());
            continue;
        };
        let name = entry.file_name().to_string_lossy().into_owned();
        let is_file = entry.file_type().is_ok_and(|kind| kind.is_file());
        if !is_file || name.eq_ignore_ascii_case(file::APP) {
            continue;
        }
        if fs::remove_file(entry.path()).is_err() {
            stay.push(name);
        }
    }
    stay.sort();
    stay
}

/// The entry in Settings > Apps, if it names this copy.
fn remove_entry(user: &dyn Registry, copy: &Copy) -> tasklumen_ipc::win::error::Result<()> {
    let Some(location) = user.text(registry::UNINSTALL, LOCATION)? else {
        return Ok(());
    };
    if !is_same_file(&Path::new(&location).join(file::APP), &copy.app) {
        return Ok(());
    }
    for name in user.values(registry::UNINSTALL)? {
        user.delete(registry::UNINSTALL, &name)?;
    }
    user.delete_empty_key(registry::UNINSTALL).map(drop)
}

/// The real desktop of the signed-in user.
pub(super) struct Desktop {
    user: Option<Hive>,
    texts: Texts,
}

impl Desktop {
    pub(super) fn new() -> Self {
        Self {
            user: (!in_test()).then(Hive::current_user),
            texts: Texts::english(),
        }
    }

    fn say(&self, id: &str, args: &[(&str, Value)]) -> String {
        self.texts.text(id, args).unwrap_or_else(|| id.to_owned())
    }

    fn show(&self, text: &str, style: MESSAGEBOX_STYLE) -> MESSAGEBOX_RESULT {
        let (Ok(text), Ok(title)) = (Wide::new(text), Wide::new(PRODUCT)) else {
            return IDCANCEL;
        };
        let style = style | MB_SETFOREGROUND | MB_TOPMOST;
        // SAFETY: both texts end with a 0 and outlive the call.
        unsafe { MessageBoxW(None, text.pcwstr(), title.pcwstr(), style) }
    }
}

/// The entry of the one Tasklumen of a test, which never touches what the user has.
fn test_instance() -> Option<String> {
    #[cfg(feature = "fault-switches")]
    return crate::faults::instance();
    #[cfg(not(feature = "fault-switches"))]
    None
}

fn in_test() -> bool {
    test_instance().is_some()
}

impl Place for Desktop {
    fn user(&self) -> Option<&dyn Registry> {
        self.user.as_ref().map(|user| user as &dyn Registry)
    }

    fn data(&self) -> Option<PathBuf> {
        files::folder().filter(|folder| matches!(has_files(folder), Ok(true)))
    }

    /// With settings and history, "No" is the button for Enter: it removes the copy and keeps them,
    /// because a history that is deleted does not come back.
    fn ask(&self, data: Option<&Path>) -> Answer {
        let ask = self.say("uninstall-own-ask", &[]);
        let Some(data) = data else {
            let answer = self.show(&ask, MB_YESNO | MB_DEFBUTTON1 | MB_ICONWARNING);
            return if answer == IDYES {
                Answer::Remove { data: false }
            } else {
                Answer::Keep
            };
        };
        let folder = [("folder", Value::Text(data.display().to_string()))];
        let text = format!("{ask}\n\n{}", self.say("uninstall-own-data", &folder));
        match self.show(&text, MB_YESNOCANCEL | MB_DEFBUTTON2 | MB_ICONWARNING) {
            IDYES => Answer::Remove { data: true },
            IDNO => Answer::Remove { data: false },
            _ => Answer::Keep,
        }
    }

    fn close(&self, app: &Path) -> bool {
        let found = match test_instance() {
            Some(name) => instance::find_at(&name),
            None => instance::find(),
        };
        match found {
            Ok(Found::Nobody) => true,
            Ok(Found::Running(running)) => {
                let image = running.process.image();
                let is_ours = image.is_ok_and(|image| is_same_file(&image, app));
                !is_ours || running.close(CLOSE).unwrap_or(false)
            }
            // Nobody can talk to it, so nobody knows whether it is this copy.
            Ok(Found::Unreachable) | Err(_) => false,
        }
    }

    fn tell(&self, stays: &Stays) {
        match stays {
            Stays::Running => {
                let text = self.say("uninstall-own-running", &[]);
                if self.show(&text, MB_YESNO | MB_DEFBUTTON1 | MB_ICONERROR) == IDYES {
                    startup::open_windows_task_manager();
                }
            }
            Stays::InUse(names) => {
                let names = [("files", Value::Text(names.join(", ")))];
                self.show(
                    &self.say("uninstall-own-in-use", &names),
                    MB_OK | MB_ICONERROR,
                );
            }
            Stays::Program(folder) => {
                let folder = [("folder", Value::Text(folder.display().to_string()))];
                let text = self.say("uninstall-own-program", &folder);
                self.show(&text, MB_OK | MB_ICONERROR);
            }
        }
    }

    fn delete_data(&self, folder: &Path) {
        if let Err(error) = delete(folder) {
            eprintln!("Settings and history could not be deleted: {error}");
        }
    }

    fn turn_off_autostart(&self) {
        autostart::set(false);
    }

    fn remove_shortcut(&self) {
        if in_test() {
            return;
        }
        let Ok(menu) = folders::start_menu() else {
            return;
        };
        match fs::remove_file(menu.join(format!("{PRODUCT}.lnk"))) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                eprintln!("The entry in the Start menu stays: {error}");
            }
            _ => {}
        }
    }

    fn delete_later(&self, copy: &Copy) -> io::Result<()> {
        let system = folders::system32().map_err(io::Error::other)?;
        Command::new(system.join("cmd.exe"))
            .raw_arg(LATER)
            .env(APP, &copy.app)
            .env(FOLDER, &copy.folder)
            // Not the folder that it deletes.
            .current_dir(&system)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW.0)
            .spawn()
            .map(drop)
    }
}

/// The variables in which [`LATER`] gets its paths. So a path is never read as a command, whatever
/// it contains, and one with `%` in it is not expanded a second time.
const APP: &str = "TASKLUMEN_GONE_APP";
const FOLDER: &str = "TASKLUMEN_GONE_FOLDER";

/// Windows deletes the file of a program only after its process has ended. So `cmd.exe` tries once
/// a second for a minute, then deletes the folder if it is empty. `ping` to this PC is the pause
/// that works without a console window; nothing leaves the PC.
const LATER: &str = concat!(
    r#"/d /q /s /c "for /l %n in (1,1,60) do @(if exist "%TASKLUMEN_GONE_APP%" ("#,
    r#"del /f /q "%TASKLUMEN_GONE_APP%" >nul 2>&1 & "#,
    r#"if exist "%TASKLUMEN_GONE_APP%" ping -n 2 127.0.0.1 >nul 2>&1)) & "#,
    r#"rmdir "%TASKLUMEN_GONE_FOLDER%" >nul 2>&1""#,
);

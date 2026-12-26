//! The settings of the user, in `settings.json` beside the history (`contracts.md` 10).
//!
//! The file is read once the start is settled, and written by a thread of its own after each
//! change: first a new file, and once that is on the disk it takes the place of the old one, so that
//! a crash never leaves half a file. Only the end of the program does not wait for a slow disk, see
//! [`finish`]. Whatever a newer version wrote and this one does not know stays in the file.
//!
//! Only a file that is not there means the defaults. While there is one that cannot be read, nobody
//! knows what the user chose: nothing is recorded, asked or written. A damaged one is set aside
//! under another name before a new one is written, see [`after_damage`].

use crate::{files, tray::Place};
use parking_lot::{Condvar, Mutex};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::{
    fs,
    io::{self, Read as _, Write as _},
    path::Path,
    sync::{Arc, mpsc},
    thread,
    time::{Duration, Instant, SystemTime},
};
use tasklumen_core::{
    history::{Choices, KEEP_DAYS, NotRecorded},
    model::{AppKey, Speed},
};
use tasklumen_ipc::names::file;
use tasklumen_ui::{
    Assistants as Allowed, AssistantsControl, CrashChoice, SpeedControl, WidgetSize,
};

/// In the folder of the files of the user.
const FILE: &str = file::SETTINGS;
/// Where the settings are written before they take the place of the file. The end of the program has
/// a name of its own, because a slow write can still hold the other file.
const NEW: &str = "settings.json.new";
const NEW_AT_THE_END: &str = "settings.json.end";
/// A larger file is not read (`contracts.md` 5.2), and none is written.
const MOST: u64 = 64 * 1024;
/// A damaged file gets this name, with the time in seconds since 1970 between the two parts.
const SET_ASIDE: [&str; 2] = ["settings.bad-", ".json"];

/// Another program can have the file open for a moment, for example to look for viruses. So long it
/// is tried again, and so often.
const PATIENCE: Duration = Duration::from_secs(5);
const PAUSE: Duration = Duration::from_millis(100);

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Settings {
    pub(crate) window: Window,
    pub(crate) history: History,
    pub(crate) tray: Tray,
    pub(crate) widget: Widget,
    assistants: Assistants,
    pub(crate) updates: Updates,
    pub(crate) crash_reports: Crashes,
    /// What a newer version wrote.
    #[serde(flatten)]
    others: Map<String, Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Window {
    /// One of [`SPEEDS`]. It stays as it was written, so that a word of a newer version loses only
    /// itself, not the whole file.
    #[serde(skip_serializing_if = "Option::is_none")]
    speed: Option<Value>,
    #[serde(flatten)]
    others: Map<String, Value>,
}

/// The speeds as the file names them. "Paused" is not one of them: it ends with its window.
const SPEEDS: [(Speed, &str); 3] = [
    (Speed::High, "high"),
    (Speed::Normal, "normal"),
    (Speed::Low, "low"),
];

impl Window {
    fn speed(&self) -> Speed {
        let word = self.speed.as_ref().and_then(Value::as_str);
        let known = SPEEDS.iter().find(|(_, name)| Some(*name) == word);
        known.map_or(Speed::default(), |(speed, _)| *speed)
    }

    fn set_speed(&mut self, speed: Speed) {
        if let Some((_, name)) = SPEEDS.iter().find(|(known, _)| *known == speed) {
            self.speed = Some(Value::from(*name));
        }
    }
}

/// What Settings changes of the update speed.
pub(crate) struct UpdateSpeed;

impl SpeedControl for UpdateSpeed {
    fn speed(&self) -> Speed {
        let settings = CURRENT.lock();
        settings
            .as_ref()
            .map_or(Speed::default(), |settings| settings.window.speed())
    }

    fn set_speed(&self, speed: Speed) {
        if self.speed() != speed {
            change(|settings| settings.window.set_speed(speed));
        }
    }
}

/// What AI assistants may read. `tl mcp` reads this in the file before each answer, so the names
/// stay as they are.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Assistants {
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    now: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    history: bool,
    #[serde(flatten)]
    others: Map<String, Value>,
}

/// What Settings changes of it.
pub(crate) struct ForAssistants;

impl AssistantsControl for ForAssistants {
    fn allowed(&self) -> Allowed {
        let settings = CURRENT.lock();
        settings.as_ref().map_or(Allowed::default(), |settings| {
            let Assistants { now, history, .. } = settings.assistants;
            Allowed { now, history }
        })
    }

    fn allow(&self, what: Allowed) {
        change(|settings| {
            settings.assistants.now = what.now;
            settings.assistants.history = what.history;
        });
    }
}

/// Whether this copy may ask for a new version, and when a server last answered
/// (`contracts.md` [C53]). Like the speed, a value that cannot be read loses only itself.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Updates {
    /// The answer of the user in the app. Without one, the answer given to setup counts.
    #[serde(skip_serializing_if = "Option::is_none")]
    check: Option<Value>,
    /// In seconds since 1970.
    #[serde(skip_serializing_if = "Option::is_none")]
    checked: Option<Value>,
    #[serde(flatten)]
    others: Map<String, Value>,
}

impl Updates {
    pub(crate) fn check(&self) -> Option<bool> {
        self.check.as_ref().and_then(Value::as_bool)
    }

    pub(crate) fn set_check(&mut self, on: bool) {
        self.check = Some(Value::from(on));
    }

    pub(crate) fn checked(&self) -> Option<i64> {
        self.checked.as_ref().and_then(Value::as_i64)
    }

    pub(crate) fn set_checked(&mut self, at: i64) {
        self.checked = Some(Value::from(at));
    }
}

/// What happens after a crash. Like the speed, a word that is not known loses only itself, and means
/// that nothing is sent.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Crashes {
    /// One of [`CRASH_CHOICES`].
    #[serde(skip_serializing_if = "Option::is_none")]
    send: Option<Value>,
    #[serde(flatten)]
    others: Map<String, Value>,
}

/// The choices as the file names them.
const CRASH_CHOICES: [(CrashChoice, &str); 3] = [
    (CrashChoice::Never, "never"),
    (CrashChoice::Ask, "ask"),
    (CrashChoice::Always, "always"),
];

impl Crashes {
    pub(crate) fn choice(&self) -> CrashChoice {
        let word = self.send.as_ref().and_then(Value::as_str);
        let known = CRASH_CHOICES.iter().find(|(_, name)| Some(*name) == word);
        known.map_or(CrashChoice::Never, |(choice, _)| *choice)
    }

    pub(crate) fn choose(&mut self, choice: CrashChoice) {
        let known = CRASH_CHOICES.iter().find(|(known, _)| *known == choice);
        self.send = known.map(|(_, name)| Value::from(*name));
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Tray {
    /// Whether Tasklumen stays in the tray when its window closes. `None`: the user was not asked
    /// yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) stay: Option<bool>,
    #[serde(flatten)]
    others: Map<String, Value>,
}

/// The floating widget. What cannot be read loses only itself, as with the speed.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Widget {
    /// One of [`WIDGETS`]. Without it there is no widget.
    #[serde(skip_serializing_if = "Option::is_none")]
    size: Option<Value>,
    /// The screen on which it stood last, as Windows calls it.
    #[serde(skip_serializing_if = "Option::is_none")]
    screen: Option<Value>,
    /// Where it stands on each screen: its corner, and how far it is from there.
    #[serde(skip_serializing_if = "Option::is_none")]
    places: Option<Value>,
    #[serde(flatten)]
    others: Map<String, Value>,
}

/// The sizes of the widget as the file names them.
const WIDGETS: [(WidgetSize, &str); 3] = [
    (WidgetSize::Small, "small"),
    (WidgetSize::Medium, "medium"),
    (WidgetSize::Large, "large"),
];

/// The corners as the file names them: whether it is at the right, and at the bottom.
const CORNERS: [((bool, bool), &str); 4] = [
    ((false, false), "top-left"),
    ((true, false), "top-right"),
    ((false, true), "bottom-left"),
    ((true, true), "bottom-right"),
];

impl Widget {
    pub(crate) fn size(&self) -> Option<WidgetSize> {
        let word = self.size.as_ref()?.as_str()?;
        let known = WIDGETS.iter().find(|(_, name)| *name == word);
        known.map(|(size, _)| *size)
    }

    pub(crate) fn set_size(&mut self, size: Option<WidgetSize>) {
        let known = WIDGETS.iter().find(|(known, _)| Some(*known) == size);
        self.size = known.map(|(_, name)| Value::from(*name));
    }

    pub(crate) fn screen(&self) -> Option<&str> {
        self.screen.as_ref()?.as_str()
    }

    /// Where it stood on this screen. Without a place it is at the lower right.
    pub(crate) fn place(&self, screen: &str) -> Place {
        let read = || {
            let place = self.places.as_ref()?.get(screen)?;
            let corner = place.get("corner")?.as_str()?;
            let ((at_right, at_bottom), _) = *CORNERS.iter().find(|(_, name)| *name == corner)?;
            let far = |name: &str| {
                let far = place.get(name)?.as_f64()? as f32;
                (0. ..=100_000.).contains(&far).then_some(far)
            };
            Some(Place {
                at_right,
                at_bottom,
                x: far("x")?,
                y: far("y")?,
            })
        };
        read().unwrap_or_default()
    }

    /// It stands here now.
    pub(crate) fn set_place(&mut self, screen: &str, place: Place) {
        let corner = (place.at_right, place.at_bottom);
        let corner = CORNERS.iter().find(|(known, _)| *known == corner);
        let place = serde_json::json!({
            "corner": corner.map(|(_, name)| *name),
            "x": place.x,
            "y": place.y,
        });
        self.screen = Some(Value::from(screen));
        match self.places.as_mut().and_then(Value::as_object_mut) {
            Some(places) => _ = places.insert(screen.to_owned(), place),
            None => self.places = Some(serde_json::json!({ screen: place })),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct History {
    pub(crate) keep: bool,
    /// One of [`KEEP_DAYS`].
    pub(crate) keep_days: u32,
    /// Until when nothing is recorded, in seconds since 1970, UTC. So a pause lasts also when
    /// Tasklumen starts again before its end.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) paused_until: Option<i64>,
    /// The apps that are recorded only in the sum of all others, with the names that Settings
    /// shows: the one place that keeps them (`rules.md` 8).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) not_recorded: Vec<App>,
    /// Whether a window has said that a history is kept.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(crate) told: bool,
    /// The file before this one was damaged, and perhaps the history was off in it. So nothing is
    /// recorded until a window has said again that a history is kept.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(crate) waits: bool,
    #[serde(flatten)]
    others: Map<String, Value>,
}

/// An app in the list of those that are not recorded. The key stays text here, so that one that
/// cannot be read loses only itself, not the whole file.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct App {
    pub(crate) key: String,
    pub(crate) name: String,
}

impl History {
    /// Whether a window still has to say that a history is kept.
    pub(crate) fn is_news(&self) -> bool {
        !self.told || self.waits
    }

    /// The list as the history knows it. What is not the key of an app is left out.
    pub(crate) fn not_recorded(&self) -> Vec<NotRecorded> {
        let read = |app: &App| {
            Some(NotRecorded {
                key: AppKey::try_from(Arc::<str>::from(app.key.as_str())).ok()?,
                name: app.name.clone(),
            })
        };
        self.not_recorded.iter().filter_map(read).collect()
    }

    pub(crate) fn set_not_recorded(&mut self, apps: &[NotRecorded]) {
        let write = |app: &NotRecorded| App {
            key: app.key.to_string(),
            name: app.name.clone(),
        };
        self.not_recorded = apps.iter().map(write).collect();
    }
}

impl Default for History {
    fn default() -> Self {
        Self {
            keep: true,
            keep_days: 30,
            paused_until: None,
            not_recorded: Vec::new(),
            told: false,
            waits: false,
            others: Map::new(),
        }
    }
}

/// `None` until the file was read, which begins once the start is settled. Until then the defaults
/// count, and nothing is written.
static CURRENT: Mutex<Option<Settings>> = Mutex::new(None);
static CHOICES: Mutex<Choices> = Mutex::new(Choices::Known);
/// One write at a time. Each one writes the newest settings.
static WRITING: Mutex<()> = Mutex::new(());
static SAVER: Saver = Saver::new();
/// How many changes are not in the file yet.
static UNSAVED: Mutex<usize> = Mutex::new(0);
static SAVED: Condvar = Condvar::new();

/// One change, until it is in the file or cannot get there.
struct Unsaved;

impl Unsaved {
    fn new() -> Self {
        *UNSAVED.lock() += 1;
        Self
    }
}

impl Drop for Unsaved {
    fn drop(&mut self) {
        *UNSAVED.lock() -= 1;
        SAVED.notify_all();
    }
}

/// Before the program ends: waits until every change is in the file. Returns whether it is.
///
/// A disk with much to do can take longer than Windows gives a program at the end of its session. So
/// after half of the time the settings are saved without waiting for it. Windows has them then, and
/// writes them also when this program is gone: only a power cut in these seconds could lose them.
pub(crate) fn finish(at_most: Duration) -> bool {
    let start = Instant::now();
    let are_saved = are_saved(at_most / 2);
    // Nothing was read, so there is nothing to save.
    let Some(newest) = CURRENT.lock().clone() else {
        return are_saved;
    };
    // A change that could not be saved does not wait any more, so this looks at the file too.
    if are_saved && SAVER.has(&newest, (at_most / 2).saturating_sub(start.elapsed())) {
        return true;
    }
    let Some(folder) = files::folder() else {
        return false;
    };
    let left = at_most.saturating_sub(start.elapsed());
    let (done, is_done) = mpsc::channel();
    let save = move || {
        let _ = done.send(patiently(left, || SAVER.save_at_once(&folder, current)));
    };
    // Also this can take long, and nobody waits longer than allowed.
    let saves = thread::Builder::new().name("settings-end".into());
    saves.spawn(save).is_ok() && matches!(is_done.recv_timeout(left), Ok(Ok(())))
}

fn are_saved(at_most: Duration) -> bool {
    let until = Instant::now() + at_most;
    let mut unsaved = UNSAVED.lock();
    while *unsaved > 0 {
        if SAVED.wait_until(&mut unsaved, until).timed_out() {
            return *unsaved == 0;
        }
    }
    true
}

/// The settings, from the file if nobody has read it yet. Not before the start is settled, and not on
/// the thread of the window: it waits for a file that cannot be read for a moment. `None`: it still
/// cannot be read, and this start does not try again.
pub(crate) fn load() -> Option<Settings> {
    /// Whether the tries have ended without the settings. One thread tries, the others wait for it.
    static GAVE_UP: Mutex<bool> = Mutex::new(false);
    let mut gave_up = GAVE_UP.lock();
    if let Some(settings) = CURRENT.lock().clone() {
        return Some(settings);
    }
    if *gave_up {
        return None;
    }
    let folder = files::folder();
    let folder = folder.ok_or_else(|| io::Error::other("Windows did not say where data lie"));
    let settings = folder.and_then(|folder| {
        patiently(PATIENCE, || {
            read(&folder).inspect_err(|_| *CHOICES.lock() = Choices::Unknown)
        })
    });
    match settings {
        Ok(settings) => {
            *CHOICES.lock() = if settings.history.waits {
                Choices::Lost
            } else {
                Choices::Known
            };
            // Only a change has to be saved, also after a damaged file.
            *SAVER.placed.lock() = Some(settings.clone());
            *CURRENT.lock() = Some(settings.clone());
            Some(settings)
        }
        Err(error) => {
            eprintln!("The settings cannot be read, so nothing is recorded: {error}");
            *CHOICES.lock() = Choices::Unknown;
            *gave_up = true;
            None
        }
    }
}

/// Tries again for a while if it fails.
fn patiently<T>(at_most: Duration, mut act: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    let start = Instant::now();
    loop {
        match act() {
            Err(_) if start.elapsed() < at_most => thread::sleep(PAUSE),
            result => return result,
        }
    }
}

/// Whether the file was read, or is not there.
pub(crate) fn are_read() -> bool {
    CURRENT.lock().is_some()
}

/// What is known of the choices of the user.
pub(crate) fn choices() -> Choices {
    *CHOICES.lock()
}

/// The settings as they are now.
pub(crate) fn current() -> Settings {
    CURRENT.lock().clone().unwrap_or_default()
}

/// Changes the settings, and writes them on a thread of its own. Until they are read it changes
/// nothing and says `false`, so that the defaults never overwrite a file that was not read. The
/// same for a change that no start could read again, because the file would be too large.
pub(crate) fn change(how: impl FnOnce(&mut Settings)) -> bool {
    {
        let mut current = CURRENT.lock();
        let Some(settings) = current.as_mut() else {
            return false;
        };
        let mut changed = settings.clone();
        how(&mut changed);
        if let Err(error) = written(&changed) {
            eprintln!("The settings were not changed: {error}");
            return false;
        }
        *settings = changed;
    }
    let unsaved = Unsaved::new();
    let write = move || {
        let _unsaved = unsaved;
        let _one = WRITING.lock();
        let Some(folder) = files::folder() else {
            return;
        };
        if let Err(error) = SAVER.save(&folder, PATIENCE, current) {
            eprintln!("The settings were not saved: {error}");
        }
    };
    if let Err(error) = thread::Builder::new().name("settings".into()).spawn(write) {
        eprintln!("The settings were not saved: {error}");
    }
    true
}

/// What is in the place of the file.
enum Found {
    Nothing,
    /// It is no file of settings, or too large for one.
    Damaged,
    Settings(Box<Settings>),
}

/// An error: there is a file, and it cannot be read now.
fn look(file: &Path) -> io::Result<Found> {
    let mut bytes = Vec::new();
    let file = match fs::File::open(file) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Found::Nothing),
        file => file?,
    };
    if file.take(MOST + 1).read_to_end(&mut bytes)? as u64 > MOST {
        eprintln!("The settings file is too large.");
        return Ok(Found::Damaged);
    }
    Ok(match parsed(&bytes) {
        Ok(settings) => Found::Settings(Box::new(settings)),
        Err(error) => {
            eprintln!("The settings file is damaged: {error}");
            Found::Damaged
        }
    })
}

/// The settings in this folder. An error: there are some, and they cannot be read now.
fn read(folder: &Path) -> io::Result<Settings> {
    Ok(match look(&folder.join(FILE))? {
        Found::Settings(settings) => *settings,
        Found::Damaged => after_damage(),
        // The program can end after it has set a damaged file aside and before the new one has its
        // name.
        Found::Nothing if has_new(folder)? && has_set_aside(folder)? => after_damage(),
        Found::Nothing => Settings::default(),
    })
}

/// The defaults, but nothing that the user may have turned off goes on by itself: the history waits
/// until a window has said that it is kept, and the update check until the user turns it on.
fn after_damage() -> Settings {
    let mut settings = Settings::default();
    settings.history.waits = true;
    settings.updates.set_check(false);
    settings
}

fn parsed(text: &[u8]) -> serde_json::Result<Settings> {
    let mut settings: Settings = serde_json::from_slice(text)?;
    if !KEEP_DAYS.contains(&settings.history.keep_days) {
        settings.history.keep_days = History::default().keep_days;
    }
    Ok(settings)
}

/// The text of the file. An error if [`look`] would not take it.
fn written(settings: &Settings) -> io::Result<String> {
    let fits = |text: &String| text.len() as u64 <= MOST;
    let text = serde_json::to_string_pretty(settings)?;
    let text = if fits(&text) {
        text
    } else {
        serde_json::to_string(settings)?
    };
    if fits(&text) {
        Ok(text)
    } else {
        Err(io::Error::other("they are too large for the file"))
    }
}

/// Puts the settings into the file.
struct Saver {
    /// What the next start would read there: what this one has read, or what it has put there since.
    /// Locked while a new file takes the place of the old one.
    placed: Mutex<Option<Settings>>,
}

impl Saver {
    const fn new() -> Self {
        Self {
            placed: Mutex::new(None),
        }
    }

    /// Whether the file has these settings. If that is not known in this time, it does not.
    fn has(&self, settings: &Settings, at_most: Duration) -> bool {
        let placed = self.placed.try_lock_for(at_most);
        placed.is_some_and(|placed| placed.as_ref() == Some(settings))
    }

    /// Saves the `newest` settings, and tries again for a while if the file is in use. An error: the
    /// file is as it was.
    fn save(
        &self,
        folder: &Path,
        at_most: Duration,
        newest: impl Fn() -> Settings,
    ) -> io::Result<()> {
        let start = Instant::now();
        let left = || at_most.saturating_sub(start.elapsed());
        let (file, new) = (folder.join(FILE), folder.join(NEW));
        loop {
            let settings = newest();
            if self.placed.lock().as_ref() == Some(&settings) {
                return Ok(());
            }
            let text = written(&settings)?;
            // Beside a file that cannot be read nothing is written.
            patiently(left(), || look(&file))?;
            patiently(left(), || {
                fs::create_dir_all(folder)?;
                write_new(&new, &text)
            })?;
            let is_newest = patiently(left(), || {
                let mut placed = self.placed.lock();
                // The disk can take long. What came meanwhile is not replaced by something older.
                let is_newest = newest() == settings;
                if is_newest && placed.as_ref() != Some(&settings) {
                    place(&new, &file)?;
                    *placed = Some(settings.clone());
                }
                Ok(is_newest)
            })?;
            if is_newest {
                return Ok(());
            }
        }
    }

    /// The same, once and without waiting until the disk has them.
    fn save_at_once(&self, folder: &Path, newest: impl Fn() -> Settings) -> io::Result<()> {
        let (file, new) = (folder.join(FILE), folder.join(NEW_AT_THE_END));
        let mut placed = self.placed.lock();
        let settings = newest();
        if placed.as_ref() == Some(&settings) {
            return Ok(());
        }
        look(&file)?;
        fs::create_dir_all(folder)?;
        fs::write(&new, written(&settings)?)?;
        place(&new, &file)?;
        *placed = Some(settings);
        Ok(())
    }
}

/// The new file takes the place of the old one in one step. A damaged one is set aside before.
fn place(new: &Path, file: &Path) -> io::Result<()> {
    if matches!(look(file)?, Found::Damaged) {
        set_aside(file)?;
    }
    fs::rename(new, file)
}

/// All of it is on the disk afterwards. Otherwise a power cut after the renaming could leave a file
/// with the right name and nothing in it.
fn write_new(file: &Path, text: &str) -> io::Result<()> {
    let mut file = fs::File::create(file)?;
    file.write_all(text.as_bytes())?;
    #[cfg(feature = "fault-switches")]
    crate::faults::disk();
    file.sync_all()
}

/// Whether the program ended before the new file had its name.
fn has_new(folder: &Path) -> io::Result<bool> {
    Ok(folder.join(NEW).try_exists()? || folder.join(NEW_AT_THE_END).try_exists()?)
}

/// Gives the damaged file a name that nothing has yet.
fn set_aside(file: &Path) -> io::Result<()> {
    let [begin, end] = SET_ASIDE;
    let since = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    let mut at = since.map_or(0, |since| since.as_secs());
    loop {
        let to = file.with_file_name(format!("{begin}{at}{end}"));
        if !to.try_exists()? {
            return fs::rename(file, to);
        }
        at += 1;
    }
}

/// Whether a file with this name is a damaged one that was set aside.
pub(crate) fn is_set_aside(name: &str) -> bool {
    let [begin, end] = SET_ASIDE;
    let at = name.strip_prefix(begin).and_then(|at| at.strip_suffix(end));
    at.is_some_and(|at| !at.is_empty() && at.bytes().all(|digit| digit.is_ascii_digit()))
}

fn has_set_aside(folder: &Path) -> io::Result<bool> {
    let entries = match fs::read_dir(folder) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        entries => entries?,
    };
    for entry in entries {
        if entry?.file_name().to_str().is_some_and(is_set_aside) {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, os::windows::fs::OpenOptionsExt as _};

    fn parse(text: &str) -> Settings {
        parsed(text.as_bytes()).unwrap()
    }

    fn write(folder: &Path, settings: &Settings) -> io::Result<()> {
        Saver::new().save(folder, Duration::ZERO, || settings.clone())
    }

    /// The names in the folder, in their order.
    fn names(folder: &Path) -> Vec<String> {
        let entries = fs::read_dir(folder).unwrap();
        let names = entries.map(|entry| entry.unwrap().file_name().into_string().unwrap());
        let mut names: Vec<_> = names.collect();
        names.sort();
        names
    }

    const OFF: &str = r#"{ "history": { "keep": false }, "updates": { "check": false } }"#;

    #[test]
    fn only_a_missing_file_means_the_defaults() {
        let folder = tempfile::tempdir().unwrap();
        assert_eq!(read(folder.path()).unwrap(), Settings::default());
        let missing = folder.path().join("missing");
        assert_eq!(read(&missing).unwrap(), Settings::default());
        let history = Settings::default().history;
        assert!(history.keep && !history.waits);
    }

    #[test]
    fn a_file_that_is_in_use_is_read_a_moment_later_and_never_overwritten() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join(FILE);
        fs::write(&file, OFF).unwrap();
        let mut alone = fs::File::options();
        alone.read(true).share_mode(0);
        let held = alone.open(&file).unwrap();
        let result = patiently(Duration::from_millis(250), || read(folder.path()));
        assert!(result.is_err(), "the defaults would turn the history on");
        assert!(write(folder.path(), &Settings::default()).is_err());
        let saver = Saver::new();
        let at_the_end = saver.save_at_once(folder.path(), Settings::default);
        assert!(at_the_end.is_err());
        assert_eq!(names(folder.path()), [FILE], "nothing is left beside it");

        let other = thread::spawn(move || {
            thread::sleep(PAUSE * 3);
            drop(held);
        });
        let settings = patiently(Duration::from_secs(20), || read(folder.path())).unwrap();
        other.join().unwrap();
        assert_eq!(settings, parse(OFF));
        assert_eq!(fs::read_to_string(&file).unwrap(), OFF);
    }

    #[test]
    fn while_the_file_cannot_be_replaced_the_new_one_is_not_written_again() {
        const FILE_SHARE_READ: u32 = 1;
        let folder = tempfile::tempdir().unwrap();
        let (file, new) = (folder.path().join(FILE), folder.path().join(NEW));
        fs::write(&file, OFF).unwrap();
        let mut reads = fs::File::options();
        let held = reads.read(true).share_mode(FILE_SHARE_READ).open(&file);
        let saver = Saver::new();
        let tries = Duration::from_secs(2);
        assert!(saver.save(folder.path(), tries, Settings::default).is_err());
        let age = fs::metadata(new).unwrap().modified().unwrap().elapsed();
        assert!(age.unwrap() > tries / 2);
        assert_eq!(fs::read_to_string(&file).unwrap(), OFF);
        // The end has to try again.
        assert!(!saver.has(&Settings::default(), Duration::ZERO));
        drop(held);
        saver.save(folder.path(), tries, Settings::default).unwrap();
        assert!(saver.has(&Settings::default(), Duration::ZERO));
        assert_eq!(names(folder.path()), [FILE]);
        assert_eq!(read(folder.path()).unwrap(), Settings::default());
    }

    #[test]
    fn a_slow_write_never_replaces_something_newer() {
        let folder = tempfile::tempdir().unwrap();
        let folder = folder.path();
        let saver = Saver::new();
        let days = |days| {
            let mut settings = parse(OFF);
            settings.history.keep_days = days;
            settings
        };
        // The user changes something while the disk is busy with the change before.
        let asked = Cell::new(0);
        let newest = || {
            asked.set(asked.get() + 1);
            days(if asked.get() == 1 { 1 } else { 7 })
        };
        saver.save(folder, PAUSE, newest).unwrap();
        assert_eq!(read(folder).unwrap(), days(7));

        // The same, and then the program ends. The next version already uses the file.
        const NEXT: &str = r#"{ "of": "the next version" }"#;
        let asked = Cell::new(0);
        let newest = || {
            asked.set(asked.get() + 1);
            if asked.get() > 1 {
                return days(30);
            }
            saver.save_at_once(folder, || days(30)).unwrap();
            assert_eq!(read(folder).unwrap(), days(30));
            fs::write(folder.join(FILE), NEXT).unwrap();
            days(1)
        };
        saver.save(folder, PAUSE, newest).unwrap();
        assert_eq!(fs::read_to_string(folder.join(FILE)).unwrap(), NEXT);
    }

    #[test]
    fn also_the_end_sets_a_damaged_file_aside() {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join(FILE), "{").unwrap();
        let saver = Saver::new();
        saver.save_at_once(folder.path(), after_damage).unwrap();
        let aside = names(folder.path()).remove(0);
        assert!(is_set_aside(&aside), "{aside}");
        assert_eq!(names(folder.path()), [aside.as_str(), FILE]);
        assert_eq!(read(folder.path()).unwrap(), after_damage());
    }

    /// Half a file, an empty one, one of zeros as after a power cut, and one that is too large.
    fn damaged() -> [Vec<u8>; 4] {
        let large = format!("{{ \"x\": \"{}\" }}", "a".repeat(MOST as usize));
        [
            OFF.as_bytes()[..30].to_vec(),
            Vec::new(),
            vec![0; 60],
            large.into_bytes(),
        ]
    }

    #[test]
    fn after_a_damaged_or_large_file_the_history_waits_for_the_user() {
        for damaged in damaged() {
            let folder = tempfile::tempdir().unwrap();
            let folder = folder.path();
            fs::write(folder.join(FILE), &damaged).unwrap();
            let mut settings = read(folder).unwrap();
            assert!(settings.history.waits && !settings.history.told);
            assert_eq!(settings.updates.check(), Some(false));
            assert_eq!(names(folder), [FILE], "reading changes nothing");

            // Another change does not end the waiting, also not for the next start.
            settings.window.set_speed(Speed::Low);
            write(folder, &settings).unwrap();
            let aside = names(folder).remove(0);
            assert!(is_set_aside(&aside), "{aside}");
            assert_eq!(names(folder), [aside.as_str(), FILE]);
            assert_eq!(fs::read(folder.join(&aside)).unwrap(), damaged);
            assert_eq!(read(folder).unwrap(), settings);

            settings.history.waits = false;
            write(folder, &settings).unwrap();
            assert!(!read(folder).unwrap().history.waits);
            assert_eq!(names(folder).len(), 2, "a good file is not set aside");
        }
    }

    #[test]
    fn no_damaged_file_takes_the_place_of_another() {
        let folder = tempfile::tempdir().unwrap();
        for text in ["one", "two", "three"] {
            fs::write(folder.path().join(FILE), text).unwrap();
            write(folder.path(), &Settings::default()).unwrap();
        }
        assert_eq!(names(folder.path()).len(), 4);
    }

    #[test]
    fn a_crash_between_writing_and_renaming_changes_no_choice() {
        let folder = tempfile::tempdir().unwrap();
        let folder = folder.path();
        let new = folder.join(NEW);
        fs::write(folder.join(FILE), OFF).unwrap();
        for left in ["{ \"history\": ", "{}"] {
            fs::write(&new, left).unwrap();
            assert_eq!(read(folder).unwrap(), parse(OFF));
        }
        write(folder, &parse(OFF)).unwrap();
        assert_eq!(names(folder), [FILE]);

        // The old file was damaged and is set aside, and the new one has not its name yet.
        fs::write(folder.join(FILE), "{").unwrap();
        fs::write(&new, "{}").unwrap();
        set_aside(&folder.join(FILE)).unwrap();
        assert!(read(folder).unwrap().history.waits);
        fs::rename(&new, folder.join(NEW_AT_THE_END)).unwrap();
        assert!(read(folder).unwrap().history.waits);
        fs::remove_file(folder.join(NEW_AT_THE_END)).unwrap();

        // A user who deletes the file begins again as at the first start.
        write(folder, &Settings::default()).unwrap();
        fs::remove_file(folder.join(FILE)).unwrap();
        assert_eq!(read(folder).unwrap(), Settings::default());
    }

    #[test]
    fn nothing_is_written_that_could_not_be_read_again() {
        let folder = tempfile::tempdir().unwrap();
        let mut settings = parse(OFF);
        write(folder.path(), &settings).unwrap();
        let app = |at: usize| App {
            key: format!("exe:harbor labs/{at}.exe"),
            name: "Harbor".into(),
        };
        // With a line for each value it would be too large.
        settings.history.not_recorded = (0..900).map(app).collect();
        let lines = serde_json::to_string_pretty(&settings).unwrap();
        assert!(lines.len() as u64 > MOST);
        write(folder.path(), &settings).unwrap();
        assert_eq!(read(folder.path()).unwrap(), settings);

        settings.history.not_recorded = (0..2000).map(app).collect();
        assert!(write(folder.path(), &settings).is_err());
        let kept = read(folder.path()).unwrap();
        assert_eq!(kept.history.not_recorded.len(), 900);
        assert_eq!(names(folder.path()), [FILE]);
    }

    #[test]
    fn only_the_name_of_a_file_that_was_set_aside_is_known() {
        assert!(is_set_aside("settings.bad-1766000000.json"));
        for other in [
            FILE,
            "settings.json.new",
            "settings.bad-.json",
            "settings.bad-idea.json",
            "settings.bad-1766000000.json.txt",
            "my settings.bad-1766000000.json",
        ] {
            assert!(!is_set_aside(other), "{other}");
        }
    }

    #[test]
    fn a_length_that_is_not_offered_becomes_the_default() {
        let settings = parse(r#"{ "history": { "keep": false, "keep_days": 3 } }"#);
        assert!(!settings.history.keep);
        assert_eq!(settings.history.keep_days, 30);
        assert_eq!(settings.history.paused_until, None);
        let paused = parse(r#"{ "history": { "paused_until": 1766003600 } }"#);
        assert_eq!(paused.history.paused_until, Some(1_766_003_600));
    }

    #[test]
    fn the_end_waits_for_a_change_that_is_not_saved() {
        let unsaved = Unsaved::new();
        assert!(!finish(Duration::from_millis(20)));
        let saves = thread::spawn(move || {
            thread::sleep(Duration::from_millis(50));
            drop(unsaved);
        });
        assert!(finish(Duration::from_secs(10)));
        saves.join().unwrap();
    }

    #[test]
    fn a_speed_that_is_not_known_loses_only_itself() {
        let speed = |text: &str| parse(text).window.speed();
        assert_eq!(speed("{}"), Speed::Normal);
        for (known, name) in SPEEDS {
            assert_eq!(
                speed(&format!(r#"{{ "window": {{ "speed": "{name}" }} }}"#)),
                known
            );
        }
        let text = r#"{ "window": { "speed": { "ms": 100 }, "theme": 1 },
            "history": { "keep_days": 7 } }"#;
        let mut settings = parse(text);
        assert_eq!(settings.window.speed(), Speed::Normal);
        assert_eq!(settings.history.keep_days, 7);
        let saved = serde_json::to_value(&settings).unwrap();
        assert_eq!(saved["window"]["speed"]["ms"], 100);

        settings.window.set_speed(Speed::Low);
        // A window that stands still goes on when it opens again.
        settings.window.set_speed(Speed::Paused);
        let saved = serde_json::to_value(&settings).unwrap();
        assert_eq!(saved["window"]["speed"], "low");
        assert_eq!(saved["window"]["theme"], 1);
        let none = serde_json::to_value(Settings::default()).unwrap();
        assert!(none["window"].get("speed").is_none());
    }

    #[test]
    fn who_was_not_asked_about_the_tray_has_no_answer_in_the_file() {
        assert_eq!(Settings::default().tray.stay, None);
        let none = serde_json::to_value(Settings::default()).unwrap();
        assert!(none["tray"].get("stay").is_none());
        let mut settings = parse(r#"{ "tray": { "stay": true, "flag": 1 } }"#);
        assert_eq!(settings.tray.stay, Some(true));
        settings.tray.stay = Some(false);
        let saved = serde_json::to_value(&settings).unwrap();
        assert_eq!(saved["tray"]["stay"], false);
        assert_eq!(saved["tray"]["flag"], 1);
    }

    #[test]
    fn the_widget_keeps_its_place_on_every_screen() {
        let mut widget = Widget::default();
        assert_eq!((widget.size(), widget.screen()), (None, None));
        assert_eq!(widget.place("one"), Place::default());
        let none = serde_json::to_value(&widget).unwrap();
        assert_eq!(
            none,
            serde_json::json!({}),
            "nothing is written without one"
        );

        widget.set_size(Some(WidgetSize::Medium));
        let left = Place {
            at_right: false,
            at_bottom: true,
            x: 13.333_333,
            y: 0.,
        };
        widget.set_place(r"\\.\DISPLAY1", left);
        widget.set_place(r"\\.\DISPLAY2", Place::default());
        let text = serde_json::to_string(&widget).unwrap();
        let read: Widget = serde_json::from_str(&text).unwrap();
        assert_eq!(read.size(), Some(WidgetSize::Medium));
        assert_eq!(read.screen(), Some(r"\\.\DISPLAY2"));
        assert_eq!(read.place(r"\\.\DISPLAY1"), left);
        widget.set_size(None);
        assert_eq!(widget.size(), None);
        assert_eq!(widget.place(r"\\.\DISPLAY1"), left, "for the next time");
    }

    #[test]
    fn a_widget_that_cannot_be_read_loses_only_itself() {
        for widget in [
            r#"{ "size": "huge", "screen": 5, "places": 5 }"#,
            r#"{ "size": 5, "places": { "one": 5 } }"#,
            r#"{ "places": { "one": { "corner": "middle", "x": 1, "y": 1 } } }"#,
            r#"{ "places": { "one": { "corner": "top-left", "x": -1, "y": 1 } } }"#,
            r#"{ "places": { "one": { "corner": "top-left", "x": 1 } } }"#,
        ] {
            let text = format!(r#"{{ "widget": {widget}, "history": {{ "keep_days": 7 }} }}"#);
            let mut settings = parse(&text);
            assert_eq!(settings.history.keep_days, 7, "{widget}");
            assert_eq!(settings.widget.size(), None, "{widget}");
            assert_eq!(settings.widget.place("one"), Place::default(), "{widget}");
            settings.widget.set_place("one", Place::default());
            assert_eq!(settings.widget.screen(), Some("one"));
        }
    }

    #[test]
    fn a_file_of_a_version_before_says_that_nobody_was_told_of_the_history() {
        let mut settings = parse(r#"{ "history": { "keep": true, "keep_days": 7 } }"#);
        assert!(!settings.history.told);
        let saved = serde_json::to_value(&settings).unwrap();
        assert!(saved["history"].get("told").is_none());
        settings.history.told = true;
        let saved = serde_json::to_string(&settings).unwrap();
        assert!(parse(&saved).history.told);
    }

    #[test]
    fn a_history_that_waits_is_news_also_if_the_file_says_told() {
        let is_news = |text: &str| parse(text).history.is_news();
        assert!(is_news("{}"));
        assert!(!is_news(r#"{ "history": { "told": true } }"#));
        assert!(is_news(r#"{ "history": { "told": true, "waits": true } }"#));
        assert!(after_damage().history.is_news());
    }

    #[test]
    fn a_key_that_cannot_be_read_loses_only_itself() {
        let text = r#"{ "history": { "keep_days": 7, "not_recorded": [
            { "key": "exe:harbor labs/harborsync.exe", "name": "Harbor Sync" },
            { "key": "C:\\Users\\x\\a.exe", "name": "A" } ] } }"#;
        let settings = parse(text);
        assert_eq!(settings.history.keep_days, 7);
        let apps = settings.history.not_recorded();
        assert_eq!(apps.len(), 1);
        assert_eq!(apps[0].key.as_str(), "exe:harbor labs/harborsync.exe");
        assert_eq!(apps[0].name, "Harbor Sync");

        let mut history = History::default();
        history.set_not_recorded(&apps);
        let saved = serde_json::to_value(&history).unwrap();
        assert_eq!(saved["not_recorded"][0]["name"], "Harbor Sync");
        let none = serde_json::to_value(History::default()).unwrap();
        assert!(
            none.get("not_recorded").is_none(),
            "an empty list is not written"
        );
    }

    #[test]
    fn the_answer_about_updates_loses_only_itself() {
        let none = serde_json::to_value(Settings::default()).unwrap();
        assert_eq!(none["updates"], serde_json::json!({}));
        let settings = parse(r#"{ "updates": { "check": "often", "checked": 1797800000 } }"#);
        assert_eq!(settings.updates.check(), None);
        assert_eq!(settings.updates.checked(), Some(1_797_800_000));
        let mut updates = Updates::default();
        updates.set_check(false);
        updates.set_checked(5);
        let saved = serde_json::to_value(&updates).unwrap();
        assert_eq!(saved, serde_json::json!({ "check": false, "checked": 5 }));
    }

    #[test]
    fn a_crash_is_reported_only_if_the_file_says_so_in_a_known_word() {
        let none = serde_json::to_value(Settings::default()).unwrap();
        assert_eq!(none["crash_reports"], serde_json::json!({}));
        for unknown in [
            "{}",
            r#"{ "crash_reports": {} }"#,
            r#"{ "crash_reports": { "send": "Always" } }"#,
            r#"{ "crash_reports": { "send": true } }"#,
            r#"{ "crash_reports": { "send": "with everything" }, "history": { "keep_days": 7 } }"#,
        ] {
            let settings = parse(unknown);
            assert_eq!(settings.crash_reports.choice(), CrashChoice::Never);
        }
        for (choice, name) in CRASH_CHOICES {
            let mut settings = parse(r#"{ "crash_reports": { "later": 1 } }"#);
            settings.crash_reports.choose(choice);
            let saved = serde_json::to_value(&settings).unwrap();
            let expected = serde_json::json!({ "send": name, "later": 1 });
            assert_eq!(saved["crash_reports"], expected);
            assert_eq!(parse(&saved.to_string()).crash_reports.choice(), choice);
        }
    }

    #[test]
    fn what_assistants_may_read_is_written_as_the_command_reads_it() {
        let none = serde_json::to_value(Settings::default()).unwrap();
        assert_eq!(none["assistants"], serde_json::json!({}));
        let mut settings = parse(r#"{ "assistants": { "mail": true } }"#);
        assert!(!settings.assistants.now && !settings.assistants.history);
        settings.assistants.now = true;
        let saved = serde_json::to_value(&settings).unwrap();
        assert_eq!(
            saved["assistants"],
            serde_json::json!({ "now": true, "mail": true })
        );
        settings.assistants.history = true;
        let saved = serde_json::to_string(&settings).unwrap();
        assert_eq!(parse(&saved), settings);
    }

    #[test]
    fn what_a_newer_version_wrote_stays_in_the_file() {
        let folder = tempfile::tempdir().unwrap();
        let text = r#"{ "theme": "dusk", "history": { "keep_days": 7, "pause": 5 } }"#;
        let mut settings = parse(text);
        assert_eq!(settings.history.keep_days, 7);
        settings.history.keep = false;
        write(folder.path(), &settings).unwrap();
        let saved: Value =
            serde_json::from_str(&fs::read_to_string(folder.path().join(FILE)).unwrap()).unwrap();
        assert_eq!(saved["theme"], "dusk");
        assert_eq!(saved["history"]["pause"], 5);
        assert_eq!(saved["history"]["keep"], false);
        assert_eq!(read(folder.path()).unwrap(), settings);
        // The new file took the place of the old one.
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
    }
}

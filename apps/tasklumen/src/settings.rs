//! The settings of the user, in `settings.json` beside the history (`contracts.md` 10).
//!
//! The file is read once the start is settled, and written by a thread of its own after each
//! change: first a new file, then it takes the place of the old one, so that a crash never leaves
//! half a file. A file that cannot be read means the defaults; the next change writes a good one.
//! Whatever a newer version wrote and this one does not know stays in the file.

use crate::{files, tray::Place};
use parking_lot::{Condvar, Mutex};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::{
    fs,
    io::{self, Read as _},
    path::Path,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};
use tasklumen_core::{
    history::{KEEP_DAYS, NotRecorded},
    model::{AppKey, Speed},
};
use tasklumen_ipc::names::file;
use tasklumen_ui::{
    Assistants as Allowed, AssistantsControl, CrashChoice, SpeedControl, WidgetSize,
    theme::ThemeChoice,
};

/// In the folder of the files of the user.
const FILE: &str = file::SETTINGS;
/// A larger file is not read (`contracts.md` 5.2).
const MOST: u64 = 64 * 1024;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Settings {
    pub(crate) window: Window,
    pub(crate) look: Look,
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

/// How the windows look.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Look {
    /// The name of one of our themes, or all of a theme from a file. Without it the windows are light
    /// or dark, as Windows is set. Like the speed, a value that cannot be read loses only itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    theme: Option<Value>,
    #[serde(flatten)]
    others: Map<String, Value>,
}

impl Look {
    pub(crate) fn theme(&self) -> ThemeChoice {
        let read = self.theme.as_ref().and_then(ThemeChoice::read);
        read.unwrap_or_default()
    }

    pub(crate) fn set_theme(&mut self, choice: &ThemeChoice) {
        self.theme = choice.write();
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
            others: Map::new(),
        }
    }
}

/// `None` until the start is settled: until then the defaults count, and nothing is written.
static CURRENT: Mutex<Option<Settings>> = Mutex::new(None);
/// One write at a time. Each one writes the newest settings.
static WRITING: Mutex<()> = Mutex::new(());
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
pub(crate) fn finish(at_most: Duration) -> bool {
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
/// the thread of the window.
pub(crate) fn load() -> Settings {
    static READING: Mutex<()> = Mutex::new(());
    let _one = READING.lock();
    if let Some(settings) = CURRENT.lock().clone() {
        return settings;
    }
    let settings = files::folder()
        .map(|folder| read(&folder.join(FILE)))
        .unwrap_or_default();
    *CURRENT.lock() = Some(settings.clone());
    settings
}

/// The theme in the file of this folder, for a window that opens before [`load`]. Everything else
/// waits for that.
pub(crate) fn theme_in(folder: &Path) -> ThemeChoice {
    read(&folder.join(FILE)).look.theme()
}

/// Whether the file was read, or is not there.
pub(crate) fn are_read() -> bool {
    CURRENT.lock().is_some()
}

/// The settings as they are now.
pub(crate) fn current() -> Settings {
    CURRENT.lock().clone().unwrap_or_default()
}

/// Changes the settings, and writes them on a thread of its own. Before [`load`] it changes
/// nothing and says `false`, so that the defaults never overwrite a file that was not read.
pub(crate) fn change(how: impl FnOnce(&mut Settings)) -> bool {
    {
        let mut current = CURRENT.lock();
        let Some(settings) = current.as_mut() else {
            return false;
        };
        how(settings);
    }
    let unsaved = Unsaved::new();
    let write = move || {
        let _unsaved = unsaved;
        let _one = WRITING.lock();
        let (Some(folder), Some(settings)) = (files::folder(), CURRENT.lock().clone()) else {
            return;
        };
        if let Err(error) = write(&folder, &settings) {
            eprintln!("The settings were not saved: {error}");
        }
    };
    if let Err(error) = thread::Builder::new().name("settings".into()).spawn(write) {
        eprintln!("The settings were not saved: {error}");
    }
    true
}

fn read(file: &Path) -> Settings {
    let mut text = String::new();
    let read = fs::File::open(file).and_then(|file| file.take(MOST + 1).read_to_string(&mut text));
    match read {
        Ok(size) if size as u64 <= MOST => parse(&text),
        Ok(_) => {
            eprintln!("The settings file is too large; the defaults count.");
            Settings::default()
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Settings::default(),
        Err(error) => {
            eprintln!("The settings file cannot be read; the defaults count: {error}");
            Settings::default()
        }
    }
}

fn parse(text: &str) -> Settings {
    let mut settings: Settings = serde_json::from_str(text).unwrap_or_else(|error| {
        eprintln!("The settings file is damaged; the defaults count: {error}");
        Settings::default()
    });
    if !KEEP_DAYS.contains(&settings.history.keep_days) {
        settings.history.keep_days = History::default().keep_days;
    }
    settings
}

fn write(folder: &Path, settings: &Settings) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    let text = serde_json::to_string_pretty(settings).map_err(io::Error::other)?;
    let new = folder.join(format!("{FILE}.new"));
    fs::write(&new, text)?;
    // Replaces the old file in one step.
    fs::rename(&new, folder.join(FILE))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_damaged_or_large_file_means_the_defaults() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join(FILE);
        assert_eq!(read(&file), Settings::default());
        fs::write(&file, "{ \"history\": ").unwrap();
        assert_eq!(read(&file), Settings::default());
        let large = format!("{{ \"x\": \"{}\" }}", "a".repeat(MOST as usize));
        fs::write(&file, large).unwrap();
        assert_eq!(read(&file), Settings::default());
        assert!(History::default().keep);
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
    fn a_theme_that_is_not_known_loses_only_itself() {
        let none = serde_json::to_value(Settings::default()).unwrap();
        assert_eq!(none["look"], serde_json::json!({}));
        let text = r#"{ "look": { "theme": "sunset", "size": 2 }, "history": { "keep_days": 7 } }"#;
        let mut settings = parse(text);
        assert_eq!(settings.look.theme(), ThemeChoice::Windows);
        assert_eq!(settings.history.keep_days, 7);
        let saved = serde_json::to_value(&settings).unwrap();
        assert_eq!(saved["look"]["theme"], "sunset", "for a newer version");

        settings.look.set_theme(&ThemeChoice::Own("heather"));
        let folder = tempfile::tempdir().unwrap();
        write(folder.path(), &settings).unwrap();
        assert_eq!(theme_in(folder.path()), ThemeChoice::Own("heather"));
        settings.look.set_theme(&ThemeChoice::Windows);
        let saved = serde_json::to_value(&settings).unwrap();
        assert_eq!(saved["look"], serde_json::json!({ "size": 2 }));
    }

    /// With all its colours, so that the next start needs only this file.
    #[test]
    fn a_theme_from_a_file_is_in_the_settings_as_a_whole() {
        let text = r##"{ "look": { "theme": { "file": "dusk.json", "name": "Dusk", "mode": "dark",
            "accent": "#CDB7F5" } } }"##;
        let mut settings = parse(text);
        let dusk = settings.look.theme();
        assert!(matches!(dusk, ThemeChoice::Shared(_)));
        settings.look.set_theme(&dusk);
        let saved = serde_json::to_value(&settings).unwrap();
        let saved = &saved["look"]["theme"];
        assert_eq!(saved["file"], "dusk.json");
        assert_eq!(saved["accent"], "#CDB7F5");
        // The accent and the 24 roles, its file, name, mode and the line about it.
        assert_eq!(saved.as_object().unwrap().len(), 29);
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
        assert_eq!(read(&folder.path().join(FILE)), settings);
        // The new file took the place of the old one.
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
    }
}

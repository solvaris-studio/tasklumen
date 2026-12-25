//! The colours, type and sizes of `tokens.json`, the only source of these values (`system.md` 3).

use gpui_kit::{FontWeight, Hsla, Pixels, Rgba, px};
use serde::Deserialize;
use std::{
    borrow::Cow,
    cell::{Cell, RefCell},
    collections::BTreeMap,
    sync::OnceLock,
};

mod choice;
mod derive;
mod library;
mod roles;
mod rules;
mod shared;

pub(crate) use choice::plain_name;
pub use choice::{FileTheme, ThemeChoice};
pub(crate) use library::{dress, follow};
pub(crate) use roles::Roles;
use roles::{ROLES, Rgb};
pub use shared::{MOST_BYTES, Refused, SharedTheme};

const TOKENS: &str = include_str!("../tokens.json");

/// The colours of one theme, by their role.
#[derive(Clone, Debug, PartialEq)]
pub struct Palette {
    pub id: &'static str,
    pub dark: bool,
    pub accent: Hsla,
    /// What is filled with the accent colour, such as the main button, under the pointer and
    /// pressed too, with its edge and the words on it.
    pub accent_face: Hsla,
    pub accent_face_hover: Hsla,
    pub accent_face_press: Hsla,
    pub accent_border: Hsla,
    pub on_accent: Hsla,
    pub mica_flat: Hsla,
    pub layer: Hsla,
    pub well: Hsla,
    pub raise: Hsla,
    pub ink: Hsla,
    pub ink_2: Hsla,
    pub ink_3: Hsla,
    pub ink_off: Hsla,
    pub rule: Hsla,
    pub rule_strong: Hsla,
    pub control_edge: Hsla,
    pub column: Hsla,
    pub column_2: Hsla,
    pub lit: Hsla,
    pub lit_edge: Hsla,
    pub slot: Hsla,
    pub slot_edge: Hsla,
    pub tile_1: Hsla,
    pub tile_2: Hsla,
    pub tile_3: Hsla,
    pub critical: Hsla,
    pub shadow: Hsla,
    /// Derived (`system.md` 3.2): under the pointer, and pressed, on `layer`.
    pub hover: Hsla,
    pub press: Hsla,
    /// The same in menus, on `raise`.
    pub hover_raise: Hsla,
    pub press_raise: Hsla,
    /// The chosen row, also under the pointer.
    pub select: Hsla,
    pub select_hover: Hsla,
    /// In the list of pages: under the pointer, and the open one.
    pub hover_mica: Hsla,
    pub select_mica: Hsla,
    /// The colours of Windows, in a contrast theme. Then a state is a shape instead of a shade.
    pub contrast: Option<SystemColors>,
}

/// The colours of a contrast theme of Windows (`system.md` 3.4). The app reads them; the views make
/// no calls to Windows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SystemColors {
    pub window: Hsla,
    pub window_text: Hsla,
    pub gray_text: Hsla,
    pub hot_light: Hsla,
    pub highlight: Hsla,
    pub highlight_text: Hsla,
    pub button_face: Hsla,
    pub button_text: Hsla,
}

impl Palette {
    /// The palette of a theme that names its colours, with the roles that are made from them.
    pub(crate) fn of(id: &'static str, roles: &Roles) -> Self {
        let made = derive::derive(roles);
        let role = |name: &str| Hsla::from(roles.get(name));
        Self {
            id,
            dark: roles.dark,
            accent: made.accent.into(),
            accent_face: made.accent_face.into(),
            accent_face_hover: made.accent_face_hover.into(),
            accent_face_press: made.accent_face_press.into(),
            accent_border: made.accent_border.into(),
            on_accent: made.on_accent.into(),
            mica_flat: role("mica-flat"),
            layer: role("layer"),
            well: role("well"),
            raise: role("raise"),
            ink: role("ink"),
            ink_2: role("ink-2"),
            ink_3: role("ink-3"),
            ink_off: role("ink-off"),
            rule: role("rule"),
            rule_strong: role("rule-strong"),
            control_edge: role("control-edge"),
            column: role("column"),
            column_2: role("column-2"),
            lit: role("lit"),
            lit_edge: role("lit-edge"),
            slot: role("slot"),
            slot_edge: role("slot-edge"),
            tile_1: role("tile-1"),
            tile_2: role("tile-2"),
            tile_3: role("tile-3"),
            critical: role("critical"),
            shadow: role("shadow"),
            hover: made.hover.into(),
            press: made.press.into(),
            hover_raise: made.hover_raise.into(),
            press_raise: made.press_raise.into(),
            select: made.select.into(),
            select_hover: made.select_hover.into(),
            hover_mica: made.hover_mica.into(),
            select_mica: made.select_mica.into(),
            contrast: None,
        }
    }

    /// Every role takes a colour of Windows: every ground the window, every ink, line and edge its
    /// text, disabled text gray, links hot-light. There are no tints, no shadows and no Mica. A quiet
    /// column has the colour of the window: it is an outline in the colour of `cap`.
    pub fn contrast(id: &'static str, colors: SystemColors) -> Self {
        let SystemColors {
            window,
            window_text: text,
            gray_text: gray,
            ..
        } = colors;
        Self {
            id,
            dark: luminance(window) < 0.5,
            accent: colors.hot_light,
            accent_face: colors.highlight,
            accent_face_hover: colors.highlight,
            accent_face_press: colors.highlight,
            accent_border: colors.highlight,
            on_accent: colors.highlight_text,
            mica_flat: window,
            layer: window,
            well: window,
            raise: window,
            ink: text,
            ink_2: text,
            ink_3: text,
            ink_off: gray,
            rule: text,
            rule_strong: text,
            control_edge: text,
            column: window,
            column_2: text,
            lit: text,
            lit_edge: text,
            slot: window,
            slot_edge: text,
            tile_1: window,
            tile_2: window,
            tile_3: window,
            critical: text,
            shadow: text,
            hover: window,
            press: window,
            hover_raise: colors.highlight,
            press_raise: colors.highlight,
            select: colors.highlight,
            select_hover: colors.highlight,
            hover_mica: window,
            select_mica: window,
            contrast: Some(colors),
        }
    }

    /// The colours on a row or an entry, chosen or not. A contrast theme fills what is chosen with
    /// highlight, and everything on it takes the text of highlight (`system.md` 3.4). In ours the
    /// quietest words are a little stronger there, and the ground under the pointer is another one.
    pub fn chosen(&self, is_chosen: bool) -> Cow<'_, Self> {
        if !is_chosen {
            return Cow::Borrowed(self);
        }
        Cow::Owned(match self.contrast {
            Some(colors) => Self::contrast(self.id, colors.on_highlight()),
            None => Self {
                ink_3: self.ink_2,
                hover: self.select_hover,
                ..self.clone()
            },
        })
    }

    /// The top of a column over time, and in a contrast theme the outline of a quiet one.
    pub fn cap(&self) -> Hsla {
        match self.contrast {
            Some(colors) => colors.window_text,
            None => self.column,
        }
    }

    /// Words that lead somewhere and are not blue, under the pointer.
    pub fn pointed_ink(&self) -> Hsla {
        match self.contrast {
            Some(colors) => colors.hot_light,
            None => self.ink,
        }
    }
}

impl SystemColors {
    /// The same roles on a ground of highlight.
    fn on_highlight(self) -> Self {
        let (ground, ink) = (self.highlight, self.highlight_text);
        Self {
            window: ground,
            window_text: ink,
            gray_text: ink,
            hot_light: ink,
            highlight: ink,
            highlight_text: ground,
            button_face: ground,
            button_text: ink,
        }
    }
}

/// The relative luminance of WCAG 2.
pub(crate) fn luminance(colour: Hsla) -> f32 {
    let rgb = Rgba::from(colour);
    let channel = |value: f32| {
        if value <= 0.040_45 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(rgb.r) + 0.7152 * channel(rgb.g) + 0.0722 * channel(rgb.b)
}

/// The contrast of WCAG 2 between two opaque colours.
pub(crate) fn ratio(a: Hsla, b: Hsla) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// How the app reads the colours of a contrast theme, if one is on.
static CONTRAST: OnceLock<fn() -> Option<SystemColors>> = OnceLock::new();

/// The app tells once, before its first window, how to read the colours of a contrast theme of
/// Windows. Each window reads them when it draws, so a change shows with its next frame.
pub fn read_contrast_with(read: fn() -> Option<SystemColors>) {
    let _ = CONTRAST.set(read);
}

#[cfg(test)]
thread_local! {
    /// The contrast theme that a test shows. Each test has a thread of its own.
    pub(crate) static SHOWN: Cell<Option<SystemColors>> = const { Cell::new(None) };
}

/// The colours of the contrast theme that is on now.
fn contrast_now() -> Option<SystemColors> {
    #[cfg(test)]
    if let Some(shown) = SHOWN.get() {
        return Some(shown);
    }
    CONTRAST.get().and_then(|read| read())
}

thread_local! {
    /// The theme that the user chose, or `None` for light or dark as Windows is set. Like the voice,
    /// it lives on the thread of the windows.
    static CHOSEN: RefCell<Option<Palette>> = const { RefCell::new(None) };
}

/// Shows this theme from the next frame on, in every window. Before the first window it only takes
/// note of it.
pub fn choose(choice: &ThemeChoice) {
    CHOSEN.set(choice.palette());
}

/// `b` with opacity `t` over `a`, in sRGB.
pub(crate) fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let (a, b) = (Rgba::from(a), Rgba::from(b));
    let over = |a: f32, b: f32| a + (b - a) * t;
    Rgba {
        r: over(a.r, b.r),
        g: over(a.g, b.g),
        b: over(a.b, b.b),
        a: 1.,
    }
    .into()
}

/// How a kind of text looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeRole {
    pub family: &'static str,
    pub size: Pixels,
    pub line: Pixels,
    pub weight: FontWeight,
    /// For names, resources and values that stand out.
    pub strong: FontWeight,
}

/// The face of the words, chosen once by the language of the texts (`system.md` 4.1). Segoe UI
/// Variable has no Hebrew, Chinese or Japanese letters, so these languages speak in a voice of their
/// own; numbers keep their face in every language.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Voice {
    #[default]
    Latin,
    Hebrew,
    Japanese,
    Chinese,
}

thread_local! {
    static VOICE: Cell<Voice> = const { Cell::new(Voice::Latin) };
}

impl Voice {
    /// The voice of a language such as "zh-CN".
    pub(crate) fn of(language: &str) -> Self {
        match language.split(['-', '_']).next() {
            Some("he") => Self::Hebrew,
            Some("ja") => Self::Japanese,
            Some("zh") => Self::Chinese,
            _ => Self::Latin,
        }
    }

    /// Every window sets it together with the direction, before it draws. Like the direction, it
    /// lives on the thread of the windows.
    pub(crate) fn set(self) {
        VOICE.set(self);
    }

    fn now() -> Self {
        VOICE.get()
    }

    /// Its family in `tokens.json`, and whether that face has the weight 350. Microsoft YaHei UI
    /// has not: the sentence takes 300 in its place.
    fn family(self) -> Option<(&'static str, bool)> {
        match self {
            Self::Latin => None,
            Self::Hebrew => Some(("voice-hebrew", true)),
            Self::Japanese => Some(("voice-japanese", true)),
            Self::Chinese => Some(("voice-chinese", false)),
        }
    }
}

/// One of our own themes.
pub(crate) struct OwnTheme {
    pub(crate) id: &'static str,
    pub(crate) name: &'static str,
    /// A line about it. The window says it in its language.
    #[cfg(test)]
    pub(crate) character: &'static str,
    pub(crate) roles: Roles,
    made: OnceLock<Palette>,
}

impl OwnTheme {
    /// Made when it is first used, so that the first frame waits for no theme but its own.
    pub(crate) fn palette(&self) -> &Palette {
        self.made.get_or_init(|| Palette::of(self.id, &self.roles))
    }
}

/// Everything of `tokens.json` that the views use so far.
pub struct Tokens {
    /// The themes with their own colours, in the order of the settings.
    pub(crate) themes: Vec<OwnTheme>,
    /// The two contrast themes with the colours of Windows that the design shows, for the tests.
    pub contrasts: Vec<Palette>,
    roles: BTreeMap<String, TypeRole>,
    /// The same roles in the voices of Hebrew, Japanese and Chinese, at the same sizes.
    voices: BTreeMap<Voice, BTreeMap<String, TypeRole>>,
    pub space: Vec<f32>,
}

impl Tokens {
    pub fn get() -> &'static Self {
        static TOKENS_ONCE: OnceLock<Tokens> = OnceLock::new();
        TOKENS_ONCE.get_or_init(|| {
            // A test makes sure that the file in the program can be read.
            serde_json::from_str::<File>(TOKENS)
                .map(Self::from)
                .unwrap_or_else(|error| panic!("tokens.json: {error}"))
        })
    }

    pub(crate) fn theme(&self, id: &str) -> Option<&OwnTheme> {
        self.themes.iter().find(|theme| theme.id == id)
    }

    /// The palette of a window now: that of a contrast theme of Windows if one is on, else that of
    /// the theme that the user chose, else the light or the dark one.
    pub fn now(&self, dark: bool) -> Palette {
        if let Some(colors) = contrast_now() {
            return Palette::contrast("contrast", colors);
        }
        let chosen = CHOSEN.with_borrow(Clone::clone);
        chosen.unwrap_or_else(|| self.system(dark).clone())
    }

    /// The light or the dark theme, as chosen in Windows.
    pub fn system(&self, dark: bool) -> &Palette {
        self.light_or_dark(dark).palette()
    }

    /// The colours that take the place of those that cannot be read in a theme from a file.
    pub(crate) fn sound(&self, dark: bool) -> &Roles {
        &self.light_or_dark(dark).roles
    }

    fn light_or_dark(&self, dark: bool) -> &OwnTheme {
        let id = if dark { "dark" } else { "light" };
        self.theme(id).unwrap_or(&self.themes[0])
    }

    /// A type role such as `sentence-40`, `body` or `value`.
    pub fn role(&self, name: &str) -> TypeRole {
        let roles = self.voices.get(&Voice::now()).unwrap_or(&self.roles);
        roles.get(name).copied().unwrap_or(TypeRole {
            family: "Segoe UI",
            size: px(14.),
            line: px(20.),
            weight: FontWeight::NORMAL,
            strong: FontWeight::SEMIBOLD,
        })
    }
}

#[derive(Deserialize)]
struct File {
    #[serde(rename = "themeOrder")]
    theme_order: Vec<String>,
    themes: BTreeMap<String, ThemeEntry>,
    #[serde(rename = "type")]
    kind: TypeFile,
    space: Vec<f32>,
}

#[derive(Deserialize)]
struct ThemeEntry {
    name: String,
    #[cfg(test)]
    character: String,
    mode: String,
    accent: String,
    #[serde(flatten)]
    roles: BTreeMap<String, serde_json::Value>,
}

#[derive(Deserialize)]
struct TypeFile {
    families: BTreeMap<String, Vec<String>>,
    roles: BTreeMap<String, RoleEntry>,
}

#[derive(Deserialize)]
struct RoleEntry {
    family: String,
    size: f32,
    line: f32,
    weight: f32,
    strong: f32,
}

impl From<File> for Tokens {
    fn from(file: File) -> Self {
        let themes = file
            .theme_order
            .iter()
            .filter_map(|id| own(leak(id), file.themes.get(id)?))
            .collect();
        let contrasts = file
            .theme_order
            .iter()
            .filter_map(|id| contrast(leak(id), file.themes.get(id)?))
            .collect();
        let roles = file
            .kind
            .roles
            .iter()
            .map(|(name, role)| {
                let family = file
                    .kind
                    .families
                    .get(&role.family)
                    .and_then(|names| names.first())
                    .map_or("Segoe UI", |name| leak(name));
                let role = TypeRole {
                    family,
                    size: px(role.size),
                    line: px(role.line),
                    weight: FontWeight(role.weight),
                    strong: FontWeight(role.strong),
                };
                (name.clone(), role)
            })
            .collect::<BTreeMap<_, _>>();
        let voices = [Voice::Hebrew, Voice::Japanese, Voice::Chinese]
            .into_iter()
            .filter_map(|voice| {
                let (family, has_350) = voice.family()?;
                let face = file
                    .kind
                    .families
                    .get(family)
                    .and_then(|names| names.first())
                    .map_or("Segoe UI", |name| leak(name));
                let roles = roles
                    .iter()
                    .map(|(name, role)| {
                        if !file.kind.roles[name].family.starts_with("voice-") {
                            return (name.clone(), *role);
                        }
                        let weight = if !has_350 && role.weight == FontWeight(350.) {
                            FontWeight::LIGHT
                        } else {
                            role.weight
                        };
                        let role = TypeRole {
                            family: face,
                            weight,
                            ..*role
                        };
                        (name.clone(), role)
                    })
                    .collect();
                Some((voice, roles))
            })
            .collect();
        Self {
            themes,
            contrasts,
            roles,
            voices,
            space: file.space,
        }
    }
}

/// The tokens live as long as the program; there are a few dozen short names.
fn leak(text: &str) -> &'static str {
    Box::leak(text.to_owned().into_boxed_str())
}

/// `None` for a theme that takes its colours from Windows.
fn own(id: &'static str, entry: &ThemeEntry) -> Option<OwnTheme> {
    let colour = |name: &str| Rgb::read(entry.roles.get(name)?.as_str()?);
    let accent = Rgb::read(&entry.accent)?;
    let dark = entry.mode == "dark";
    let roles = Roles::from_fn(dark, |name| {
        if ROLES.contains(&name) {
            colour(name)
        } else {
            Some(accent)
        }
    });
    Some(OwnTheme {
        id,
        name: leak(&entry.name),
        #[cfg(test)]
        character: leak(&entry.character),
        roles: roles.ok()?,
        made: OnceLock::new(),
    })
}

/// A contrast theme with the colours of Windows that the tokens show as an example.
fn contrast(id: &'static str, entry: &ThemeEntry) -> Option<Palette> {
    let system = entry.roles.get("system").filter(|_| entry.mode == "hc")?;
    let colour = |name: &str| Rgb::read(system.get(name)?.as_str()?).map(Hsla::from);
    let colors = SystemColors {
        window: colour("window")?,
        window_text: colour("window-text")?,
        gray_text: colour("gray-text")?,
        hot_light: colour("hot-light")?,
        highlight: colour("highlight")?,
        highlight_text: colour("highlight-text")?,
        button_face: colour("button-face")?,
        button_text: colour("button-text")?,
    };
    Some(Palette::contrast(id, colors))
}

#[cfg(test)]
mod tests;

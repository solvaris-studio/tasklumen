//! The colours, type and sizes of `tokens.json`, the only source of these values (`system.md` 3).

use gpui_kit::{FontWeight, Hsla, Pixels, Rgba, px};
use serde::Deserialize;
use std::{borrow::Cow, cell::Cell, collections::BTreeMap, sync::OnceLock};

mod library;
pub(crate) use library::{dress, follow};

const TOKENS: &str = include_str!("../tokens.json");

/// The colours of one theme, by their role.
#[derive(Clone, Debug, PartialEq)]
pub struct Palette {
    pub id: &'static str,
    pub dark: bool,
    pub accent: Hsla,
    /// What is filled with the accent colour, such as the main button, and the words on it.
    pub accent_face: Hsla,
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
            shadow: window,
            hover: window,
            press: window,
            hover_raise: window,
            press_raise: window,
            contrast: Some(colors),
        }
    }

    /// The colours on a row or an entry, chosen or not. A contrast theme fills what is chosen with
    /// highlight, and everything on it takes the text of highlight (`system.md` 3.4).
    pub fn chosen(&self, is_chosen: bool) -> Cow<'_, Self> {
        match self.contrast.filter(|_| is_chosen) {
            Some(colors) => Cow::Owned(Self::contrast(self.id, colors.on_highlight())),
            None => Cow::Borrowed(self),
        }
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

/// Black or white, whichever reads better on a face of this colour.
fn on(face: Hsla) -> Hsla {
    if face.l > 0.6 {
        gpui_kit::black()
    } else {
        gpui_kit::white()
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

/// The one face of a program that has no fonts of Windows.
static FACE: OnceLock<&'static str> = OnceLock::new();

/// For the demo in a browser, which may not bring the fonts of Windows: called once before the
/// first window, it draws every role in this face. Sizes and weights stay.
pub fn draw_with(family: &'static str) {
    let _ = FACE.set(family);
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

/// How much `ink` lies over the ground under the pointer and when pressed, light and dark
/// (`tokens.json`, `accentRule`).
pub(crate) const HOVER: (f32, f32) = (0.06, 0.08);
pub(crate) const PRESS: (f32, f32) = (0.1, 0.05);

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

/// Everything of `tokens.json` that the views use so far.
pub struct Tokens {
    /// The themes with their own colours, in the order of the settings. The two of high contrast take
    /// the colours of Windows and come with the accessibility work.
    pub palettes: Vec<Palette>,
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

    pub fn palette(&self, id: &str) -> Option<&Palette> {
        self.palettes.iter().find(|palette| palette.id == id)
    }

    /// The theme of a window now: that of a contrast theme of Windows if one is on, else the light
    /// or the dark one.
    pub fn now(&self, dark: bool) -> Palette {
        Self::chosen(self.system(dark), contrast_now())
    }

    fn chosen(system: &Palette, contrast: Option<SystemColors>) -> Palette {
        match contrast {
            Some(colors) => Palette::contrast("contrast", colors),
            None => system.clone(),
        }
    }

    /// The light or the dark theme, as chosen in Windows.
    pub fn system(&self, dark: bool) -> &Palette {
        let id = if dark { "dark" } else { "light" };
        self.palette(id).unwrap_or(&self.palettes[0])
    }

    /// A type role such as `sentence-40`, `body` or `value`.
    pub fn role(&self, name: &str) -> TypeRole {
        let roles = self.voices.get(&Voice::now()).unwrap_or(&self.roles);
        let mut role = roles.get(name).copied().unwrap_or(TypeRole {
            family: "Segoe UI",
            size: px(14.),
            line: px(20.),
            weight: FontWeight::NORMAL,
            strong: FontWeight::SEMIBOLD,
        });
        if let Some(family) = FACE.get() {
            role.family = family;
        }
        role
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
        let palettes = file
            .theme_order
            .iter()
            .filter_map(|id| palette(leak(id), file.themes.get(id)?))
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
            palettes,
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
fn palette(id: &'static str, entry: &ThemeEntry) -> Option<Palette> {
    let role = |name: &str| colour(entry.roles.get(name)?.as_str()?);
    let dark = entry.mode == "dark";
    let pick = |(light, dark_value): (f32, f32)| if dark { dark_value } else { light };
    let (ink, layer, raise) = (role("ink")?, role("layer")?, role("raise")?);
    let accent = colour(&entry.accent)?;
    Some(Palette {
        hover: mix(layer, ink, pick(HOVER)),
        press: mix(layer, ink, pick(PRESS)),
        hover_raise: mix(raise, ink, pick(HOVER)),
        press_raise: mix(raise, ink, pick(PRESS)),
        id,
        dark: entry.mode == "dark",
        accent,
        accent_face: accent,
        on_accent: on(accent),
        mica_flat: role("mica-flat")?,
        layer: role("layer")?,
        well: role("well")?,
        raise: role("raise")?,
        ink: role("ink")?,
        ink_2: role("ink-2")?,
        ink_3: role("ink-3")?,
        ink_off: role("ink-off")?,
        rule: role("rule")?,
        rule_strong: role("rule-strong")?,
        control_edge: role("control-edge")?,
        column: role("column")?,
        column_2: role("column-2")?,
        lit: role("lit")?,
        lit_edge: role("lit-edge")?,
        slot: role("slot")?,
        slot_edge: role("slot-edge")?,
        tile_1: role("tile-1")?,
        tile_2: role("tile-2")?,
        tile_3: role("tile-3")?,
        critical: role("critical")?,
        shadow: role("shadow")?,
        contrast: None,
    })
}

/// A contrast theme with the colours of Windows that the tokens show as an example.
fn contrast(id: &'static str, entry: &ThemeEntry) -> Option<Palette> {
    let system = entry.roles.get("system").filter(|_| entry.mode == "hc")?;
    let colour = |name: &str| colour(system.get(name)?.as_str()?);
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

/// `#RRGGBB`.
fn colour(hex: &str) -> Option<Hsla> {
    let digits = hex.strip_prefix('#').filter(|digits| digits.len() == 6)?;
    let value = u32::from_str_radix(digits, 16).ok()?;
    Some(gpui_kit::rgb(value).into())
}

#[cfg(test)]
mod tests;

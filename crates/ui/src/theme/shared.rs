//! A theme that people share (`system.md` 2): one JSON file with its name, a line about its character,
//! whether it is light or dark, its accent colour and the 24 roles. Nothing else in the file is read,
//! and a colour that is missing or hard to read is replaced (`docs/THEMES.md`).

use super::{
    Tokens,
    roles::{Rgb, Roles},
    rules::mend,
};
use serde_json::{Map, Value};

/// A larger file is no theme.
pub const MOST_BYTES: u64 = 64 * 1024;
/// How many letters of the name and of the line about it are kept.
const NAME: usize = 40;
const LINE: usize = 120;

/// The theme of a file, with colours that can be read.
#[derive(Clone, Debug, PartialEq)]
pub struct SharedTheme {
    pub(crate) name: String,
    pub(crate) character: String,
    pub(crate) roles: Roles,
    /// The names of the colours that are not in the file, or are no colours. Ours take their place.
    pub(crate) missing: Vec<&'static str>,
    /// Those that were hard to read. Here too.
    pub(crate) replaced: Vec<&'static str>,
}

/// Why a file is not a theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Over [`MOST_BYTES`].
    TooLarge,
    /// Windows did not let Tasklumen read it, or it is not text.
    Unreadable,
    /// Not a JSON object.
    NoObject,
    NoName,
    /// Neither "light" nor "dark".
    NoMode,
}

impl SharedTheme {
    /// The theme in the text of a file.
    pub fn read(text: &str) -> Result<Self, Refused> {
        // A text editor may have put a mark at its start.
        let text = text.trim_start_matches('\u{feff}');
        match serde_json::from_str(text) {
            Ok(Value::Object(file)) => Self::of(&file),
            _ => Err(Refused::NoObject),
        }
    }

    pub(crate) fn of(file: &Map<String, Value>) -> Result<Self, Refused> {
        let word = |name: &str, most| plain(file.get(name)?.as_str()?, most);
        let name = word("name", NAME).ok_or(Refused::NoName)?;
        let dark = match file.get("mode").and_then(Value::as_str) {
            Some("light") => false,
            Some("dark") => true,
            _ => return Err(Refused::NoMode),
        };
        let sound = Tokens::get().sound(dark);
        let mut roles = *sound;
        let mut missing = Vec::new();
        for (role, _) in sound.all() {
            match file.get(role).and_then(Value::as_str).and_then(Rgb::read) {
                Some(colour) => roles.set(role, colour),
                None => missing.push(role),
            }
        }
        Ok(Self {
            name,
            character: word("character", LINE).unwrap_or_default(),
            replaced: mend(&mut roles, sound),
            missing,
            roles,
        })
    }

    /// Whether both look the same. The settings keep only the colours that came out, and not which of
    /// them were replaced.
    pub(crate) fn looks_like(&self, other: &Self) -> bool {
        (&self.name, &self.character, self.roles) == (&other.name, &other.character, other.roles)
    }

    /// The same theme as a file has it, with the colours that replaced others.
    pub(crate) fn write(&self) -> Map<String, Value> {
        let mode = if self.roles.dark { "dark" } else { "light" };
        let words = [
            ("name", self.name.clone()),
            ("character", self.character.clone()),
            ("mode", mode.to_owned()),
        ];
        let colours = self
            .roles
            .all()
            .map(|(role, colour)| (role, colour.write()));
        let all = words.into_iter().chain(colours);
        all.map(|(name, value)| (name.to_owned(), Value::from(value)))
            .collect()
    }
}

/// Words of a stranger on one line: without marks that turn the direction of what follows, and not
/// longer than this. `None`: nothing is left.
pub(super) fn plain(words: &str, most: usize) -> Option<String> {
    let turns = |letter: char| {
        matches!(letter, '\u{200e}' | '\u{200f}' | '\u{061c}')
            || ('\u{202a}'..='\u{202e}').contains(&letter)
            || ('\u{2066}'..='\u{2069}').contains(&letter)
    };
    let kept = words
        .chars()
        .map(|letter| if letter.is_whitespace() { ' ' } else { letter })
        .filter(|letter| !letter.is_control() && !turns(*letter));
    let kept: String = kept.take(most).collect();
    let kept = kept.trim();
    (!kept.is_empty()).then(|| kept.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::rules::broken;

    /// The file of one of our own themes.
    fn file(id: &str) -> Map<String, Value> {
        let tokens = Tokens::get();
        let theme = tokens.themes.iter().find(|theme| theme.id == id).unwrap();
        let shared = SharedTheme {
            name: theme.name.into(),
            character: theme.character.into(),
            roles: theme.roles,
            missing: Vec::new(),
            replaced: Vec::new(),
        };
        shared.write()
    }

    fn read(file: &Map<String, Value>) -> Result<SharedTheme, Refused> {
        SharedTheme::read(&serde_json::to_string(file).unwrap())
    }

    #[test]
    fn a_theme_comes_back_from_its_file_as_it_was() {
        for theme in &Tokens::get().themes {
            let shared = read(&file(theme.id)).unwrap();
            assert_eq!(shared.name, theme.name);
            assert_eq!(shared.character, theme.character);
            assert_eq!(shared.roles, theme.roles);
            assert_eq!(shared.missing, [""; 0], "{}", theme.id);
            assert_eq!(shared.replaced, [""; 0], "{}", theme.id);
        }
    }

    #[test]
    fn colours_that_are_missing_or_hard_to_read_are_replaced_and_named() {
        let light = Tokens::get().sound(false);
        let mut file = file("overcast");
        // One is missing, one is no colour, and one cannot be read on its grounds.
        file.remove("lit");
        file.insert("rule".into(), Value::from("grey"));
        file.insert("ink-2".into(), Value::from("#B0B0B0"));
        let shared = read(&file).unwrap();
        assert_eq!(shared.missing, ["rule", "lit"]);
        assert_eq!(shared.replaced, ["ink-2"]);
        for role in shared.missing.iter().chain(&shared.replaced) {
            assert_eq!(shared.roles.get(role), light.get(role));
        }
        assert_eq!(shared.roles.get("ink").write(), file["ink"]);
        assert_eq!(broken(&shared.roles), []);
    }

    /// What people copy from the page about themes works as it stands.
    #[test]
    fn the_example_in_the_documents_is_a_whole_theme() {
        let page = include_str!("../../../../docs/THEMES.md");
        let example = page.split("```json").nth(1).unwrap();
        let theme = SharedTheme::read(example.split("```").next().unwrap()).unwrap();
        assert_eq!(theme.name, "My heather");
        assert_eq!(theme.missing, [""; 0]);
        assert_eq!(theme.replaced, [""; 0]);
        let heather = Tokens::get().theme("heather").unwrap();
        assert_eq!(theme.roles, heather.roles);
        for (role, _) in theme.roles.all() {
            assert!(page.matches(&format!("`{role}`")).count() > 0, "{role}");
        }
    }
    /// A bad ground goes, and what can be read on the new one stays.
    #[test]
    fn a_ground_on_which_nothing_can_be_read_does_not_take_the_other_colours_along() {
        let mut file = file("heather");
        file.insert("layer".into(), Value::from("#C0C0C0"));
        let shared = read(&file).unwrap();
        assert_eq!(shared.replaced, ["layer"]);
        assert_eq!(shared.roles.get("ink").write(), file["ink"]);
        assert_eq!(broken(&shared.roles), []);
    }

    /// Whatever a file says, what comes out can be read.
    #[test]
    fn every_file_becomes_a_theme_that_keeps_the_rules() {
        // A simple generator, always with the same numbers.
        let mut seed = 2_463_534_242_u32;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed
        };
        for round in 0..200 {
            let mode = if round % 2 == 0 { "light" } else { "dark" };
            let mut file = Map::new();
            file.insert("name".into(), Value::from("By chance"));
            file.insert("mode".into(), Value::from(mode));
            for (role, _) in Tokens::get().sound(false).all() {
                let colour = format!("#{:06x}", next() >> 8);
                file.insert(role.into(), Value::from(colour));
            }
            let shared = read(&file).unwrap();
            assert_eq!(broken(&shared.roles), [], "{file:?}");
        }
    }

    #[test]
    fn what_is_no_theme_is_refused() {
        for text in ["", "[]", "\"light\"", "{", "{} {}", "<svg/>"] {
            assert_eq!(SharedTheme::read(text), Err(Refused::NoObject), "{text}");
        }
        assert_eq!(SharedTheme::read("{}"), Err(Refused::NoName));
        let nameless = r#"{"name": " \u202e ", "mode": "light"}"#;
        assert_eq!(SharedTheme::read(nameless), Err(Refused::NoName));
        for mode in ["", r#", "mode": "hc""#, r#", "mode": 1"#] {
            let text = format!(r#"{{"name": "Dusk"{mode}}}"#);
            assert_eq!(SharedTheme::read(&text), Err(Refused::NoMode), "{text}");
        }
        // Only a name and a mode: every colour is that of our own theme.
        let bare = "\u{feff}{\"name\": \"Dusk\", \"mode\": \"dark\", \"run\": \"calc.exe\"}";
        let bare = SharedTheme::read(bare).unwrap();
        assert_eq!(bare.roles, *Tokens::get().sound(true));
        assert_eq!(bare.missing.len(), 25);
        assert_eq!(bare.replaced, [""; 0]);
        assert_eq!(bare.character, "");
    }

    #[test]
    fn the_words_of_a_stranger_stay_on_one_short_line() {
        assert_eq!(plain(" Dusk\nand\tdawn ", 40).unwrap(), "Dusk and dawn");
        assert_eq!(plain("\u{202e}Dusk\u{0}", 40).unwrap(), "Dusk");
        assert_eq!(plain(&"long ".repeat(40), 40).unwrap().len(), 39);
        assert_eq!(plain("\u{200f}\u{7}", 40), None);
    }
}

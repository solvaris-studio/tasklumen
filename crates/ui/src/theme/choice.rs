//! Which theme the user chose, and how the settings keep it.

use super::{Palette, SharedTheme, Tokens};
use serde_json::{Map, Value};
use std::sync::Arc;

/// The name of the file, beside what the file of a theme has itself.
const FILE: &str = "file";
/// How many letters of the name of a file are kept.
const FILE_NAME: usize = 260;

/// The name of a file as it can be shown.
pub(crate) fn plain_name(name: &str) -> Option<String> {
    super::shared::plain(name, FILE_NAME)
}

/// What is chosen in Settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum ThemeChoice {
    /// Light or dark, as Windows is set.
    #[default]
    Windows,
    /// One of ours, by its name in `tokens.json`.
    Own(&'static str),
    /// One that somebody shared.
    Shared(Arc<FileTheme>),
}

/// A theme and the file that it came from.
#[derive(Clone, Debug, PartialEq)]
pub struct FileTheme {
    /// Only its name, without a folder.
    pub(crate) file: String,
    pub(crate) theme: SharedTheme,
}

impl ThemeChoice {
    /// The choice in the settings: the name of one of our themes, or all of a theme from a file, so
    /// that the first frame waits for no other file than the settings. What this version does not
    /// know, or what is no theme, is `None`.
    pub fn read(value: &Value) -> Option<Self> {
        match value {
            Value::String(id) => Some(Self::Own(Tokens::get().theme(id)?.id)),
            Value::Object(kept) => {
                let file = plain_name(kept.get(FILE)?.as_str()?)?;
                let theme = SharedTheme::of(kept).ok()?;
                Some(Self::Shared(Arc::new(FileTheme { file, theme })))
            }
            _ => None,
        }
    }

    /// `None`: nothing needs to be kept.
    pub fn write(&self) -> Option<Value> {
        match self {
            Self::Windows => None,
            Self::Own(id) => Some(Value::from(*id)),
            Self::Shared(from) => {
                let mut kept = Map::new();
                kept.insert(FILE.to_owned(), Value::from(from.file.as_str()));
                kept.extend(from.theme.write());
                Some(Value::Object(kept))
            }
        }
    }

    /// Its colours. `None`: those of light or dark, as Windows is set.
    pub(super) fn palette(&self) -> Option<Palette> {
        match self {
            Self::Windows => None,
            Self::Own(id) => Some(Tokens::get().theme(id)?.palette().clone()),
            Self::Shared(from) => Some(Palette::of("shared", &from.theme.roles)),
        }
    }

    /// Whether both are the same entry in Settings. A file may have other colours than before.
    pub(crate) fn is_same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Shared(one), Self::Shared(other)) => one.file == other.file,
            _ => self == other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn dusk() -> ThemeChoice {
        let text =
            r##"{ "name": "Dusk", "mode": "dark", "accent": "#CDB7F5", "ink-2": "#202020" }"##;
        let theme = SharedTheme::read(text).unwrap();
        let file = "dusk.json".to_owned();
        ThemeChoice::Shared(Arc::new(FileTheme { file, theme }))
    }

    #[test]
    fn a_choice_comes_back_from_the_settings() {
        assert_eq!(ThemeChoice::default().write(), None);
        for theme in &Tokens::get().themes {
            let own = ThemeChoice::Own(theme.id);
            assert_eq!(own.write(), Some(json!(theme.id)));
            assert_eq!(ThemeChoice::read(&json!(theme.id)), Some(own));
        }
        let kept = dusk().write().unwrap();
        assert_eq!(kept["file"], "dusk.json");
        assert_eq!(kept["name"], "Dusk");
        let back = ThemeChoice::read(&kept).unwrap();
        assert!(back.is_same(&dusk()));
        assert_eq!(back.palette(), dusk().palette());
        assert_eq!(back.write().unwrap(), kept);
    }

    #[test]
    fn what_is_not_known_is_no_choice() {
        for value in [
            json!("sunset"),
            json!("hc-dark"),
            json!(5),
            json!(null),
            json!({}),
            json!({ "file": "dusk.json" }),
            json!({ "name": "Dusk", "mode": "dark" }),
        ] {
            assert_eq!(ThemeChoice::read(&value), None, "{value}");
        }
    }

    /// Somebody can write into the settings too, so the rules hold there as well.
    #[test]
    fn colours_in_the_settings_that_cannot_be_read_are_replaced() {
        let mut kept = dusk().write().unwrap();
        kept["ink"] = json!("#202020");
        let ThemeChoice::Shared(back) = ThemeChoice::read(&kept).unwrap() else {
            panic!("a theme from a file");
        };
        assert_eq!(back.theme.replaced, ["ink"]);
    }
}

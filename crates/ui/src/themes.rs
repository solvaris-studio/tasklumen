//! The choice of a theme in Settings (`system-surfaces.md` 2.3): ours, and those that lie as files in a
//! folder of the user.

use crate::{
    settings::Row,
    theme::{FileTheme, Refused, Roles, SharedTheme, ThemeChoice, Tokens, plain_name},
};
use std::sync::{Arc, Mutex, PoisonError};
use tasklumen_i18n::{Texts, Value};

/// A file in the folder for themes.
#[derive(Clone, Debug, PartialEq)]
pub struct ThemeFile {
    name: String,
    theme: Result<SharedTheme, Refused>,
}

impl ThemeFile {
    /// `None` for a name that cannot be shown as it is, such as one with marks that turn the direction
    /// of what follows.
    pub fn new(name: &str, theme: Result<SharedTheme, Refused>) -> Option<Self> {
        let shown = plain_name(name)?;
        (shown == name).then_some(Self { name: shown, theme })
    }

    /// The choice of this file, if it is a theme.
    fn choice(&self) -> Option<ThemeChoice> {
        let theme = self.theme.as_ref().ok()?.clone();
        let file = self.name.clone();
        Some(ThemeChoice::Shared(Arc::new(FileTheme { file, theme })))
    }
}

/// What to choose in place of this, because its file has other colours now. A file that is gone or is
/// no theme any more changes nothing: the settings keep the colours.
pub fn changed_file(choice: &ThemeChoice, files: &[ThemeFile]) -> Option<ThemeChoice> {
    let ThemeChoice::Shared(from) = choice else {
        return None;
    };
    let file = files.iter().find(|file| file.name == from.file)?;
    let is_new = !file.theme.as_ref().ok()?.looks_like(&from.theme);
    file.choice().filter(|_| is_new)
}

/// Where the app keeps the choice and the files.
pub trait ThemeControl: Send + Sync {
    fn choice(&self) -> ThemeChoice;

    fn choose(&self, choice: ThemeChoice);

    /// The files as they were read last. `None`: there is no folder for them.
    fn files(&self) -> Option<Arc<[ThemeFile]>>;

    /// Settings has opened: read the folder again. The windows draw again when it has changed.
    fn look(&self);

    /// Opens the folder, and makes it first if it is not there.
    fn open_folder(&self);
}

/// No file for it: in the demo, in a measurement and in tests. It only remembers the choice.
#[derive(Debug, Default)]
pub struct NoThemes(Mutex<ThemeChoice>);

impl NoThemes {
    pub fn with(choice: ThemeChoice) -> Self {
        Self(Mutex::new(choice))
    }
}

impl ThemeControl for NoThemes {
    fn choice(&self) -> ThemeChoice {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn choose(&self, choice: ThemeChoice) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = choice;
    }

    fn files(&self) -> Option<Arc<[ThemeFile]>> {
        None
    }

    fn look(&self) {}

    fn open_folder(&self) {}
}

/// What a tile shows of its theme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Picture {
    One(Roles),
    /// Light, and dark from the middle on.
    Both(Roles, Roles),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Tile {
    pub(crate) name: String,
    /// A line about it, under the tiles while it is chosen.
    pub(crate) line: String,
    pub(crate) picture: Picture,
    pub(crate) choice: ThemeChoice,
}

/// The row of the folder.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Folder {
    pub(crate) row: Row,
    pub(crate) open: String,
    /// The files that are no themes, and why.
    pub(crate) refused: Vec<Row>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Group {
    pub(crate) title: String,
    /// A contrast theme of Windows takes the place of the choice.
    pub(crate) contrast: Option<String>,
    pub(crate) tiles: Vec<Tile>,
    pub(crate) chosen: usize,
    /// Which colours of the chosen one were replaced.
    pub(crate) notes: Vec<String>,
    pub(crate) folder: Option<Folder>,
}

pub(crate) fn group(control: &dyn ThemeControl, in_contrast: bool, texts: &Texts) -> Group {
    let word = |id: &str| texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
    let choice = control.choice();
    let files = control.files();
    let tiles = tiles(&choice, files.as_deref().unwrap_or_default(), texts);
    let chosen = tiles.iter().position(|tile| tile.choice.is_same(&choice));
    let chosen = chosen.unwrap_or(0);
    let notes = match &tiles[chosen].choice {
        ThemeChoice::Shared(from) => notes(&from.theme, texts),
        _ => Vec::new(),
    };
    Group {
        title: word("theme-title"),
        contrast: in_contrast.then(|| word("theme-contrast")),
        tiles,
        chosen,
        notes,
        folder: files.map(|files| Folder {
            row: Row {
                name: word("theme-files"),
                text: word("theme-files-text"),
            },
            open: word("theme-files-open"),
            refused: files
                .iter()
                .filter_map(|file| {
                    Some(Row {
                        name: file.name.clone(),
                        text: word(refused(file.theme.as_ref().err().copied()?)),
                    })
                })
                .collect(),
        }),
    }
}

/// "Same as Windows", ours, and those of the files. The chosen one stays also when its file is gone.
pub(crate) fn tiles(choice: &ThemeChoice, files: &[ThemeFile], texts: &Texts) -> Vec<Tile> {
    let word = |id: &str| texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
    let tokens = Tokens::get();
    let mut tiles = vec![Tile {
        name: word("theme-windows"),
        line: word("theme-windows-line"),
        picture: Picture::Both(*tokens.sound(false), *tokens.sound(true)),
        choice: ThemeChoice::Windows,
    }];
    tiles.extend(tokens.themes.iter().map(|theme| Tile {
        // The names of the others are names.
        name: match theme.id {
            "light" | "dark" => word(&format!("theme-{}", theme.id)),
            _ => theme.name.to_owned(),
        },
        line: word(&format!("theme-line-{}", theme.id)),
        picture: Picture::One(theme.roles),
        choice: ThemeChoice::Own(theme.id),
    }));
    let mut shared: Vec<_> = files.iter().filter_map(ThemeFile::choice).collect();
    if !tiles.iter().any(|tile| tile.choice == *choice)
        && !shared.iter().any(|file| file.is_same(choice))
    {
        shared.push(choice.clone());
    }
    tiles.extend(shared.into_iter().filter_map(|choice| {
        let ThemeChoice::Shared(from) = &choice else {
            return None;
        };
        Some(Tile {
            name: from.theme.name.clone(),
            line: from.theme.character.clone(),
            picture: Picture::One(from.theme.roles),
            choice,
        })
    }));
    tiles
}

fn notes(theme: &SharedTheme, texts: &Texts) -> Vec<String> {
    [
        ("theme-missing", &theme.missing),
        ("theme-replaced", &theme.replaced),
    ]
    .into_iter()
    .filter(|(_, names)| !names.is_empty())
    .filter_map(|(id, names)| {
        let args = [
            ("count", Value::Number(names.len() as f64)),
            ("names", Value::Text(names.join(", "))),
        ];
        texts.text(id, &args)
    })
    .collect()
}

fn refused(why: Refused) -> &'static str {
    match why {
        Refused::TooLarge => "theme-refused-large",
        Refused::Unreadable => "theme-refused-read",
        Refused::NoObject => "theme-refused",
        Refused::NoName => "theme-refused-name",
        Refused::NoMode => "theme-refused-mode",
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A folder with these files.
    pub(crate) struct Files {
        choice: NoThemes,
        files: Arc<[ThemeFile]>,
    }

    impl Files {
        pub(crate) fn new(files: &[(&str, &str)]) -> Self {
            let files = files.iter().map(|(name, text)| {
                ThemeFile::new(name, SharedTheme::read(text)).expect("a name that can be shown")
            });
            Self {
                choice: NoThemes::default(),
                files: files.collect(),
            }
        }
    }

    impl ThemeControl for Files {
        fn choice(&self) -> ThemeChoice {
            self.choice.choice()
        }

        fn choose(&self, choice: ThemeChoice) {
            self.choice.choose(choice);
        }

        fn files(&self) -> Option<Arc<[ThemeFile]>> {
            Some(self.files.clone())
        }

        fn look(&self) {}

        fn open_folder(&self) {}
    }

    pub(crate) const DUSK: &str = r##"{ "name": "Dusk", "character": "The hour after sunset.",
        "mode": "dark", "accent": "#CDB7F5", "ink-2": "#202020" }"##;

    #[test]
    fn same_as_windows_comes_first_and_is_chosen_until_the_user_chooses() {
        let texts = Texts::english();
        let group = group(&NoThemes::default(), false, &texts);
        let names: Vec<_> = group.tiles.iter().map(|tile| tile.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Same as Windows",
                "Light",
                "Dark",
                "Blueprint",
                "Verdigris",
                "Heather",
                "Blackout",
                "Enamel",
                "Overcast"
            ]
        );
        assert_eq!(group.chosen, 0);
        assert_eq!(group.contrast, None);
        // Without a folder there is nothing to open.
        assert_eq!(group.folder, None);
        // Every line is that of the tokens, in the English of the window.
        for (tile, theme) in group.tiles[1..].iter().zip(&Tokens::get().themes) {
            assert_eq!(tile.line, theme.character.replace("grey", "gray"));
        }
    }

    #[test]
    fn a_file_has_a_tile_and_says_which_colours_were_replaced() {
        let texts = Texts::english();
        let control = Files::new(&[("dusk.json", DUSK), ("notes.json", "[]")]);
        let before = group(&control, true, &texts);
        assert_eq!(before.tiles.len(), 10);
        assert_eq!(before.tiles[9].name, "Dusk");
        assert_eq!(before.tiles[9].line, "The hour after sunset.");
        assert!(before.contrast.is_some());
        assert!(before.notes.is_empty());
        let refused = &before.folder.unwrap().refused;
        assert_eq!(refused.len(), 1);
        assert_eq!(refused[0].name, "notes.json");
        assert_eq!(refused[0].text, "This file is not a Tasklumen theme.");

        control.choose(before.tiles[9].choice.clone());
        let after = group(&control, false, &texts);
        assert_eq!((after.chosen, after.tiles.len()), (9, 10));
        assert_eq!(after.notes.len(), 2);
        assert!(after.notes[0].starts_with("23 colors are not in the file"));
        assert!(after.notes[1].ends_with(": ink-2"), "{}", after.notes[1]);
    }

    #[test]
    fn a_theme_whose_file_is_gone_stays_and_one_that_changed_is_taken_again() {
        let texts = Texts::english();
        let before = Files::new(&[("dusk.json", DUSK)]);
        let chosen = before.files[0].choice().unwrap();
        assert_eq!(changed_file(&chosen, &before.files), None);
        assert_eq!(changed_file(&chosen, &[]), None);
        assert_eq!(changed_file(&ThemeChoice::Windows, &before.files), None);
        let without = tiles(&chosen, &[], &texts);
        assert_eq!(without.last().unwrap().name, "Dusk");

        // As the settings give it back: the same colours, so nothing changes.
        let kept = ThemeChoice::read(&chosen.write().unwrap()).unwrap();
        assert_eq!(changed_file(&kept, &before.files), None);

        let after = Files::new(&[("dusk.json", &DUSK.replace("#CDB7F5", "#7FD6C4"))]);
        let new = changed_file(&chosen, &after.files).unwrap();
        assert!(new.is_same(&chosen));
        assert_ne!(new, chosen);
        // What is no theme any more takes nothing away.
        let broken = Files::new(&[("dusk.json", "{")]);
        assert_eq!(changed_file(&chosen, &broken.files), None);
    }

    #[test]
    fn a_name_that_would_be_shown_in_another_way_is_no_file() {
        let theme = || SharedTheme::read(DUSK);
        assert!(ThemeFile::new("dusk.json", theme()).is_some());
        assert!(ThemeFile::new("ערב.json", theme()).is_some());
        assert_eq!(ThemeFile::new("\u{202e}nosj.exe.json", theme()), None);
    }

    #[test]
    fn every_reason_has_its_words() {
        let texts = Texts::english();
        for why in [
            Refused::TooLarge,
            Refused::Unreadable,
            Refused::NoObject,
            Refused::NoName,
            Refused::NoMode,
        ] {
            assert!(texts.text(refused(why), &[]).is_some(), "{why:?}");
        }
    }
}

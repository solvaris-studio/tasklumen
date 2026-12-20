//! What the window knows of the icon in the tray: the question at the first close, and the group
//! Tray in Settings (`contracts.md` 12.6, `system-surfaces.md` 2.3).

use crate::settings::Row;
use std::sync::{Mutex, PoisonError};
use tasklumen_core::model::Snapshot;
use tasklumen_i18n::Texts;

/// Ctrl+Alt+Esc, which opens the window from everywhere.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shortcut {
    On,
    /// There is no icon in the tray, and so no shortcut.
    #[default]
    Off,
    /// Another program has it. Windows does not say which one.
    Taken,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TrayState {
    /// Whether Tasklumen stays in the tray when its window closes. `None`: the user was not asked
    /// yet.
    pub stay: Option<bool>,
    pub shortcut: Shortcut,
}

/// What the user chooses about the icon in the tray.
pub trait TrayControl: Send + Sync {
    fn state(&self) -> TrayState;

    fn set_stay(&self, stay: bool);
}

/// No icon: in the demo, in a measurement and in tests. It only remembers the choice.
#[derive(Debug, Default)]
pub struct NoTray(Mutex<TrayState>);

impl TrayControl for NoTray {
    fn state(&self) -> TrayState {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn set_stay(&self, stay: bool) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = TrayState {
            stay: Some(stay),
            shortcut: if stay { Shortcut::On } else { Shortcut::Off },
        };
    }
}

/// What the icon says when the pointer rests on it: the name, and the finding in a few words.
pub fn in_short(snapshot: Option<&Snapshot>, texts: &Texts) -> String {
    match crate::now::short(snapshot, texts).into_iter().next() {
        Some(words) => format!("Tasklumen\n{words}"),
        None => "Tasklumen".to_owned(),
    }
}

fn word(texts: &Texts, id: &str) -> String {
    texts.text(id, &[]).unwrap_or_else(|| id.to_owned())
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Group {
    pub(crate) title: String,
    pub(crate) stay: Row,
    pub(crate) on: bool,
}

pub(crate) fn group(state: TrayState, texts: &Texts) -> Group {
    let text = match (state.stay, state.shortcut) {
        (Some(true), Shortcut::Taken) => "settings-stay-taken",
        (Some(true), _) => "settings-stay-on",
        _ => "settings-stay-text",
    };
    Group {
        title: word(texts, "settings-tray"),
        stay: Row {
            name: word(texts, "settings-stay"),
            text: word(texts, text),
        },
        on: state.stay == Some(true),
    }
}

/// The question at the first close. Its main button keeps Tasklumen in the tray.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Question {
    pub(crate) title: String,
    pub(crate) text: String,
    pub(crate) stay: String,
    pub(crate) quit: String,
}

pub(crate) fn question(state: TrayState, texts: &Texts) -> Question {
    let text = match state.shortcut {
        Shortcut::Taken => "ask-stay-text-taken",
        Shortcut::On | Shortcut::Off => "ask-stay-text",
    };
    Question {
        title: word(texts, "ask-stay"),
        text: word(texts, text),
        stay: word(texts, "ask-stay-button"),
        quit: word(texts, "ask-stay-quit"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_texts_name_the_shortcut_only_if_it_works() {
        let texts = Texts::english();
        let state = |stay, shortcut| TrayState { stay, shortcut };
        let asked = question(state(None, Shortcut::On), &texts);
        assert_eq!(asked.title, "Keep Tasklumen in the tray?");
        assert!(asked.text.contains("Ctrl+Alt+Esc"), "{}", asked.text);
        let asked = question(state(None, Shortcut::Taken), &texts);
        assert!(!asked.text.contains("Ctrl+Alt+Esc"), "{}", asked.text);
        assert!(!group(state(None, Shortcut::On), &texts).on);
        let on = group(state(Some(true), Shortcut::On), &texts);
        assert!(on.on && on.stay.text.contains("Ctrl+Alt+Esc opens"));
        let taken = group(state(Some(true), Shortcut::Taken), &texts);
        assert!(taken.stay.text.contains("Another program"), "{taken:?}");
    }

    #[test]
    fn without_a_tray_the_choice_is_only_remembered() {
        let tray = NoTray::default();
        assert_eq!(tray.state(), TrayState::default());
        tray.set_stay(true);
        assert_eq!(tray.state().stay, Some(true));
        tray.set_stay(false);
        assert_eq!(tray.state().stay, Some(false));
        assert_eq!(tray.state().shortcut, Shortcut::Off);
    }
}

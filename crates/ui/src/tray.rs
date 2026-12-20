//! What the window knows of the icon in the tray: the question at the first close, and the group
//! Tray in Settings (`contracts.md` 12.6, `system-surfaces.md` 2.3).

use crate::{WidgetSize, settings::Row};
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

/// Whether Windows brings the icon when the user signs in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Start {
    On,
    #[default]
    Off,
    /// Windows did not allow the last change. Whether it is on.
    Refused(bool),
}

impl Start {
    fn is_on(self) -> bool {
        matches!(self, Self::On | Self::Refused(true))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TrayState {
    /// Whether Tasklumen stays in the tray when its window closes. `None`: the user was not asked
    /// yet.
    pub stay: Option<bool>,
    pub shortcut: Shortcut,
    pub start: Start,
    /// The floating widget. `None`: there is none.
    pub widget: Option<WidgetSize>,
}

/// What the user chooses about the icon in the tray.
pub trait TrayControl: Send + Sync {
    fn state(&self) -> TrayState;

    /// Without the icon, the start with Windows and the widget go too.
    fn set_stay(&self, stay: bool);

    /// The start with Windows brings only the icon, so turning it on keeps that too.
    fn set_start(&self, start: bool);

    /// The widget needs Tasklumen also when its window is closed, so turning it on keeps the icon.
    fn set_widget(&self, size: Option<WidgetSize>);
}

/// No icon: in the demo, in a measurement and in tests. It only remembers the choice.
#[derive(Debug, Default)]
pub struct NoTray(Mutex<TrayState>);

impl TrayControl for NoTray {
    fn state(&self) -> TrayState {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn set_stay(&self, stay: bool) {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        state.stay = Some(stay);
        state.shortcut = if stay { Shortcut::On } else { Shortcut::Off };
        if !stay {
            state.start = Start::Off;
            state.widget = None;
        }
    }

    fn set_start(&self, start: bool) {
        if start {
            self.set_stay(true);
        }
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        state.start = if start { Start::On } else { Start::Off };
    }

    fn set_widget(&self, size: Option<WidgetSize>) {
        if size.is_some() {
            self.set_stay(true);
        }
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        state.widget = size;
    }
}

/// The choices of the widget with the names of their texts, in the order of Settings and of its menu.
const WIDGETS: [(Option<WidgetSize>, &str); 4] = [
    (None, "widget-off"),
    (Some(WidgetSize::Small), "widget-small"),
    (Some(WidgetSize::Medium), "widget-medium"),
    (Some(WidgetSize::Large), "widget-large"),
];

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
    pub(crate) start: Row,
    pub(crate) starts: bool,
    pub(crate) stay: Row,
    pub(crate) stays: bool,
    pub(crate) widget: Row,
    /// Off and the three sizes, with their names, and which one is chosen.
    pub(crate) widgets: Vec<(Option<WidgetSize>, String, bool)>,
}

pub(crate) fn group(state: TrayState, texts: &Texts) -> Group {
    let text = match (state.stay, state.shortcut) {
        (Some(true), Shortcut::Taken) => "settings-stay-taken",
        (Some(true), _) => "settings-stay-on",
        _ => "settings-stay-text",
    };
    let start = match state.start {
        Start::Refused(_) => "settings-start-refused",
        Start::On | Start::Off => "settings-start-text",
    };
    Group {
        title: word(texts, "settings-tray"),
        start: Row {
            name: word(texts, "settings-start"),
            text: word(texts, start),
        },
        starts: state.start.is_on(),
        stay: Row {
            name: word(texts, "settings-stay"),
            text: word(texts, text),
        },
        stays: state.stay == Some(true),
        widget: Row {
            name: word(texts, "settings-widget"),
            text: word(
                texts,
                if state.widget.is_some() {
                    "settings-widget-on"
                } else {
                    "settings-widget-off"
                },
            ),
        },
        widgets: WIDGETS
            .iter()
            .map(|(size, name)| (*size, word(texts, name), *size == state.widget))
            .collect(),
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
        let state = |stay, shortcut| TrayState {
            stay,
            shortcut,
            ..TrayState::default()
        };
        let asked = question(state(None, Shortcut::On), &texts);
        assert_eq!(asked.title, "Keep Tasklumen in the tray?");
        assert!(asked.text.contains("Ctrl+Alt+Esc"), "{}", asked.text);
        let asked = question(state(None, Shortcut::Taken), &texts);
        assert!(!asked.text.contains("Ctrl+Alt+Esc"), "{}", asked.text);
        assert!(!group(state(None, Shortcut::On), &texts).stays);
        let on = group(state(Some(true), Shortcut::On), &texts);
        assert!(on.stays && on.stay.text.contains("Ctrl+Alt+Esc opens"));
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

    #[test]
    fn the_widget_keeps_the_icon_and_goes_with_it() {
        let texts = Texts::english();
        let tray = NoTray::default();
        let chosen = |tray: &NoTray| {
            let widgets = group(tray.state(), &texts).widgets;
            let chosen: Vec<_> = widgets.into_iter().filter(|(_, _, on)| *on).collect();
            assert_eq!(chosen.len(), 1);
            chosen[0].1.clone()
        };
        assert_eq!(chosen(&tray), "Off");
        tray.set_widget(Some(WidgetSize::Large));
        assert_eq!(chosen(&tray), "Large");
        assert_eq!(tray.state().stay, Some(true));
        tray.set_widget(None);
        assert_eq!(tray.state().stay, Some(true), "the icon stays");
        tray.set_widget(Some(WidgetSize::Small));
        tray.set_stay(false);
        assert_eq!(tray.state().widget, None);
    }

    #[test]
    fn the_start_with_windows_and_the_icon_go_together() {
        let texts = Texts::english();
        let tray = NoTray::default();
        tray.set_start(true);
        let on = group(tray.state(), &texts);
        assert!(on.starts && on.stays);
        tray.set_start(false);
        let off = group(tray.state(), &texts);
        assert!(!off.starts && off.stays);
        tray.set_start(true);
        tray.set_stay(false);
        let none = group(tray.state(), &texts);
        assert!(!none.starts && !none.stays);
        // The switch shows what is, not what the user wanted.
        for on in [true, false] {
            let refused = TrayState {
                start: Start::Refused(on),
                ..TrayState::default()
            };
            let refused = group(refused, &texts);
            assert!(refused.starts == on && refused.start.text != none.start.text);
        }
    }
}

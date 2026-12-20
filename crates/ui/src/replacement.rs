//! Ctrl+Shift+Esc in Settings: whether Windows opens Tasklumen in place of its Task Manager
//! (`system-surfaces.md` 2.3, `service.md` 9). Only setup changes that; the app asks setup.

use crate::settings::Row;
use tasklumen_i18n::{Texts, Value};

/// What Windows opens when somebody asks for its Task Manager.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Opens {
    /// Not read yet.
    #[default]
    Unknown,
    TaskManager,
    Tasklumen,
    /// Another tool, by the name of its program.
    Other(String),
    /// Ours has gone although nobody turned it off here. Most often a security program has removed
    /// it (`contracts.md` [C54]). Nothing writes it again by itself.
    Removed,
}

/// Why the app did not ask setup at all. Setup would refuse after the question of Windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hindrance {
    SafeMode,
    /// The guard task could not handle the path of the launcher.
    UnusualPath,
    /// Another tool uses options of Windows that depend on the path of a program.
    PathFilter,
    /// The organisation does not allow this user a task manager.
    Policy,
    AppLocker,
    /// The launcher does not run for this user.
    Blocked,
}

/// How the last change goes or went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// Setup is at work, and its window says what happens.
    Running,
    /// Setup did not change it: its window has said why, or nobody approved in Windows.
    Unchanged,
    Hindered(Hindrance),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Replacement {
    /// Only the installed copy offers it, never a portable one or one only for this user.
    pub offered: bool,
    pub opens: Opens,
    pub change: Option<Change>,
    /// What an administrator can type when nothing else helps. The question names it.
    pub way_back: String,
}

impl Replacement {
    pub(crate) fn is_on(&self) -> bool {
        self.opens == Opens::Tasklumen
    }

    /// Whether the switch answers a click.
    pub(crate) fn can_change(&self) -> bool {
        self.offered && self.opens != Opens::Unknown && self.change != Some(Change::Running)
    }
}

/// Where the app reads and changes it.
pub trait ReplacementControl: Send + Sync {
    fn now(&self) -> Replacement;

    /// Wakes whoever waits each time [`ReplacementControl::now`] has changed.
    fn subscribe(&self) -> async_channel::Receiver<()>;

    /// Settings has opened: read again what Windows opens. Nothing changes for this.
    fn look(&self);

    /// Lets setup turn it on or off. Windows asks for an administrator first.
    fn set(&self, on: bool);

    /// Opens the Task Manager of Windows itself, also while Windows opens Tasklumen in its place.
    fn open_task_manager(&self);
}

/// Nothing to replace: in the demo, in a measurement and in tests.
#[derive(Debug, Default)]
pub struct NoReplacement;

impl ReplacementControl for NoReplacement {
    fn now(&self) -> Replacement {
        Replacement {
            opens: Opens::TaskManager,
            ..Replacement::default()
        }
    }

    fn subscribe(&self) -> async_channel::Receiver<()> {
        // Nothing ever changes, so whoever waits stops at once.
        async_channel::bounded(1).1
    }

    fn look(&self) {}

    fn set(&self, _: bool) {}

    fn open_task_manager(&self) {}
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Group {
    pub(crate) title: String,
    /// The switch "Open Tasklumen instead".
    pub(crate) instead: Row,
    pub(crate) on: bool,
    pub(crate) usable: bool,
    /// Windows Task Manager itself, with its button.
    pub(crate) own: Row,
    pub(crate) open: String,
}

pub(crate) fn group(now: &Replacement, texts: &Texts) -> Group {
    let word = |id: &str| texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
    let explains = match (&now.opens, now.change) {
        _ if !now.offered => word("settings-instead-portable"),
        (_, Some(Change::Running)) => word("settings-instead-running"),
        (_, Some(Change::Unchanged)) => word("settings-instead-unchanged"),
        (_, Some(Change::Hindered(why))) => word(hindrance(why)),
        (Opens::Unknown | Opens::TaskManager, None) => word("settings-instead-off"),
        (Opens::Tasklumen, None) => word("settings-instead-on"),
        (Opens::Other(tool), None) => {
            let tool = [("tool", Value::Text(tool.clone()))];
            let text = texts.text("settings-instead-other", &tool);
            text.unwrap_or_else(|| "settings-instead-other".to_owned())
        }
        (Opens::Removed, None) => word("settings-instead-removed"),
    };
    Group {
        title: word("settings-task-manager"),
        instead: Row {
            name: word("settings-instead"),
            text: explains,
        },
        on: now.is_on(),
        usable: now.can_change(),
        own: Row {
            name: word("settings-own"),
            text: word("settings-own-text"),
        },
        open: word("settings-own-open"),
    }
}

fn hindrance(why: Hindrance) -> &'static str {
    match why {
        Hindrance::SafeMode => "settings-instead-safe-mode",
        Hindrance::UnusualPath => "settings-instead-unusual-path",
        Hindrance::PathFilter => "settings-instead-path-filter",
        Hindrance::Policy => "settings-instead-policy",
        Hindrance::AppLocker => "settings-instead-app-locker",
        Hindrance::Blocked => "settings-instead-blocked",
    }
}

/// The question before it is turned on (`distribution.md` 6.3): the shortcut that changes
/// nothing comes first, then what changes, then who may object and the way back without
/// Tasklumen.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Question {
    pub(crate) title: String,
    pub(crate) text: String,
    pub(crate) go: String,
    pub(crate) cancel: String,
}

pub(crate) fn question(now: &Replacement, texts: &Texts) -> Question {
    let word = |id: &str| texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
    let fill = |id: &str, name: &str, value: &str| {
        let value = [(name, Value::Text(value.to_owned()))];
        texts.text(id, &value).unwrap_or_else(|| id.to_owned())
    };
    let mut parts = Vec::new();
    if let Opens::Other(tool) = &now.opens {
        parts.push(fill("instead-ask-other", "tool", tool));
    }
    parts.push(word("instead-ask-shortcut"));
    parts.push(word("instead-ask-change"));
    parts.push(fill("instead-ask-security", "command", &now.way_back));
    Question {
        title: word("instead-ask"),
        text: parts.join("\n\n"),
        go: word("instead-ask-go"),
        cancel: word("end-cancel"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn installed(opens: Opens) -> Replacement {
        Replacement {
            offered: true,
            opens,
            change: None,
            way_back: r"reg delete HKLM\x /v Debugger /f".to_owned(),
        }
    }

    #[test]
    fn only_the_installed_copy_offers_it() {
        let texts = Texts::english();
        let portable = group(&NoReplacement.now(), &texts);
        assert_eq!(portable.title, "Task Manager");
        assert_eq!(portable.instead.name, "Open Tasklumen instead");
        assert_eq!(portable.instead.text, "This needs the installed version.");
        assert!(!portable.on && !portable.usable);
        assert_eq!(portable.open, "Open");

        let off = group(&installed(Opens::TaskManager), &texts);
        assert!(!off.on && off.usable);
        assert_eq!(
            off.instead.text,
            "Often Ctrl+Alt+Esc is enough, and it changes nothing in Windows."
        );
        let on = group(&installed(Opens::Tasklumen), &texts);
        assert!(on.on && on.usable);
        // Until the registry has been read, nothing can be pressed.
        assert!(!group(&installed(Opens::Unknown), &texts).usable);
    }

    #[test]
    fn each_state_has_its_own_words() {
        let texts = Texts::english();
        let other = group(&installed(Opens::Other("procexp64.exe".into())), &texts);
        assert!(!other.on && other.usable);
        assert!(other.instead.text.contains("procexp64.exe"), "{other:?}");
        let removed = group(&installed(Opens::Removed), &texts);
        assert!(!removed.on && removed.usable);
        assert!(
            removed.instead.text.contains("Security programs"),
            "{removed:?}"
        );

        let running = Replacement {
            change: Some(Change::Running),
            ..installed(Opens::TaskManager)
        };
        let running = group(&running, &texts);
        assert!(!running.usable);
        assert!(
            running.instead.text.contains("administrator"),
            "{running:?}"
        );

        let hindrances = [
            Hindrance::SafeMode,
            Hindrance::UnusualPath,
            Hindrance::PathFilter,
            Hindrance::Policy,
            Hindrance::AppLocker,
            Hindrance::Blocked,
        ];
        let mut said: Vec<String> = hindrances
            .into_iter()
            .map(|why| {
                let now = Replacement {
                    change: Some(Change::Hindered(why)),
                    ..installed(Opens::TaskManager)
                };
                let text = group(&now, &texts).instead.text;
                assert!(text.starts_with("Nothing was changed. "), "{why:?}: {text}");
                text
            })
            .collect();
        said.dedup();
        assert_eq!(said.len(), hindrances.len());
    }

    #[test]
    fn the_question_names_the_shortcut_first_and_the_way_back_last() {
        let texts = Texts::english();
        let asked = question(&installed(Opens::TaskManager), &texts);
        assert_eq!(
            asked.title,
            "Open Tasklumen instead of Windows Task Manager?"
        );
        assert_eq!(asked.go, "Turn on");
        assert_eq!(asked.cancel, "Cancel");
        assert!(
            asked.text.starts_with("Ctrl+Alt+Esc opens Tasklumen"),
            "{asked:?}"
        );
        assert!(asked.text.contains("Kaspersky"), "{asked:?}");
        assert!(
            asked.text.ends_with(r"reg delete HKLM\x /v Debugger /f"),
            "{asked:?}"
        );

        let other = question(&installed(Opens::Other("procexp64.exe".into())), &texts);
        assert!(
            other.text.starts_with("Now procexp64.exe opens"),
            "{other:?}"
        );
    }
}

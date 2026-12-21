//! Updates in Settings: whether Tasklumen may ask for a new version once a day, and what it found
//! (`service.md` 11.2, `contracts.md` [C53]). The app asks; this only shows the answer.

use crate::settings::Row;
use tasklumen_i18n::{Texts, Value};

/// What the last look for a new version found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Found {
    /// Nothing yet in this run.
    #[default]
    Nothing,
    /// This version has no keys to check a release with, so it asks nobody.
    NoKeys,
    Asking,
    Newest,
    /// A newer version, by its number.
    Newer(String),
    /// A newer version, but Scoop updates this copy.
    Scoop(String),
    /// The answer was not ours, or older than one before. Nothing is kept of it.
    Unverified,
    /// The newest answer has passed its date, so somebody may keep a newer one from us.
    Unconfirmed,
    /// No network, or the server did not answer with the file.
    Unreachable,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Updates {
    /// Whether the user allows the check. `None`: nobody has asked yet, so nothing is checked.
    pub allowed: Option<bool>,
    pub found: Found,
}

/// Where the app reads and changes it.
pub trait UpdatesControl: Send + Sync {
    fn now(&self) -> Updates;

    /// Wakes whoever waits each time [`UpdatesControl::now`] has changed.
    fn subscribe(&self) -> async_channel::Receiver<()>;

    /// The answer of the user. From now on it wins over the one given to setup.
    fn allow(&self, on: bool);

    /// Asks now, and not only when a day has passed.
    fn check(&self);

    /// Opens the page with the releases in the browser.
    fn open_releases(&self);
}

/// Nothing is asked: in the demo, in a measurement and in tests.
#[derive(Debug, Default)]
pub struct NoUpdates;

impl UpdatesControl for NoUpdates {
    fn now(&self) -> Updates {
        Updates::default()
    }

    fn subscribe(&self) -> async_channel::Receiver<()> {
        // Nothing ever changes, so whoever waits stops at once.
        async_channel::bounded(1).1
    }

    fn allow(&self, _: bool) {}

    fn check(&self) {}

    fn open_releases(&self) {}
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Group {
    pub(crate) title: String,
    /// The switch "Check once a day for a new version", and what the last look found.
    pub(crate) check: Row,
    pub(crate) on: bool,
    /// The button that asks at once, while asking is allowed and could find something.
    pub(crate) now: Option<String>,
    /// The page of the releases, where setup is.
    pub(crate) releases: Row,
    pub(crate) open: String,
}

pub(crate) fn group(now: &Updates, texts: &Texts) -> Group {
    let word = |id: &str| texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
    let version = |id: &str, version: &str| {
        let version = [("version", Value::Text(version.to_owned()))];
        texts.text(id, &version).unwrap_or_else(|| id.to_owned())
    };
    let on = now.allowed == Some(true);
    let explains = match (&now.found, now.allowed) {
        (Found::NoKeys, _) => word("settings-updates-no-keys"),
        (_, None) => word("settings-updates-not-asked"),
        (_, Some(false)) => word("settings-updates-off"),
        (Found::Nothing, Some(true)) => word("settings-updates-on"),
        (Found::Asking, Some(true)) => word("settings-updates-asking"),
        (Found::Newest, Some(true)) => word("settings-updates-newest"),
        (Found::Newer(number), Some(true)) => version("settings-updates-newer", number),
        (Found::Scoop(number), Some(true)) => version("settings-updates-scoop", number),
        (Found::Unverified, Some(true)) => word("settings-updates-unverified"),
        (Found::Unconfirmed, Some(true)) => word("settings-updates-unconfirmed"),
        (Found::Unreachable, Some(true)) => word("settings-updates-unreachable"),
    };
    let can_ask = on && !matches!(now.found, Found::NoKeys | Found::Asking);
    Group {
        title: word("settings-updates"),
        check: Row {
            name: word("settings-updates-check"),
            text: explains,
        },
        on,
        now: can_ask.then(|| word("settings-updates-now")),
        releases: Row {
            name: word("settings-releases"),
            text: word("settings-releases-text"),
        },
        open: word("settings-releases-open"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts() -> Texts {
        Texts::english()
    }

    #[test]
    fn nothing_is_asked_without_a_yes() {
        for allowed in [None, Some(false)] {
            let now = Updates {
                allowed,
                found: Found::Nothing,
            };
            let group = group(&now, &texts());
            assert!(!group.on);
            assert_eq!(group.now, None, "{allowed:?}");
        }
        let asked = group(
            &Updates {
                allowed: None,
                found: Found::Nothing,
            },
            &texts(),
        );
        assert!(asked.check.text.contains("until you turn"), "{asked:?}");
    }

    #[test]
    fn a_version_without_keys_says_so_whatever_the_answer() {
        for allowed in [None, Some(false), Some(true)] {
            let now = Updates {
                allowed,
                found: Found::NoKeys,
            };
            let group = group(&now, &texts());
            assert!(group.check.text.contains("no keys"), "{group:?}");
            assert_eq!(group.now, None);
            assert_eq!(group.on, allowed == Some(true));
        }
    }

    #[test]
    fn each_finding_has_its_own_words() {
        let found = [
            Found::Nothing,
            Found::Asking,
            Found::Newest,
            Found::Newer("0.1.0-beta.9".into()),
            Found::Scoop("0.1.0-beta.9".into()),
            Found::Unverified,
            Found::Unconfirmed,
            Found::Unreachable,
        ];
        let texts = texts();
        let words: Vec<_> = found
            .iter()
            .map(|found| {
                let now = Updates {
                    allowed: Some(true),
                    found: found.clone(),
                };
                group(&now, &texts).check.text
            })
            .collect();
        for (index, text) in words.iter().enumerate() {
            assert!(
                !text.starts_with("settings-"),
                "no text for {:?}",
                found[index]
            );
            assert!(
                words.iter().filter(|other| *other == text).count() == 1,
                "{text}"
            );
        }
        assert!(words[3].contains("0.1.0-beta.9"));
        assert!(words[4].contains("scoop update tasklumen"));
    }

    #[test]
    fn the_button_asks_only_when_an_answer_could_come() {
        let with = |found| {
            let now = Updates {
                allowed: Some(true),
                found,
            };
            group(&now, &texts()).now
        };
        assert!(with(Found::Newest).is_some());
        assert!(with(Found::Unreachable).is_some());
        assert_eq!(with(Found::Asking), None);
        assert_eq!(with(Found::NoKeys), None);
    }
}

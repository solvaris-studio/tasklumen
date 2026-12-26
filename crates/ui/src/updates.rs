//! Updates in Settings: whether Tasklumen may ask for a new version once a day, and what it found
//! (`service.md` 11.2, `contracts.md` [C53]), and the button that installs it (10.3, 11.6). The app
//! does the work; this only shows it.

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
    /// The server answers, but has no release: none is published yet, or its files are just being
    /// replaced.
    Unpublished,
    /// No network, or the server has a problem.
    Unreachable,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Updates {
    /// Whether the user allows the check. `None`: nobody has asked yet, so nothing is checked.
    pub allowed: Option<bool>,
    pub found: Found,
    /// Who puts a newer version in place of this copy. `None`: nobody here, for example in a copy of
    /// Scoop or in a build of the source.
    pub installs: Option<Installer>,
    /// The install in this run, if the user has pressed the button.
    pub install: Option<Install>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Installer {
    /// The setup beside the copy that it installed for all users, after the approval of Windows.
    Setup,
    /// The app itself, in a copy for one user and in a portable one.
    App,
}

/// How the install of a newer version goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Install {
    /// The package comes from GitHub. So much of it is there, from 0 to 100.
    Downloading { percent: u8 },
    /// Setup has the package. Windows asks for an administrator, the window of setup shows the
    /// rest, and Tasklumen closes and opens again.
    Setup,
    /// The app puts the new files in place of its own, and the new version starts. Its window comes
    /// in place of this one.
    Exchanging,
    /// Nothing was changed.
    Failed(NotInstalled),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotInstalled {
    /// No network, the server, or the disk.
    Download,
    /// The package did not match its release, also the second time.
    Damaged,
    /// The setup of this copy is missing, or does not start.
    NoSetup,
    /// Setup has not installed it. Its window has said why, or nobody approved in Windows.
    Setup,
    /// The new files could not be put in place of the old ones: the folder is read-only, the disk
    /// is full, or a file is in use.
    Exchange,
    /// The new version did not work here, so its files went again and this version came back.
    NotProven,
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

    /// Downloads the newer version and puts it in place, with setup or by itself.
    fn install(&self);

    /// Stops the download.
    fn cancel(&self);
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

    fn install(&self) {}

    fn cancel(&self) {}
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Group {
    pub(crate) title: String,
    /// The switch "Check once a day for a new version", and what the last look found.
    pub(crate) check: Row,
    pub(crate) on: bool,
    /// The button that asks at once, while asking is allowed and could find something.
    pub(crate) now: Option<String>,
    /// The newer version, while this copy can install it.
    pub(crate) update: Option<Update>,
    /// The page of the releases, where setup is.
    pub(crate) releases: Row,
    pub(crate) open: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Update {
    pub(crate) row: Row,
    pub(crate) button: Option<Button>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Button {
    Install(String),
    Cancel(String),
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
        (Found::Newer(number), Some(true)) if now.installs.is_some() => {
            version("settings-updates-here", number)
        }
        (Found::Newer(number), Some(true)) => version("settings-updates-newer", number),
        (Found::Scoop(number), Some(true)) => version("settings-updates-scoop", number),
        (Found::Unverified, Some(true)) => word("settings-updates-unverified"),
        (Found::Unconfirmed, Some(true)) => word("settings-updates-unconfirmed"),
        (Found::Unpublished, Some(true)) => word("settings-updates-unpublished"),
        (Found::Unreachable, Some(true)) => word("settings-updates-unreachable"),
    };
    let busy = matches!(
        now.install,
        Some(Install::Downloading { .. } | Install::Setup | Install::Exchanging)
    );
    let can_ask = on && !busy && !matches!(now.found, Found::NoKeys | Found::Asking);
    let update = match (&now.found, now.installs) {
        (Found::Newer(number), Some(installer)) if on => {
            Some(update(number, installer, now.install, texts))
        }
        _ => None,
    };
    Group {
        title: word("settings-updates"),
        check: Row {
            name: word("settings-updates-check"),
            text: explains,
        },
        on,
        now: can_ask.then(|| word("settings-updates-now")),
        update,
        releases: Row {
            name: word("settings-releases"),
            text: word("settings-releases-text"),
        },
        open: word("settings-releases-open"),
    }
}

fn update(version: &str, installer: Installer, install: Option<Install>, texts: &Texts) -> Update {
    let word = |id: &str| texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
    let explains = match (install, installer) {
        (None, Installer::Setup) => word("settings-update-ready"),
        (None, Installer::App) => word("settings-update-ready-app"),
        (Some(install), _) => explains(install, texts),
    };
    let button = match install {
        Some(Install::Downloading { .. }) => Some(Button::Cancel(word("settings-update-cancel"))),
        // Nothing to press while the files change hands, and after a version that did not work only
        // a new check brings the release back.
        Some(
            Install::Setup
            | Install::Exchanging
            | Install::Failed(NotInstalled::NoSetup | NotInstalled::NotProven),
        ) => None,
        None | Some(Install::Failed(_)) => Some(Button::Install(word("settings-update-install"))),
    };
    let name = [("version", Value::Text(version.to_owned()))];
    Update {
        row: Row {
            name: texts
                .text("settings-update", &name)
                .unwrap_or_else(|| "settings-update".to_owned()),
            text: explains,
        },
        button,
    }
}

fn explains(install: Install, texts: &Texts) -> String {
    let id = match install {
        Install::Downloading { percent } => {
            let percent = [("percent", Value::Number(f64::from(percent)))];
            let text = texts.text("settings-update-downloading", &percent);
            return text.unwrap_or_else(|| "settings-update-downloading".to_owned());
        }
        Install::Setup => "settings-update-setup",
        Install::Exchanging => "settings-update-exchanging",
        Install::Failed(NotInstalled::Download) => "settings-update-download-failed",
        Install::Failed(NotInstalled::Damaged) => "settings-update-damaged",
        Install::Failed(NotInstalled::NoSetup) => "settings-update-no-setup",
        Install::Failed(NotInstalled::Setup) => "settings-update-not-installed",
        Install::Failed(NotInstalled::Exchange) => "settings-update-not-exchanged",
        Install::Failed(NotInstalled::NotProven) => "settings-update-not-proven",
    };
    texts.text(id, &[]).unwrap_or_else(|| id.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts() -> Texts {
        Texts::english()
    }

    fn with(allowed: Option<bool>, found: Found) -> Updates {
        Updates {
            allowed,
            found,
            ..Updates::default()
        }
    }

    fn newer(install: Option<Install>) -> Updates {
        Updates {
            installs: Some(Installer::Setup),
            install,
            ..with(Some(true), Found::Newer("0.1.0-beta.9".into()))
        }
    }

    #[test]
    fn nothing_is_asked_without_a_yes() {
        for allowed in [None, Some(false)] {
            let group = group(&with(allowed, Found::Nothing), &texts());
            assert!(!group.on);
            assert_eq!(group.now, None, "{allowed:?}");
        }
        let asked = group(&with(None, Found::Nothing), &texts());
        assert!(asked.check.text.contains("until you turn"), "{asked:?}");
    }

    #[test]
    fn a_version_without_keys_says_so_whatever_the_answer() {
        for allowed in [None, Some(false), Some(true)] {
            let group = group(&with(allowed, Found::NoKeys), &texts());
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
            Found::Unpublished,
            Found::Unreachable,
        ];
        let texts = texts();
        let mut words: Vec<_> = found
            .iter()
            .map(|found| group(&with(Some(true), found.clone()), &texts).check.text)
            .collect();
        words.push(group(&newer(None), &texts).check.text);
        for text in &words {
            assert!(!text.starts_with("settings-"), "no text: {text}");
            let same = words.iter().filter(|other| *other == text).count();
            assert_eq!(same, 1, "{text}");
        }
        assert!(words[3].contains("0.1.0-beta.9"));
        assert!(words[4].contains("scoop update tasklumen"));
        assert!(words[9].contains("0.1.0-beta.9"));
    }

    #[test]
    fn the_button_asks_only_when_an_answer_could_come() {
        let now = |found| group(&with(Some(true), found), &texts()).now;
        assert!(now(Found::Newest).is_some());
        assert!(now(Found::Unpublished).is_some());
        assert!(now(Found::Unreachable).is_some());
        assert_eq!(now(Found::Asking), None);
        assert_eq!(now(Found::NoKeys), None);
        // Not while an install runs.
        let downloading = Some(Install::Downloading { percent: 5 });
        assert_eq!(group(&newer(downloading), &texts()).now, None);
        assert_eq!(group(&newer(Some(Install::Setup)), &texts()).now, None);
        let exchanging = Some(Install::Exchanging);
        assert_eq!(group(&newer(exchanging), &texts()).now, None);
    }

    #[test]
    fn only_a_copy_that_installs_itself_offers_install() {
        let texts = texts();
        assert!(group(&newer(None), &texts).update.is_some());
        let elsewhere = Updates {
            installs: None,
            ..newer(None)
        };
        assert_eq!(group(&elsewhere, &texts).update, None);
        // Nothing newer, or the check is off.
        let newest = Updates {
            found: Found::Newest,
            ..newer(None)
        };
        assert_eq!(group(&newest, &texts).update, None);
        let off = Updates {
            allowed: Some(false),
            ..newer(None)
        };
        assert_eq!(group(&off, &texts).update, None);
    }

    #[test]
    fn each_step_of_the_install_has_its_words_and_button() {
        let texts = texts();
        let by_app = Updates {
            installs: Some(Installer::App),
            ..newer(None)
        };
        let by_app = group(&by_app, &texts).update.unwrap();
        let steps = [
            None,
            Some(Install::Downloading { percent: 42 }),
            Some(Install::Setup),
            Some(Install::Failed(NotInstalled::Download)),
            Some(Install::Failed(NotInstalled::Damaged)),
            Some(Install::Failed(NotInstalled::NoSetup)),
            Some(Install::Failed(NotInstalled::Setup)),
            Some(Install::Exchanging),
            Some(Install::Failed(NotInstalled::Exchange)),
            Some(Install::Failed(NotInstalled::NotProven)),
        ];
        let mut updates: Vec<Update> = steps
            .iter()
            .map(|step| group(&newer(*step), &texts).update.unwrap())
            .collect();
        // The app says that it does the work itself.
        assert!(by_app.row.text.contains("this copy"), "{by_app:?}");
        updates.push(by_app);
        for (step, update) in steps.iter().zip(&updates) {
            assert_eq!(update.row.name, "Version 0.1.0-beta.9", "{step:?}");
            assert!(!update.row.text.starts_with("settings-"), "{step:?}");
            let same = updates
                .iter()
                .filter(|other| other.row.text == update.row.text);
            assert_eq!(same.count(), 1, "{step:?}");
        }
        assert!(updates[1].row.text.contains("42"), "{:?}", updates[1]);
        let install = Some(Button::Install("Install".into()));
        let cancel = Some(Button::Cancel("Cancel".into()));
        let buttons: Vec<_> = updates.into_iter().map(|update| update.button).collect();
        let wanted = [
            &install, &cancel, &None, &install, &install, &None, &install, &None, &install, &None,
            &install,
        ];
        assert_eq!(buttons.iter().collect::<Vec<_>>(), wanted);
    }
}

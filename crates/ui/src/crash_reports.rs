//! Crash reports in Settings, and the question after a crash (`system-surfaces.md` 2.3,
//! `PRIVACY.md`). The app writes, keeps and sends them; this only shows it.

use crate::settings::Row;
use std::sync::{Mutex, PoisonError};
use tasklumen_i18n::Texts;

/// What the user wants to happen after a crash.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CrashChoice {
    /// Nothing is sent. This counts until the user chooses something else.
    #[default]
    Never,
    /// The next start asks, and shows the whole report.
    Ask,
    Always,
}

impl CrashChoice {
    const ALL: [Self; 3] = [Self::Never, Self::Ask, Self::Always];
}

/// How the sending in this run went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sending {
    Now,
    Sent,
    /// No network, or the server has a problem. The report stays for the next start.
    Failed,
    /// The server does not take it, so it was deleted.
    Refused,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CrashReports {
    /// Whether this version knows a server for them. Without one nothing is written, asked or sent.
    pub has_server: bool,
    pub choice: CrashChoice,
    /// The report about the last crash, exactly as it would be sent, while the user is asked.
    pub question: Option<String>,
    pub sending: Option<Sending>,
}

/// Where the app reads and changes it.
pub trait CrashReportsControl: Send + Sync {
    fn now(&self) -> CrashReports;

    /// Wakes whoever waits each time [`CrashReportsControl::now`] has changed.
    fn subscribe(&self) -> async_channel::Receiver<()>;

    fn choose(&self, choice: CrashChoice);

    /// The answer to the question: sends the report that it showed, or deletes it.
    fn answer(&self, send: bool);
}

/// Nothing is written or sent: in the demo, in a measurement and in tests. It only remembers the
/// choice.
#[derive(Debug, Default)]
pub struct NoCrashReports {
    has_server: bool,
    choice: Mutex<CrashChoice>,
}

impl NoCrashReports {
    /// `has_server`: whether this version knows one, so that Settings shows what it always shows.
    pub fn new(has_server: bool) -> Self {
        Self {
            has_server,
            ..Self::default()
        }
    }
}

impl CrashReportsControl for NoCrashReports {
    fn now(&self) -> CrashReports {
        CrashReports {
            has_server: self.has_server,
            choice: *self.choice.lock().unwrap_or_else(PoisonError::into_inner),
            ..CrashReports::default()
        }
    }

    fn subscribe(&self) -> async_channel::Receiver<()> {
        // Nothing ever changes, so whoever waits stops at once.
        async_channel::bounded(1).1
    }

    fn choose(&self, choice: CrashChoice) {
        *self.choice.lock().unwrap_or_else(PoisonError::into_inner) = choice;
    }

    fn answer(&self, _: bool) {}
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Group {
    pub(crate) title: String,
    pub(crate) row: Row,
    /// Each choice with its name, and whether it counts now.
    pub(crate) choices: [(CrashChoice, String, bool); 3],
    pub(crate) usable: bool,
}

pub(crate) fn group(now: &CrashReports, texts: &Texts) -> Group {
    let word = |id: &str| texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
    let explains = match (now.has_server, now.sending, now.choice) {
        (false, ..) => "settings-crashes-no-server",
        (_, Some(Sending::Now), _) => "settings-crashes-sending",
        (_, Some(Sending::Sent), _) => "settings-crashes-sent",
        (_, Some(Sending::Failed), _) => "settings-crashes-not-sent",
        (_, Some(Sending::Refused), _) => "settings-crashes-refused",
        (_, None, CrashChoice::Never) => "settings-crashes-never-text",
        (_, None, CrashChoice::Ask) => "settings-crashes-ask-text",
        (_, None, CrashChoice::Always) => "settings-crashes-always-text",
    };
    // Whatever was chosen in another version: without a server nothing is sent.
    let chosen = if now.has_server {
        now.choice
    } else {
        CrashChoice::Never
    };
    Group {
        title: word("settings-crashes"),
        row: Row {
            name: word("settings-crashes-send"),
            text: word(explains),
        },
        choices: CrashChoice::ALL.map(|choice| {
            let name = word(match choice {
                CrashChoice::Never => "settings-crashes-never",
                CrashChoice::Ask => "settings-crashes-ask",
                CrashChoice::Always => "settings-crashes-always",
            });
            (choice, name, choice == chosen)
        }),
        usable: now.has_server,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Question {
    pub(crate) title: String,
    pub(crate) text: String,
    /// The whole report, to the character.
    pub(crate) report: String,
    pub(crate) send: String,
    pub(crate) delete: String,
}

pub(crate) fn question(now: &CrashReports, texts: &Texts) -> Option<Question> {
    let word = |id: &str| texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
    Some(Question {
        report: now.question.clone()?,
        title: word("crash-ask"),
        text: word("crash-ask-text"),
        send: word("crash-ask-send"),
        delete: word("crash-ask-delete"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(choice: CrashChoice, sending: Option<Sending>) -> CrashReports {
        CrashReports {
            has_server: true,
            choice,
            sending,
            ..CrashReports::default()
        }
    }

    #[test]
    fn nothing_is_sent_until_the_user_chooses_it() {
        assert_eq!(CrashReports::default().choice, CrashChoice::Never);
        assert_eq!(NoCrashReports::default().now(), CrashReports::default());
        let group = group(&with(CrashChoice::Never, None), &Texts::english());
        assert!(group.row.text.contains("Nothing is sent"), "{group:?}");
    }

    #[test]
    fn a_version_without_a_server_says_so_whatever_was_chosen() {
        for choice in CrashChoice::ALL {
            let now = CrashReports {
                has_server: false,
                ..with(choice, None)
            };
            let group = group(&now, &Texts::english());
            assert!(!group.usable);
            assert!(group.row.text.contains("no address"), "{group:?}");
            let chosen = group.choices.map(|(_, _, chosen)| chosen);
            assert_eq!(chosen, [true, false, false]);
        }
    }

    #[test]
    fn each_state_has_its_own_words() {
        let sending = [
            Sending::Now,
            Sending::Sent,
            Sending::Failed,
            Sending::Refused,
        ];
        let states = CrashChoice::ALL
            .map(|choice| with(choice, None))
            .into_iter()
            .chain(sending.map(|sending| with(CrashChoice::Always, Some(sending))));
        let texts = Texts::english();
        let words: Vec<_> = states.map(|now| group(&now, &texts)).collect();
        for group in &words {
            let text = &group.row.text;
            assert!(!text.starts_with("settings-"), "no text: {text}");
            let same = words.iter().filter(|other| other.row.text == *text);
            assert_eq!(same.count(), 1, "{text}");
            assert!(group.usable);
            assert_eq!(group.choices.iter().filter(|choice| choice.2).count(), 1);
            for (_, name, _) in &group.choices {
                assert!(!name.starts_with("settings-"), "no text: {name}");
            }
        }
    }

    #[test]
    fn the_question_shows_the_report_to_the_character() {
        let mut now = with(CrashChoice::Ask, None);
        let texts = Texts::english();
        assert_eq!(question(&now, &texts), None);
        let report = r#"{"format":1,"file":"crates/ui/src/now.rs","line":7}"#;
        now.question = Some(report.to_owned());
        let question = question(&now, &texts).unwrap();
        assert_eq!(question.report, report);
        for word in [
            &question.title,
            &question.text,
            &question.send,
            &question.delete,
        ] {
            assert!(!word.starts_with("crash-"), "no text: {word}");
        }
    }
}

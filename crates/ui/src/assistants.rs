//! What AI assistants on this PC may read, as Settings shows it. They ask through `tl mcp`, which
//! looks at the choice before each answer.

use crate::settings::Row;
use std::sync::{Mutex, PoisonError};
use tasklumen_i18n::Texts;

/// What the user allows. At first nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Assistants {
    /// What slows this PC down now, and what the apps use.
    pub now: bool,
    /// Also the history. Only together with `now`.
    pub history: bool,
}

impl Assistants {
    /// The first switch. Whoever turns it off takes back everything.
    pub(crate) fn with_now(self, on: bool) -> Self {
        Self {
            now: on,
            history: on && self.history,
        }
    }

    pub(crate) fn with_history(self, on: bool) -> Self {
        Self {
            history: on && self.now,
            ..self
        }
    }
}

/// Where the app keeps the choice.
pub trait AssistantsControl: Send + Sync {
    fn allowed(&self) -> Assistants;

    fn allow(&self, what: Assistants);
}

/// No file for it: in the demo, in a measurement and in tests. It only remembers the choice.
#[derive(Debug, Default)]
pub struct NoAssistants(Mutex<Assistants>);

impl AssistantsControl for NoAssistants {
    fn allowed(&self) -> Assistants {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn allow(&self, what: Assistants) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = what;
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Group {
    pub(crate) title: String,
    pub(crate) now: Row,
    /// Only where the first switch is on.
    pub(crate) history: Option<Row>,
}

pub(crate) fn group(allowed: Assistants, texts: &Texts) -> Group {
    let word = |id: &str| texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
    Group {
        title: word("settings-assistants"),
        now: Row {
            name: word("settings-assistants-now"),
            text: word("settings-assistants-now-text"),
        },
        history: allowed.now.then(|| Row {
            name: word("settings-assistants-history"),
            text: word("settings-assistants-history-text"),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_history_goes_with_the_first_switch() {
        let none = Assistants::default();
        assert_eq!(none.with_history(true), none);
        let now = none.with_now(true);
        assert!(now.now && !now.history);
        let both = now.with_history(true);
        assert!(both.now && both.history);
        assert_eq!(both.with_history(false), now);
        assert_eq!(both.with_now(false), none);

        let texts = Texts::english();
        assert_eq!(group(none, &texts).history, None);
        let group = group(now, &texts);
        assert_eq!(group.title, "AI assistants");
        assert_eq!(group.history.unwrap().name, "Also the history");
    }
}

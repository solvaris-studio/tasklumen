//! What the screen reader finds of words that are only drawn, and what it tells by itself: what came
//! of a click in Settings, the end of a search, the entry that is chosen in the palette, and a note
//! (`system.md` 15).
//!
//! The library counts levels and places from 0, and Windows adds the one back. The size of a list
//! belongs to the list, not to its entries.

use super::MainView;
use crate::{
    Change, Found, Install, Opens, Sending, Shortcut, Start, crash_reports,
    now::Reading,
    replacement,
    settings::{self, Copying, Picking},
    tray, updates,
};
use gpui_kit::{Div, Role, SharedString, Stateful, StatefulInteractiveElement as _, Task, Window};
use tasklumen_core::{history::Erasing, model::Page};

/// A text on the screen has no place of its own for the screen reader. These give it one.
pub(super) trait Heard {
    /// The words that stand here.
    fn reads(self, words: impl Into<SharedString>) -> Self;
    /// A heading of this level.
    fn heads(self, level: usize, words: impl Into<SharedString>) -> Self;
    /// One of the five readings, with how full its tube is.
    fn measures(self, reading: &Reading) -> Self;
}

impl Heard for Stateful<Div> {
    fn reads(self, words: impl Into<SharedString>) -> Self {
        // The name of a label is its value.
        self.role(Role::Label).aria_value(words)
    }

    fn heads(self, level: usize, words: impl Into<SharedString>) -> Self {
        self.role(Role::Heading)
            .aria_level(level.saturating_sub(1))
            .aria_label(words)
    }

    fn measures(self, reading: &Reading) -> Self {
        // The reader hears the reading with its detail, also where it is not shown.
        let meter = self
            .role(Role::Meter)
            .aria_label(reading.heard.clone())
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(100.);
        // In f64, as the words on the screen, so that the value is their number.
        let meter = match reading.fill {
            Some(fill) => meter.aria_numeric_value((f64::from(fill) * 100.).round()),
            None => meter,
        };
        match &reading.told {
            Some(told) => meter.aria_description(told.clone()),
            None => meter,
        }
    }
}

/// How a row of Settings stands after what was pressed in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Outcome {
    /// Nothing to tell.
    Quiet,
    /// Not read yet, so what comes next is no news.
    Unknown,
    /// The words of the row. Only another key makes them news: a percent that grows does not.
    Words { key: String, words: String },
}

impl Outcome {
    fn of(words: String) -> Self {
        Self::Words {
            key: words.clone(),
            words,
        }
    }

    fn when(tells: bool, words: String) -> Self {
        if tells { Self::of(words) } else { Self::Quiet }
    }

    /// The words to tell, if this is news after `before`.
    fn news(&self, before: &Self) -> Option<&str> {
        let Self::Words { key, words } = self else {
            return None;
        };
        match before {
            Self::Unknown => None,
            Self::Words { key: last, .. } if last == key => None,
            _ => Some(words),
        }
    }
}

/// What the screen reader was told, and what waits to be told.
#[derive(Default)]
pub(super) struct News {
    /// How the rows of Settings stood when it heard of them last.
    outcomes: Option<Vec<Outcome>>,
    /// It knows how the search on Find ended.
    pub(super) found: bool,
    /// The last note under the commands of a page.
    note: Option<String>,
    /// Of the palette: the entry that the arrows chose, or how many there are for what was typed,
    /// once nobody types any more.
    pub(super) palette: Option<String>,
    pub(super) typed: Option<Task<()>>,
    /// The page or the palette that the last words were about is gone.
    pub(super) stale: bool,
}

impl MainView {
    /// Everything that is new since the last frame. While another window is active, such as the
    /// dialog for a file, it waits, so that nobody misses it.
    pub(super) fn news(&mut self, window: &Window) -> Vec<String> {
        if !window.is_a11y_active() {
            // Who starts a reader now finds all this on the page.
            self.news.outcomes = None;
            self.news.palette = None;
            self.news.note.clone_from(&self.note);
            let _ = self.news_of_find();
            return Vec::new();
        }
        if !window.is_window_active()
            && (self.page != Page::Settings || self.news.outcomes.is_some())
        {
            return Vec::new();
        }
        let palette = self.news.palette.take();
        let found = self.news_of_find();
        let note = self.news_of_note();
        let settings = self.news_of_settings();
        [palette, found, note, settings]
            .into_iter()
            .flatten()
            .collect()
    }

    /// The end of a search, once: the title says it. Hits that come one by one are not told.
    fn news_of_find(&mut self) -> Option<String> {
        if self.page != Page::Ports || self.news.found {
            return None;
        }
        let shown = self.shown_find();
        let words = if shown.wrong {
            self.texts.text("find-wrong", &[])?
        } else if shown.start || shown.looking || shown.waits || shown.server.is_some() {
            return None;
        } else {
            shown.title.plain()
        };
        self.news.found = true;
        Some(words)
    }

    /// What came of a command. It is news also if the last one ended with the same words.
    pub(super) fn set_note(&mut self, note: Option<String>) {
        self.news.note = None;
        self.note = note;
    }

    /// What came of a command for an app: "Asked.", or why it did not work.
    fn news_of_note(&mut self) -> Option<String> {
        if self.note == self.news.note {
            return None;
        }
        self.news.note.clone_from(&self.note);
        self.note.clone()
    }

    /// The rows of Settings in which something can come of a click, each at its own place.
    fn outcomes(&self) -> Vec<Outcome> {
        let texts = &self.texts;
        let state = self.history.state();
        let now = self.source.latest().map(|snapshot| snapshot.unix_s);
        let offset = (self.utc_offset)();
        let history = settings::history(&state, now, offset, &self.copying, texts);
        let replacing = self.replacement.now();
        let asked = self.updates.now();
        let update = updates::group(&asked, texts);
        let told = self.tray.state();
        let rows = tray::group(told, texts);
        let crashes = self.crash_reports.now();
        let sent = crashes.sending.is_some_and(|now| now != Sending::Now);
        let nothing = matches!(&self.picking, Picking::Open(apps) if apps.is_empty());
        let picking = if nothing {
            "settings-not-recorded-nothing"
        } else {
            "settings-not-recorded-reading"
        };
        vec![
            Outcome::when(history.paused, history.pause.name),
            Outcome::when(state.erasing != Erasing::None, history.delete.text),
            Outcome::when(
                !matches!(self.copying, Copying::Idle | Copying::Choosing),
                history.copy.text,
            ),
            Outcome::when(
                nothing || self.picking == Picking::Reading,
                texts.text(picking, &[]).unwrap_or_default(),
            ),
            if replacing.opens == Opens::Unknown && replacing.change != Some(Change::Running) {
                Outcome::Unknown
            } else {
                Outcome::of(replacement::group(&replacing, texts).instead.text)
            },
            Outcome::when(
                asked.allowed == Some(true) && asked.found != Found::Nothing,
                update.check.text,
            ),
            match (asked.install, update.update) {
                (Some(Install::Downloading { .. }), Some(update)) => Outcome::Words {
                    key: "downloading".to_owned(),
                    words: update.row.text,
                },
                (Some(_), Some(update)) => Outcome::of(update.row.text),
                _ => Outcome::Quiet,
            },
            Outcome::when(sent, crash_reports::group(&crashes, texts).row.text),
            Outcome::when(matches!(told.start, Start::Refused(_)), rows.start.text),
            Outcome::when(
                told.stay == Some(true) && told.shortcut == Shortcut::Taken,
                rows.stay.text,
            ),
        ]
    }

    /// What came of a click in Settings since the last frame.
    fn news_of_settings(&mut self) -> Option<String> {
        if self.page != Page::Settings {
            self.news.outcomes = None;
            return None;
        }
        let now = self.outcomes();
        // What stands there when the page opens is found, not told.
        let before = self.news.outcomes.replace(now.clone())?;
        let news: Vec<&str> = now
            .iter()
            .zip(&before)
            .filter_map(|(now, before)| now.news(before))
            .collect();
        (!news.is_empty()).then(|| news.join(" "))
    }

    /// Tells the screen reader these words. The same words twice would not be told again, so the
    /// second time a space that nobody hears follows them.
    pub(super) fn say(&mut self, words: String) {
        self.aloud = if self.aloud == words {
            format!("{words}\u{a0}").into()
        } else {
            words.into()
        };
    }
}

//! What the tables of the pages are for a screen reader (`system.md` 15), the same way for all of
//! them: a grid, its heads as the first row, then the rows with their cells.
//!
//! The library counts the level of a row and its place from 0, and Windows adds the one back. A
//! [`Place`] counts from 1, as people do, so the difference is here and nowhere else.

use super::MainView;
use crate::{processes::Place, spoken};
use gpui_kit::{
    Div, ElementId, Role, SharedString, Stateful, StatefulInteractiveElement as _, Window,
};
use std::{fmt::Debug, sync::Arc, time::Duration};
use tasklumen_core::model::{Mono, Speed};
use tasklumen_i18n::{Texts, Value};

/// What the reader hears of the row with the focus changes at most this often, because a reader can
/// say it again each time (`system.md` 15).
const QUIET: Duration = Duration::from_secs(5);

/// Makes words for a screen reader, and none while no reader listens.
#[derive(Clone)]
pub(super) struct Ear(Option<Arc<Texts>>);

impl Ear {
    pub(super) fn say(&self, words: impl FnOnce(&Texts) -> String) -> String {
        self.0.as_deref().map(words).unwrap_or_default()
    }

    pub(super) fn listens(&self) -> bool {
        self.0.is_some()
    }
}

/// Words with numbers that the reader has now.
pub(super) struct Said {
    /// What they are about.
    of: String,
    words: String,
    at: Mono,
}

/// What a row says besides its name.
pub(super) struct Line {
    /// From 0, without the heads.
    pub(super) at: usize,
    pub(super) place: Place,
    /// `None`: the rows of this table cannot be selected.
    pub(super) selected: Option<bool>,
    /// `None`: it does not open.
    pub(super) open: Option<bool>,
    pub(super) more: Option<String>,
}

/// The place of a row in a table in which all rows stand beside each other.
pub(super) fn flat(at: usize, of: usize) -> Place {
    Place {
        level: 1,
        at: at + 1,
        of,
    }
}

/// The id of a row that can move, because new numbers sort the table again: made from what the row
/// is, not from its place. The reader follows the selected row by its id, so it stays on the row and
/// does not say it again. No two rows may have the same one.
pub(super) fn row_id(what: impl Debug) -> ElementId {
    ElementId::Name(format!("{what:?}").into())
}

/// "Processor 12 percent", for a row that says all its values. A dash says itself what it is.
pub(super) fn named(column: &str, words: String, dash: bool) -> String {
    if dash {
        words
    } else {
        format!("{column} {words}")
    }
}

pub(super) trait Reads: Sized {
    /// A table in which all rows stand beside each other. `rows` is without the heads.
    fn a11y_grid(self, name: String, rows: usize, columns: usize) -> Self;
    /// A table in which rows open.
    fn a11y_tree_grid(self, name: String, rows: usize, columns: usize) -> Self;
    /// Some rows of a grid, under a title of their own.
    fn a11y_group(self, title: String, rows: usize) -> Self;
    /// The row of the heads.
    fn a11y_heads(self) -> Self;
    /// `more`: see [`MainView::head_words`].
    fn a11y_head(self, name: String, more: Option<String>) -> Self;
    fn a11y_line(self, name: String, line: Line) -> Self;
    /// The cell with the name of its row.
    fn a11y_name(self, name: String) -> Self;
    fn a11y_cell(self, words: String) -> Self;
    /// What has the keyboard for the rows. A reader follows the keyboard only into something with a
    /// role. There it says the selected row, and `name` while none is selected or the selected one is
    /// not drawn, because it was scrolled or sorted out of sight.
    fn a11y_rows(self, name: String) -> Self;
    /// The title of the page.
    fn a11y_title(self, words: impl Into<SharedString>) -> Self;
    /// Words that stand by themselves, such as why there are no rows.
    fn a11y_words(self, words: impl Into<SharedString>) -> Self;
}

impl Reads for Stateful<Div> {
    fn a11y_grid(self, name: String, rows: usize, columns: usize) -> Self {
        self.role(Role::Grid)
            .aria_label(name)
            .aria_row_count(rows + 1)
            .aria_column_count(columns)
            // Windows takes the size of a set from what contains it.
            .aria_size_of_set(rows)
    }

    fn a11y_tree_grid(self, name: String, rows: usize, columns: usize) -> Self {
        self.role(Role::TreeGrid)
            .aria_label(name)
            .aria_row_count(rows + 1)
            .aria_column_count(columns)
    }

    fn a11y_group(self, title: String, rows: usize) -> Self {
        self.role(Role::RowGroup)
            .aria_label(title)
            .aria_size_of_set(rows)
    }

    fn a11y_heads(self) -> Self {
        self.role(Role::Row).aria_row_index(0)
    }

    fn a11y_head(self, name: String, more: Option<String>) -> Self {
        let head = self.role(Role::ColumnHeader).aria_label(name);
        match more {
            Some(more) => head.aria_description(more),
            None => head,
        }
    }

    fn a11y_line(self, name: String, line: Line) -> Self {
        let mut row = self
            .role(Role::Row)
            .aria_label(name)
            .aria_row_index(line.at + 1)
            .aria_level(line.place.level - 1)
            .aria_position_in_set(line.place.at - 1)
            .aria_size_of_set(line.place.of);
        if let Some(selected) = line.selected {
            row = row.aria_selected(selected);
            if selected {
                // The table keeps the keyboard, and the reader follows the selected row.
                row = row.aria_active_descendant();
            }
        }
        if let Some(open) = line.open {
            row = row.aria_expanded(open);
        }
        match line.more {
            Some(more) => row.aria_description(more),
            None => row,
        }
    }

    fn a11y_name(self, name: String) -> Self {
        self.role(Role::RowHeader).aria_label(name)
    }

    fn a11y_cell(self, words: String) -> Self {
        self.role(Role::Cell).aria_label(words)
    }

    fn a11y_rows(self, name: String) -> Self {
        self.role(Role::Group).aria_label(name)
    }

    fn a11y_title(self, words: impl Into<SharedString>) -> Self {
        // The first level: AccessKit counts from 0 and adds the 1 for Windows.
        self.role(Role::Heading).aria_level(0).aria_label(words)
    }

    fn a11y_words(self, words: impl Into<SharedString>) -> Self {
        // The name of a label is its value.
        self.role(Role::Label).aria_value(words)
    }
}

impl MainView {
    pub(super) fn ear(&self, window: &Window) -> Ear {
        Ear(window.is_a11y_active().then(|| self.texts.clone()))
    }

    /// Words with numbers at one place of the page, where the keyboard can be. Words about
    /// something else are new at once; about the same, they change at most every 5 seconds by the
    /// clock of the snapshots. That clock stands still while the numbers are paused. Then only what
    /// the user does or asked for brings other words, and they are new at once.
    fn hold(&self, place: &str, of: String, words: String) -> String {
        let Some(now) = self.latest().map(|snapshot| snapshot.at) else {
            return words;
        };
        let paused = self.speed() == Speed::Paused;
        let mut heard = self.heard.borrow_mut();
        if let Some(last) = heard.get(place)
            && last.of == of
            && (last.words == words || (!paused && now.since(last.at) < QUIET))
        {
            return last.words.clone();
        }
        let said = Said {
            of,
            words: words.clone(),
            at: now,
        };
        heard.insert(place.to_owned(), said);
        words
    }

    /// What the selected row says after its name: what stands beside the name, then its values.
    pub(super) fn row_words(
        &self,
        ear: &Ear,
        row: String,
        parts: impl IntoIterator<Item = String>,
    ) -> Option<String> {
        let words = spoken::all(ear.0.as_deref()?, parts)?;
        Some(self.hold("row", format!("{:?} {row}", self.page), words))
    }

    /// What the head of a column says after its name: that the table is sorted by it, and its
    /// total, as it is written or already in words. `sorted` is the text for the order.
    pub(super) fn head_words(
        &self,
        ear: &Ear,
        name: &str,
        total: Option<&str>,
        sorted: Option<&'static str>,
    ) -> Option<String> {
        let texts = ear.0.as_deref()?;
        let column = Value::Text(name.to_owned());
        let sorted_words = sorted.and_then(|id| texts.text(id, &[("column", column)]));
        // A bare dash is only for the eye: each cell under it says why. Where the cells can have
        // values, the total comes in words.
        let total = total.filter(|total| *total != crate::now::MISSING);
        let total = total.map(|total| spoken::aloud(texts, total));
        let words = spoken::all(texts, sorted_words.into_iter().chain(total))?;
        let place = format!("head {name}");
        let of = format!("{:?} {sorted:?} {}", self.page, self.table.filter);
        Some(self.hold(&place, of, words))
    }
}

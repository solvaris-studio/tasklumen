//! What the page Startup apps shows (`system-pages.md` 2.2): the apps that start with Windows, then
//! those that do not. The list is asked for when the page opens, so a row moves to the other group
//! only when the page is opened again, also one that was switched here.

use std::{collections::BTreeMap, sync::Arc};
use tasklumen_core::model::{
    Answer, Found, Impact, Refused, RequestId, Sig, StartupItem, StartupSource,
};
use tasklumen_i18n::{Texts, Value};

use crate::{Missing, admin::by_service, details::Cell};

/// The question for the list, and what came back.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Asked {
    /// Still open: more can come.
    pub(crate) id: Option<RequestId>,
    pub(crate) items: Option<Result<Vec<StartupItem>, Refused>>,
    /// The selected row, by [`key`].
    pub(crate) selected: Option<Arc<str>>,
    /// What was switched since the page opened, by [`key`].
    pub(crate) switched: BTreeMap<Arc<str>, Switched>,
    /// Why the last switch did not work.
    pub(crate) note: Option<String>,
    /// Why this copy cannot ask the service, as far as known.
    pub(crate) admin: Option<Missing>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Switched {
    /// The group that its row stays in.
    started: bool,
    on: bool,
}

impl Asked {
    /// Keeps what an answer holds. Every answer has all that is known so far.
    pub(crate) fn take(&mut self, answer: Answer) {
        if answer.done {
            self.id = None;
        }
        self.items = Some(answer.result.map(|found| match found {
            Found::Startup(items) => items,
            _ => Vec::new(),
        }));
    }

    /// The page opens again: what was switched goes to its group.
    pub(crate) fn settle(&mut self) {
        let switched = std::mem::take(&mut self.switched);
        self.note = None;
        if let Some(Ok(items)) = &mut self.items {
            for item in items {
                if let Some(change) = switched.get(&key(item)) {
                    item.enabled = Sig::Value(change.on);
                }
            }
        }
    }

    /// Whether it starts with Windows now. `None`: Windows did not say.
    pub(crate) fn is_on(&self, item: &StartupItem) -> Option<bool> {
        let change = self.switched.get(&key(item));
        change.map_or(item.enabled.value().copied(), |change| Some(change.on))
    }

    /// The entry with this key and what a click on its switch asks for, if it can be switched.
    pub(crate) fn turn(&self, wanted: &str) -> Option<(&StartupItem, bool)> {
        let items = self.items.as_ref()?.as_ref().ok()?;
        let item = items.iter().find(|item| *key(item) == *wanted)?;
        if locked(item, self.admin).is_some() {
            return None;
        }
        Some((item, !self.is_on(item)?))
    }

    /// Why the switch of the entry with this key cannot be used.
    pub(crate) fn why_locked(&self, wanted: &str, texts: &Texts) -> Option<String> {
        let items = self.items.as_ref()?.as_ref().ok()?;
        let item = items.iter().find(|item| *key(item) == *wanted)?;
        locked(item, self.admin).map(|why| text(texts, why))
    }

    /// Windows has switched it.
    pub(crate) fn has_switched(&mut self, key: Arc<str>, on: bool) {
        self.note = None;
        let change = self
            .switched
            .entry(key)
            .or_insert(Switched { started: !on, on });
        change.on = on;
    }
}

/// Why the switch of this entry cannot be used, by its text. The service of Tasklumen switches the
/// apps of every user, if this copy can ask it.
fn locked(item: &StartupItem, admin: Option<Missing>) -> Option<&'static str> {
    let unknown = item.enabled.value().is_none();
    match item.source {
        StartupSource::Package => Some("startup-in-settings"),
        StartupSource::ScheduledTask => Some("startup-is-task"),
        source if by_service(source) => match admin {
            Some(Missing::NotInstalled) => Some("admin-missing-installed"),
            Some(Missing::NotThisCopy) => Some("admin-missing-copy"),
            None if unknown => Some("startup-unknown"),
            None => None,
        },
        _ if item.needs_admin || !item.source.is_of_the_user() => Some("startup-admin"),
        _ if unknown => Some("startup-unknown"),
        _ => None,
    }
}

/// What a row is, wherever it stands. Two entries can have the same name and the same command, such
/// as two startup tasks of one app, never the same [`StartupItem::entry`] from the same place.
pub(crate) fn key(item: &StartupItem) -> Arc<str> {
    format!("{:?}\u{1f}{}", item.source, item.entry).into()
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Row {
    pub(crate) key: Arc<str>,
    pub(crate) name: String,
    /// What an entry is that is no file of the Startup folder or the registry.
    pub(crate) kind: Option<String>,
    pub(crate) impact: Cell,
    pub(crate) publisher: Cell,
    /// `None`: Windows did not say.
    pub(crate) on: Option<bool>,
    /// Why its switch cannot be used here.
    pub(crate) locked: Option<String>,
    /// The service of Tasklumen switches it, for an administrator.
    pub(crate) by_service: bool,
    pub(crate) selected: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Group {
    pub(crate) title: String,
    pub(crate) rows: Vec<Row>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Page {
    /// Asked, nothing came yet.
    Reading(String),
    Failed(String),
    /// No app starts by itself, and none is switched off.
    Nothing(String),
    Table {
        title: String,
        /// "9 entries".
        count: String,
        groups: Vec<Group>,
    },
}

fn text(texts: &Texts, id: &str) -> String {
    texts.text(id, &[]).unwrap_or_else(|| id.to_owned())
}

fn missing(texts: &Texts, head: &str, why: tasklumen_core::model::Why) -> Cell {
    Cell::missing(format!(
        "{} {}",
        text(texts, head),
        crate::performance::why(texts, why)
    ))
}

/// The highest first; one that was not measured last.
fn weight(item: &StartupItem) -> u8 {
    match item.impact {
        Sig::Value(Impact::High) => 0,
        Sig::Value(Impact::Medium) => 1,
        Sig::Value(Impact::Low) => 2,
        Sig::Unavailable(_) => 3,
    }
}

fn row(asked: &Asked, item: &StartupItem, texts: &Texts) -> Row {
    let key = key(item);
    Row {
        selected: asked.selected.as_ref() == Some(&key),
        key,
        name: texts.name(&item.name).into_owned(),
        kind: match item.source {
            StartupSource::ScheduledTask => Some(text(texts, "startup-task")),
            StartupSource::Package => Some(text(texts, "startup-package")),
            _ => None,
        },
        impact: match item.impact {
            Sig::Value(impact) => Cell::value(
                text(
                    texts,
                    match impact {
                        Impact::High => "startup-high",
                        Impact::Medium => "startup-medium",
                        Impact::Low => "startup-low",
                    },
                ),
                false,
            ),
            Sig::Unavailable(why) => missing(texts, "startup-no-impact", why),
        },
        publisher: match &item.publisher {
            Sig::Value(publisher) => Cell::value(texts.name(publisher).into_owned(), false),
            Sig::Unavailable(why) => Cell::unread(
                format!(
                    "{} {}",
                    text(texts, "startup-no-publisher"),
                    crate::performance::why(texts, *why)
                ),
                *why,
            ),
        },
        on: asked.is_on(item),
        locked: locked(item, asked.admin).map(|why| text(texts, why)),
        by_service: by_service(item.source),
    }
}

pub(crate) fn page(asked: &Asked, texts: &Texts) -> Page {
    let items = match &asked.items {
        None => return Page::Reading(text(texts, "startup-reading")),
        Some(Err(_)) => return Page::Failed(text(texts, "startup-failed")),
        Some(Ok(items)) => items,
    };
    if items.is_empty() {
        return Page::Nothing(text(texts, "startup-nothing"));
    }
    let mut sorted: Vec<&StartupItem> = items.iter().collect();
    sorted.sort_by_cached_key(|item| (weight(item), item.name.to_lowercase()));
    let starting = items.iter().filter(|item| asked.is_on(item) != Some(false));
    let starting = starting.count();
    let (on, off): (Vec<&StartupItem>, Vec<&StartupItem>) =
        sorted
            .into_iter()
            .partition(|item| match asked.switched.get(&key(item)) {
                Some(change) => change.started,
                None => item.enabled.value() != Some(&false),
            });
    let groups = [("startup-on", on), ("startup-off", off)]
        .into_iter()
        .filter(|(_, items)| !items.is_empty())
        .map(|(title, items)| Group {
            title: text(texts, title),
            rows: items
                .into_iter()
                .map(|item| row(asked, item, texts))
                .collect(),
        })
        .collect();
    let title = texts
        .text(
            "startup-title",
            &[("count", Value::Number(starting as f64))],
        )
        .unwrap_or_default();
    let count = texts
        .text(
            "startup-count",
            &[("count", Value::Number(items.len() as f64))],
        )
        .unwrap_or_default();
    Page::Table {
        title,
        count,
        groups,
    }
}

/// The rows in the order on the screen.
pub(crate) fn keys(asked: &Asked, texts: &Texts) -> Vec<Arc<str>> {
    match page(asked, texts) {
        Page::Table { groups, .. } => groups
            .into_iter()
            .flat_map(|group| group.rows.into_iter().map(|row| row.key))
            .collect(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests;

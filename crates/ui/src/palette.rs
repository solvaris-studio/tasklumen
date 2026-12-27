//! The command palette (`system-pages.md` 2.7): what Ctrl+K offers for what was typed. It ends
//! nothing itself: "End …" opens the same question as the menu of a row.

use crate::{
    find::{Meaning, last_part, meaning},
    processes::{self, Measure},
};
use std::{ops::Range, sync::Arc};
use tasklumen_core::model::{GroupId, Page, PerfView, RowRef, Section, Sig, Snapshot};
use tasklumen_i18n::{Texts, Value};

/// What an entry does when it is carried out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Does {
    /// Looks for who uses this path or this port, as it was typed.
    Find(String),
    /// Shows the app on Processes, selected.
    Show(GroupId),
    /// Asks the app to close its windows.
    AskToClose(GroupId),
    /// Opens the question before the app ends.
    End(GroupId),
    /// Opens the folder of its program.
    File(GroupId),
    Page(Page),
    Command(Command),
    /// Shows the service on Services, selected, by the name Windows uses.
    Service(Arc<str>),
}

impl Does {
    /// The app it belongs to.
    fn group(&self) -> Option<GroupId> {
        match self {
            Self::Show(id) | Self::AskToClose(id) | Self::End(id) | Self::File(id) => Some(*id),
            _ => None,
        }
    }
}

/// The commands that belong to no app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Command {
    PauseHour,
    PauseTomorrow,
    SaveCopy,
    /// Measures now, like F5.
    Measure,
    /// The numbers stand still.
    Pause,
    GoOn,
    /// Everything that is measured in the next minute, for a file.
    Record,
}

const COMMANDS: [(Command, &str); 3] = [
    (Command::PauseHour, "palette-pause-hour"),
    (Command::PauseTomorrow, "palette-pause-tomorrow"),
    (Command::SaveCopy, "palette-save-copy"),
];

/// The pages, in the order of the list, with Look back behind Now, Find behind Processes and
/// Settings last.
const PAGES: [(Page, &str); 11] = [
    (Page::Now, "nav-now"),
    (Page::LookBack, "look-open"),
    (Page::Processes, "nav-processes"),
    (Page::Ports, "nav-find"),
    (Page::Performance(PerfView::Cpu), "nav-performance"),
    (Page::AppHistory, "nav-history"),
    (Page::Startup, "nav-startup"),
    (Page::Users, "nav-users"),
    (Page::Details, "nav-details"),
    (Page::Services, "nav-services"),
    (Page::Settings, "nav-settings"),
];

/// What kind of thing an entry is, for its icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Find,
    App,
    Ask,
    End,
    File,
    Page,
    Command,
    Service,
}

/// The headings of the list, over the first entry of each part (`pages/html/palette.js`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Heading {
    Find,
    Apps,
    /// What can be done to the first app.
    Commands,
    Pages,
    /// The commands of the history.
    History,
    /// How often the numbers change.
    Numbers,
    Services,
    /// Carried out before, when nothing is typed.
    Last,
}

impl Heading {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Find => "palette-find",
            Self::Apps => "palette-apps",
            Self::Commands => "palette-commands",
            Self::Pages => "palette-pages",
            Self::History => "palette-history",
            Self::Numbers => "palette-numbers",
            Self::Services => "palette-services",
            Self::Last => "palette-last",
        }
    }
}

/// One line of the list.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Entry {
    pub(crate) does: Does,
    pub(crate) kind: Kind,
    pub(crate) heading: Heading,
    pub(crate) words: String,
    /// Where what was typed is in the words, in bytes.
    pub(crate) typed: Option<Range<usize>>,
    /// A fact at the end: the memory and the processes of an app, the state of a service, or
    /// "Ended".
    pub(crate) fact: Option<String>,
    /// Off: its app ended while the palette was open.
    pub(crate) on: bool,
}

/// The palette while it is open.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Open {
    /// What was typed.
    pub(crate) query: String,
    /// Where the chosen entry was when it was chosen, as a place in the list.
    pub(crate) chosen: usize,
    /// What Enter carries out. The list changes by itself, for example when an app ends, and then
    /// something else stands in that place.
    pub(crate) does: Option<Does>,
    /// The apps listed for what was typed, with their commands, so that an app that ends stays in
    /// its place, with "Ended".
    pub(crate) apps: Vec<Entry>,
}

/// What decides which commands are offered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct State {
    /// A history is kept.
    pub(crate) history: bool,
    /// The numbers stand still.
    pub(crate) paused: bool,
    /// One minute is recorded, or waits to be saved.
    pub(crate) records: bool,
}

/// How many entries are shown before the list scrolls.
pub(crate) const SHOWN: usize = 8;
/// How many carried out commands are offered when nothing is typed.
pub(crate) const LAST: usize = 2;
/// At most this many apps are listed, so that pages and services are not far below them.
const APPS: usize = 5;
/// At most this many services.
const SERVICES: usize = 6;

impl Open {
    /// The place of the chosen entry now. `None`: it has gone or cannot be carried out any more, and
    /// Enter does nothing until another one is chosen.
    pub(crate) fn place(&self, list: &[Entry]) -> Option<usize> {
        let does = self.does.as_ref()?;
        list.iter()
            .position(|entry| entry.on && entry.does == *does)
    }

    /// Chooses the first entry that can be carried out.
    pub(crate) fn choose_first(&mut self, list: &[Entry]) {
        self.choose(list, step(list, 0, 0));
    }

    /// Moves on from the chosen entry. If it has gone, down leads to the one in its place.
    pub(crate) fn choose_next(&mut self, list: &[Entry], by: isize) {
        let next = match self.place(list) {
            Some(at) => step(list, at, by),
            None => step(list, self.chosen, by.min(0)),
        };
        self.choose(list, next);
    }

    fn choose(&mut self, list: &[Entry], at: usize) {
        self.chosen = at;
        let entry = list.get(at).filter(|entry| entry.on);
        self.does = entry.map(|entry| entry.does.clone());
    }

    /// What was typed changed: the apps are found again. Then the first entry is to be chosen.
    pub(crate) fn typed(&mut self, query: &str, snapshot: Option<&Snapshot>, texts: &Texts) {
        self.query = query.to_owned();
        self.apps = apps(query, snapshot, texts);
        self.chosen = 0;
        self.does = None;
    }
}

/// The list for what was typed (`system-pages.md` 2.7). Nothing typed: the last commands, then the
/// pages. Something typed: Find for a path or a number, then apps, the commands of the first, then
/// pages, the commands of the history and of the numbers, and services. The first entry never ends
/// anything.
pub(crate) fn entries(
    open: &Open,
    snapshot: Option<&Snapshot>,
    last: &[Does],
    now: State,
    texts: &Texts,
) -> Vec<Entry> {
    let query = open.query.trim();
    if query.is_empty() {
        let mut list: Vec<Entry> = last
            .iter()
            .take(LAST)
            .filter_map(|does| again(does, snapshot, now, texts))
            .collect();
        for entry in pages("", texts) {
            if !list.iter().any(|known| known.does == entry.does) {
                list.push(entry);
            }
        }
        return list;
    }
    let mut list: Vec<Entry> = find(query, texts).into_iter().collect();
    list.extend(still(&open.apps, snapshot, texts));
    list.extend(pages(query, texts));
    list.extend(commands(query, now, texts));
    list.extend(services(query, snapshot, texts));
    list
}

/// Who uses the path or the port that was typed.
fn find(query: &str, texts: &Texts) -> Option<Entry> {
    let (key, port, fact) = match meaning(query) {
        Meaning::Port(port) => ("palette-find-port", port.to_string(), None),
        Meaning::Path(path) => {
            let fact = texts.name(last_part(&path)).into_owned();
            ("palette-find-path", String::new(), Some(fact))
        }
        Meaning::Nothing | Meaning::Neither => return None,
    };
    Some(Entry {
        does: Does::Find(query.to_owned()),
        kind: Kind::Find,
        heading: Heading::Find,
        words: texts.text(key, &[("port", Value::Text(port))])?,
        typed: None,
        fact,
        on: true,
    })
}

/// The apps whose names hold what was typed: those whose names start with it first, then the apps
/// with a window, then those in the background, then the parts of Windows, each by name. The
/// first brings its commands with it, after the apps.
fn apps(query: &str, snapshot: Option<&Snapshot>, texts: &Texts) -> Vec<Entry> {
    let query = query.trim();
    let Some(groups) = snapshot.and_then(|snapshot| snapshot.apps.data.value()) else {
        return Vec::new();
    };
    if query.is_empty() {
        return Vec::new();
    }
    let rank = |section: Section| match section {
        Section::App => 0,
        Section::Background => 1,
        Section::Windows => 2,
    };
    let mut found: Vec<(bool, u8, String, u32)> = groups
        .iter()
        .filter_map(|group| {
            let at = processes::find_in_title(&group.title, query, texts)?;
            Some((
                at.is_none_or(|at| at.start != 0),
                rank(group.section),
                texts.title(&group.title).to_lowercase(),
                group.id.0,
            ))
        })
        .collect();
    found.sort();
    let ids: Vec<GroupId> = found
        .into_iter()
        .map(|(_, _, _, id)| GroupId(id))
        .take(APPS)
        .collect();
    let mut list: Vec<Entry> = ids
        .iter()
        .filter_map(|id| show(*id, query, snapshot, texts))
        .collect();
    if let Some(first) = ids.first() {
        list.extend(commands_of(*first, query, snapshot, texts));
    }
    list
}

/// The app itself: Enter shows it on Processes. It comes before its commands, so that Enter never
/// ends it.
fn show(id: GroupId, query: &str, snapshot: Option<&Snapshot>, texts: &Texts) -> Option<Entry> {
    let group = snapshot?.apps.data.value()?.group(id)?;
    let words = texts.title(&group.title);
    Some(Entry {
        does: Does::Show(id),
        kind: Kind::App,
        heading: Heading::Apps,
        typed: processes::find(&words, query),
        words,
        fact: about(id, snapshot, texts),
        on: true,
    })
}

/// What can be done to an app, as the menu of its row offers it.
fn commands_of(id: GroupId, query: &str, snapshot: Option<&Snapshot>, texts: &Texts) -> Vec<Entry> {
    // Nothing here ends what an app started, so it does not matter which process is Tasklumen.
    let Some(offer) = processes::offer(snapshot, RowRef::App(id), None, texts) else {
        return Vec::new();
    };
    let app = [("app", Value::Text(offer.target.name.clone()))];
    let entry = |does: Does, kind: Kind, key: &str| {
        let words = texts.text(key, &app).unwrap_or_default();
        Entry {
            typed: processes::find(&words, query),
            does,
            kind,
            heading: Heading::Commands,
            words,
            fact: None,
            on: true,
        }
    };
    let mut list = Vec::new();
    if offer.target.closable {
        list.push(entry(Does::AskToClose(id), Kind::Ask, "palette-ask-close"));
    }
    // A part of Windows is not offered to end it.
    if !offer.target.windows {
        list.push(entry(Does::End(id), Kind::End, "palette-end"));
    }
    if offer.file.is_some() {
        list.push(entry(Does::File(id), Kind::File, "palette-file"));
    }
    list
}

/// The memory of an app and how many processes it has: "1.20 GB, 3 processes". Apps with the same
/// name are told apart by it.
fn about(id: GroupId, snapshot: Option<&Snapshot>, texts: &Texts) -> Option<String> {
    let group = snapshot?.apps.data.value()?.group(id)?;
    let count = [("count", Value::Number(group.members.len() as f64))];
    let processes = texts.text("processes-count", &count)?;
    Some(match Measure::Memory.of_group(group).0 {
        Sig::Value(memory) => format!(
            "{}, {processes}",
            Measure::Memory.text(memory, texts.units())
        ),
        _ => processes,
    })
}

/// The apps as they were listed, with their facts of now: one that ended stays, off, with "Ended".
fn still(listed: &[Entry], snapshot: Option<&Snapshot>, texts: &Texts) -> Vec<Entry> {
    let alive = |id: GroupId| {
        snapshot
            .and_then(|snapshot| snapshot.apps.data.value())
            .is_some_and(|groups| groups.group(id).is_some())
    };
    let ended = texts.text("palette-ended", &[]);
    listed
        .iter()
        .map(|entry| {
            let Some(id) = entry.does.group() else {
                return entry.clone();
            };
            if alive(id) {
                Entry {
                    fact: if entry.kind == Kind::App {
                        about(id, snapshot, texts)
                    } else {
                        None
                    },
                    ..entry.clone()
                }
            } else {
                Entry {
                    fact: (entry.kind == Kind::App).then(|| ended.clone()).flatten(),
                    on: false,
                    ..entry.clone()
                }
            }
        })
        .collect()
}

fn pages(query: &str, texts: &Texts) -> Vec<Entry> {
    PAGES
        .iter()
        .filter_map(|(page, key)| {
            let words = texts.text(key, &[])?;
            let typed = processes::find(&words, query);
            (query.is_empty() || typed.is_some()).then_some(Entry {
                does: Does::Page(*page),
                kind: Kind::Page,
                heading: Heading::Pages,
                words,
                typed,
                fact: None,
                on: true,
            })
        })
        .collect()
}

/// The commands of the history, while it is kept, and those of the numbers.
fn commands(query: &str, now: State, texts: &Texts) -> Vec<Entry> {
    let of_history = COMMANDS.iter().filter(|_| now.history);
    let of_history = of_history.map(|(command, key)| (*command, *key, Heading::History, None));
    let pause = if now.paused {
        (Command::GoOn, "palette-go-on")
    } else {
        (Command::Pause, "palette-pause")
    };
    let record = (Command::Record, "action-record", None);
    let of_numbers = [
        Some((Command::Measure, "palette-measure", Some("F5"))),
        Some((pause.0, pause.1, None)),
        (!now.records).then_some(record),
    ];
    let of_numbers = of_numbers.into_iter().flatten();
    of_history
        .chain(of_numbers.map(|(command, key, fact)| (command, key, Heading::Numbers, fact)))
        .filter_map(|(command, key, heading, fact)| {
            let words = texts.text(key, &[])?;
            let typed = processes::find(&words, query);
            (query.is_empty() || typed.is_some()).then_some(Entry {
                does: Does::Command(command),
                kind: Kind::Command,
                heading,
                words,
                typed,
                fact: fact.map(str::to_owned),
                on: true,
            })
        })
        .collect()
}

/// The services whose names hold what was typed, by the name for people or the one Windows uses.
fn services(query: &str, snapshot: Option<&Snapshot>, texts: &Texts) -> Vec<Entry> {
    let Some(rows) = snapshot.and_then(|snapshot| snapshot.services.data.value()) else {
        return Vec::new();
    };
    rows.iter()
        .filter_map(|row| {
            let typed = processes::find_in_name(&row.display_name, query, texts);
            let found = typed.is_some() || processes::find(&row.name, query).is_some();
            let words = || texts.name(&row.display_name).into_owned();
            found.then(|| (row, words(), typed.flatten()))
        })
        .take(SERVICES)
        .map(|(row, words, typed)| Entry {
            does: Does::Service(row.name.clone()),
            kind: Kind::Service,
            heading: Heading::Services,
            words,
            typed,
            fact: Some(crate::services::state(texts, row.state)),
            on: true,
        })
        .collect()
}

/// A command carried out before, as it is now; `None` if it cannot be offered any more.
fn again(does: &Does, snapshot: Option<&Snapshot>, now: State, texts: &Texts) -> Option<Entry> {
    let mut entry = match does {
        Does::Page(_) => pages("", texts)
            .into_iter()
            .find(|entry| entry.does == *does),
        Does::Command(_) => commands("", now, texts)
            .into_iter()
            .find(|entry| entry.does == *does),
        Does::Service(name) => snapshot
            .and_then(|snapshot| snapshot.services.data.value())
            .and_then(|rows| rows.iter().find(|row| row.name == *name))
            .map(|row| Entry {
                does: does.clone(),
                kind: Kind::Service,
                heading: Heading::Last,
                words: texts.name(&row.display_name).into_owned(),
                typed: None,
                fact: Some(crate::services::state(texts, row.state)),
                on: true,
            }),
        Does::Show(id) => show(*id, "", snapshot, texts),
        _ => {
            let id = does.group()?;
            commands_of(id, "", snapshot, texts)
                .into_iter()
                .find(|entry| entry.does == *does)
        }
    }?;
    entry.typed = None;
    entry.heading = Heading::Last;
    Some(entry)
}

/// Whether a carried out entry is offered again when nothing is typed: never one that ends
/// something, because the first entry must not, and never what somebody looked for.
pub(crate) fn remembered(does: &Does) -> bool {
    !matches!(does, Does::End(_) | Does::Find(_))
}

/// The entry after `from` that can be carried out, `by` steps on, without going around.
pub(crate) fn step(list: &[Entry], from: usize, by: isize) -> usize {
    let usable: Vec<usize> = list
        .iter()
        .enumerate()
        .filter(|(_, entry)| entry.on)
        .map(|(at, _)| at)
        .collect();
    let Some(last) = usable.len().checked_sub(1) else {
        return from;
    };
    let now = usable.iter().position(|at| *at >= from).unwrap_or(last);
    usable[now.saturating_add_signed(by).min(last)]
}

/// The place of an entry among the children of the list, which has a heading over the first entry
/// of each part.
pub(crate) fn place(list: &[Entry], at: usize) -> usize {
    let headings = (0..=at.min(list.len().saturating_sub(1)))
        .filter(|at| *at == 0 || list[*at].heading != list[*at - 1].heading)
        .count();
    at + headings
}

#[cfg(test)]
mod tests;

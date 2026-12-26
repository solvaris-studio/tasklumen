//! What the page Find shows (`system-pages.md` 2.6): which app keeps a file or a folder open, and
//! which app uses a port. Nothing is looked for while somebody types, and nothing is kept of it.

use crate::{details, now::MISSING};
use std::{
    collections::{HashMap, HashSet},
    net::SocketAddr,
    sync::Arc,
};
use tasklumen_core::{
    model::{
        Answer, AppGroup, Found, GroupId, Lockers, Mono, PortRow, ProcId, Proto, Refused,
        RequestId, Sig, Snapshot, TcpState, Title, Why,
    },
    rules::{Arg, ArgName, Args},
    shown,
};
use tasklumen_i18n::{Sentence, Texts, Value};

/// What was typed into the field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Meaning {
    Nothing,
    Port(u16),
    /// A path on a drive or on another computer. Only the engine knows whether it exists.
    Path(String),
    Neither,
}

/// Only digits are a port, and a drive or `\\` begins a path.
pub(crate) fn meaning(typed: &str) -> Meaning {
    let typed = typed.trim();
    // "Copy as path" in Explorer puts quotes around it.
    let typed = typed
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .unwrap_or(typed)
        .trim();
    if typed.is_empty() {
        return Meaning::Nothing;
    }
    if typed.bytes().all(|letter| letter.is_ascii_digit()) {
        return match typed.parse() {
            Ok(port) if port > 0 => Meaning::Port(port),
            _ => Meaning::Neither,
        };
    }
    let path = typed.replace('/', r"\");
    match path.as_bytes() {
        [letter, b':'] if letter.is_ascii_alphabetic() => Meaning::Path(format!(r"{path}\")),
        [letter, b':', b'\\', ..] if letter.is_ascii_alphabetic() => Meaning::Path(path),
        [b'\\', b'\\', ..] => Meaning::Path(path),
        _ => Meaning::Neither,
    }
}

/// The last part of a path, as people name the file.
pub(crate) fn last_part(path: &str) -> &str {
    let path = path.trim_end_matches('\\');
    path.rsplit('\\').next().unwrap_or(path)
}

/// The search for a file or a folder.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Search {
    pub(crate) path: String,
    /// The user agreed to ask another computer, for this one search.
    pub(crate) network_ok: bool,
    /// `None`: nothing more comes.
    pub(crate) id: Option<RequestId>,
    /// The user stopped it.
    pub(crate) stopped: bool,
    pub(crate) result: Option<Result<Lockers, Refused>>,
    /// The list of processes that was there when the answer came.
    pub(crate) known: Option<Mono>,
}

impl Search {
    pub(crate) fn new(path: String, network_ok: bool, id: RequestId) -> Self {
        Self {
            path,
            network_ok,
            id: Some(id),
            stopped: false,
            result: None,
            known: None,
        }
    }

    /// Keeps an answer. Until the last one, each holds all that is known so far.
    pub(crate) fn take(&mut self, answer: Answer, snapshot: Option<&Snapshot>) {
        if answer.done {
            self.id = None;
        }
        self.known = snapshot.map(|snapshot| snapshot.procs.at);
        self.result = Some(match answer.result {
            Ok(Found::Lockers(lockers)) => Ok(lockers),
            Ok(_) => Err(Refused::NotAPath),
            Err(refused) => Err(refused),
        });
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum What {
    #[default]
    Nothing,
    /// This was typed, which is no path and no port.
    Neither(String),
    Port(u16),
    Path(Search),
}

/// A row, also when the list is read again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Key {
    File(ProcId),
    Port(Proto, SocketAddr, Option<SocketAddr>, u32),
}

/// What is looked for, and the row that is selected.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Asked {
    pub(crate) what: What,
    pub(crate) selected: Option<Key>,
    /// Nothing was selected yet: the first row will be, once.
    pub(crate) fresh: bool,
}

impl Asked {
    pub(crate) fn new(what: What) -> Self {
        Self {
            what,
            selected: None,
            fresh: true,
        }
    }

    /// Selects the first row as soon as the list is complete. Later the selection never moves to
    /// another app by itself, because "Ask to close" acts on it.
    pub(crate) fn settle(&mut self, shown: &Shown) {
        let first = shown
            .table
            .as_ref()
            .filter(|_| self.fresh && !shown.looking)
            .and_then(|table| table.rows.first());
        if let Some(first) = first {
            self.selected = Some(first.key);
            self.fresh = false;
        }
    }

    /// The processes in the list, for which the user has to be read.
    pub(crate) fn processes(&self) -> Vec<ProcId> {
        /// More rows than fit on a screen.
        const MOST: usize = 64;
        let What::Path(Search {
            result: Some(Ok(lockers)),
            ..
        }) = &self.what
        else {
            return Vec::new();
        };
        let mut seen = HashSet::new();
        let all = lockers.found.iter().map(|locker| locker.proc);
        all.filter(|id| seen.insert(*id)).take(MOST).collect()
    }
}

/// One cell: words, or a dash with its reason.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Cell {
    pub(crate) text: String,
    /// The whole text of something that may be cut, or why there is nothing.
    pub(crate) tip: Option<String>,
    pub(crate) missing: bool,
}

impl Cell {
    fn value(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            tip: None,
            missing: false,
        }
    }

    fn missing(why: String) -> Self {
        Self {
            text: MISSING.to_owned(),
            tip: Some(why),
            missing: true,
        }
    }

    /// For the screen reader: the words, or why there are none, but never a dash.
    pub(crate) fn heard(&self) -> String {
        let why = self.tip.as_ref().filter(|_| self.missing);
        why.unwrap_or(&self.text).clone()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Column {
    Uses,
    Sure,
    User,
    State,
    Protocol,
    Here,
    There,
    Pid,
}

impl Column {
    const FILE: [Self; 4] = [Self::Uses, Self::Sure, Self::User, Self::Pid];
    const PORT: [Self; 5] = [
        Self::State,
        Self::Protocol,
        Self::Here,
        Self::There,
        Self::Pid,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Uses => "find-uses",
            Self::Sure => "find-sure",
            Self::User => "details-user",
            Self::State => "services-state",
            Self::Protocol => "find-protocol",
            Self::Here => "find-here",
            Self::There => "find-there",
            Self::Pid => "details-pid",
        }
    }

    pub(crate) fn width(self) -> f32 {
        match self {
            Self::Uses => 240.,
            Self::Sure => 96.,
            Self::User => 110.,
            Self::State => 184.,
            Self::Protocol => 78.,
            Self::Here | Self::There => 164.,
            Self::Pid => 66.,
        }
    }

    /// The columns that fit in this width beside the app, the important ones first.
    pub(crate) fn fit(columns: &[Self], width: f32) -> Vec<Self> {
        /// What the app keeps.
        const APP: f32 = 170.;
        let rank = |column: &Self| match column {
            Self::Sure | Self::State => 0,
            Self::Here => 1,
            Self::Pid if columns.contains(&Self::Sure) => 1,
            Self::Uses | Self::There => 2,
            Self::User | Self::Pid => 3,
            Self::Protocol => 4,
        };
        let mut by_rank = columns.to_vec();
        by_rank.sort_by_key(rank);
        let mut room = width - APP;
        let mut kept = Vec::new();
        for column in by_rank {
            if column.width() > room {
                break;
            }
            room -= column.width();
            kept.push(column);
        }
        columns
            .iter()
            .copied()
            .filter(|column| kept.contains(column))
            .collect()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Row {
    pub(crate) key: Key,
    /// What the commands act on.
    pub(crate) proc: Option<ProcId>,
    pub(crate) name: Cell,
    /// The service, or which process of the app it is.
    pub(crate) detail: Option<String>,
    /// In the order of [`Table::columns`].
    pub(crate) cells: Vec<Cell>,
    pub(crate) selected: bool,
}

impl Row {
    /// For the screen reader, after the name of the app: which process it is, and the values with
    /// the names of their columns.
    pub(crate) fn heard(&self, columns: &[String], texts: &Texts) -> String {
        let cells = columns.iter().zip(&self.cells);
        let cells = cells.map(|(column, cell)| {
            if cell.missing {
                cell.heard()
            } else {
                format!("{column} {}", cell.text)
            }
        });
        let parts = self.detail.iter().cloned().chain(cells);
        parts
            .reduce(|before, next| texts.one_and_next(before, next))
            .unwrap_or_default()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Table {
    pub(crate) count: String,
    pub(crate) columns: &'static [Column],
    pub(crate) rows: Vec<Row>,
}

/// Words under the rows, or in their place.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Note {
    pub(crate) head: Option<String>,
    pub(crate) text: String,
}

impl Note {
    pub(crate) fn plain(&self) -> String {
        match &self.head {
            Some(head) => format!("{head} {}", self.text),
            None => self.text.clone(),
        }
    }
}

/// The page, ready to draw.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Shown {
    pub(crate) title: Sentence,
    /// Under the field: it is no path and no port.
    pub(crate) wrong: bool,
    /// Nothing is looked for: what can be typed.
    pub(crate) start: bool,
    /// More can come, and the search can be stopped.
    pub(crate) looking: bool,
    /// Nothing is known yet: the title only says what is looked for.
    pub(crate) waits: bool,
    pub(crate) table: Option<Table>,
    pub(crate) notes: Vec<Note>,
    /// The path leads to this computer, and nobody has asked it anything.
    pub(crate) server: Option<String>,
    pub(crate) again: bool,
    /// The path that "Open file location" shows.
    pub(crate) location: Option<String>,
}

impl Shown {
    /// The process of the selected row.
    pub(crate) fn chosen(&self) -> Option<ProcId> {
        let rows = &self.table.as_ref()?.rows;
        rows.iter().find(|row| row.selected)?.proc
    }
}

fn text(texts: &Texts, id: &str, args: &[(&str, Value)]) -> String {
    texts.text(id, args).unwrap_or_else(|| id.to_owned())
}

fn words(texts: &Texts, id: &str) -> String {
    text(texts, id, &[])
}

fn title(texts: &Texts, id: &str) -> Sentence {
    texts.marked(id, &Args::default())
}

fn note(texts: &Texts, head: Option<&str>, id: &str) -> Note {
    Note {
        head: head.map(|head| words(texts, head)),
        text: words(texts, id),
    }
}

pub(crate) fn page(asked: &Asked, snapshot: Option<&Snapshot>, texts: &Texts) -> Shown {
    match &asked.what {
        What::Nothing | What::Neither(_) => Shown {
            title: title(texts, "find-title"),
            wrong: matches!(asked.what, What::Neither(_)),
            start: true,
            ..Shown::default()
        },
        What::Port(port) => port_page(*port, asked.selected, snapshot, texts),
        What::Path(search) => match &search.result {
            None => Shown {
                title: title(texts, "find-looking"),
                looking: search.id.is_some(),
                waits: true,
                ..Shown::default()
            },
            Some(Ok(lockers)) => path_page(search, lockers, asked.selected, snapshot, texts),
            Some(Err(refused)) => refused_page(search, refused, texts),
        },
    }
}

/// The app that a process belongs to, or the process itself if it cannot be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum App {
    Group(GroupId),
    Unknown(u32),
}

#[derive(Clone)]
struct Who<'a> {
    app: App,
    group: Option<&'a AppGroup>,
    /// The app, or the service of a host that has several: "Service host (2 services)" would
    /// help nobody.
    title: Option<Title>,
    name: Cell,
    detail: Option<String>,
}

fn who<'a>(
    id: Option<ProcId>,
    pid: u32,
    service: Option<String>,
    snapshot: Option<&'a Snapshot>,
    texts: &Texts,
) -> Who<'a> {
    let row = id.and_then(|id| snapshot?.procs.data.value()?.get(id));
    let group = row.and_then(|row| snapshot?.apps.data.value()?.group(row.group));
    let service = service.map(|name| texts.name(&name).into_owned());
    let (Some(row), Some(group)) = (row, group) else {
        return Who {
            app: App::Unknown(pid),
            group: None,
            title: None,
            name: Cell::missing(words(texts, "find-no-app")),
            detail: service,
        };
    };
    let (title, detail) = match (&group.title, service) {
        (Title::SharedHost(_), Some(service)) => (
            Title::ServiceHost(service.into()),
            Some(texts.title(&group.title)),
        ),
        (title, service) => {
            let process = (group.members.len() > 1).then(|| texts.name(&row.name).into_owned());
            (title.clone(), service.or(process))
        }
    };
    let name = texts.title(&title);
    let detail = detail.filter(|detail| *detail != name);
    Who {
        app: App::Group(group.id),
        group: Some(group),
        title: Some(title),
        name: Cell::value(name),
        detail,
    }
}

/// "Papercut Studio has this file open.", or how many apps have.
fn title_of(apps: &[Who<'_>], one: &str, many: &str, port: Option<u16>, texts: &Texts) -> Sentence {
    let port = port.map(|port| ("port", Value::Text(port.to_string())));
    let seen: HashSet<App> = apps.iter().map(|who| who.app).collect();
    let known = apps.first().and_then(|who| who.group);
    if let (1, Some(group)) = (seen.len(), known) {
        // Two services of one host are named together, as the host.
        let first = apps.first().and_then(|who| who.title.clone());
        let title = first
            .filter(|first| apps.iter().all(|who| who.title.as_ref() == Some(first)))
            .unwrap_or_else(|| group.title.clone());
        let app = Arg::App {
            group: group.id,
            key: group.key.clone(),
            title,
        };
        let args: Args = [(ArgName::App, app)].into_iter().collect();
        return texts.marked_with(one, &args, port.as_slice());
    }
    let mut values = vec![("count", Value::Number(seen.len() as f64))];
    values.extend(port);
    texts.marked_with(many, &Args::default(), &values)
}

/// A process with everything that it uses.
struct User {
    proc: ProcId,
    certain: bool,
    service: Option<Arc<str>>,
    files: Vec<Arc<str>>,
}

/// One row for each process, whatever the number of its files.
fn users(lockers: &Lockers, search: &Search, snapshot: Option<&Snapshot>) -> Vec<User> {
    // A process that is not in a later list has ended, and its files are closed.
    let later = snapshot
        .filter(|snapshot| search.known.is_some_and(|known| snapshot.procs.at > known))
        .and_then(|snapshot| snapshot.procs.data.value());
    let mut users: Vec<User> = Vec::new();
    let mut places: HashMap<ProcId, usize> = HashMap::new();
    let mut files: HashSet<(ProcId, &str)> = HashSet::new();
    for locker in &lockers.found {
        if later.is_some_and(|procs| procs.get(locker.proc).is_none()) {
            continue;
        }
        let is_new = files.insert((locker.proc, &*locker.file));
        let place = *places.entry(locker.proc).or_insert(users.len());
        match users.get_mut(place) {
            Some(user) => {
                user.certain |= !locker.likely;
                if user.service.is_none() {
                    user.service.clone_from(&locker.service);
                }
                if is_new {
                    user.files.push(locker.file.clone());
                }
            }
            None => users.push(User {
                proc: locker.proc,
                certain: !locker.likely,
                service: locker.service.clone(),
                files: vec![locker.file.clone()],
            }),
        }
    }
    users
}

/// A file as it stands under "Uses": its name, or where it is in the folder. It is never cut, because two
/// files can differ in the middle only: what does not fit in the column is in the tooltip.
fn file_name(file: &str, folder: Option<&str>, texts: &Texts) -> String {
    let whole = |path: &str| match shown::line(path) {
        nothing if nothing.is_empty() => texts.name(path).into_owned(),
        line => line.into_owned(),
    };
    let Some(folder) = folder else {
        return whole(last_part(file));
    };
    let folder = folder.trim_end_matches('\\');
    if file.trim_end_matches('\\').eq_ignore_ascii_case(folder) {
        return words(texts, "find-folder-itself");
    }
    let inside = file
        .split_at_checked(folder.len())
        .filter(|(start, _)| start.eq_ignore_ascii_case(folder))
        .and_then(|(_, rest)| rest.strip_prefix('\\'));
    whole(inside.unwrap_or(file))
}

fn uses(files: &[Arc<str>], folder: Option<&str>, texts: &Texts) -> Cell {
    /// The names in a tooltip.
    const MOST: usize = 10;
    let mut names: Vec<String> = files
        .iter()
        .take(MOST)
        .map(|file| file_name(file, folder, texts))
        .collect();
    let first = names.first().cloned().unwrap_or_default();
    if files.len() < 2 {
        return Cell {
            tip: files.first().map(|file| shown::line(file).into_owned()),
            ..Cell::value(first)
        };
    }
    let more = |names: usize, id: &str| {
        let count = Value::Number((files.len() - names) as f64);
        text(
            texts,
            id,
            &[("file", Value::Text(first.clone())), ("count", count)],
        )
    };
    let short = more(1, "find-uses-more");
    if files.len() > MOST {
        names.push(more(MOST, "find-more"));
    }
    Cell {
        tip: Some(names.join("\n")),
        ..Cell::value(short)
    }
}

fn path_page(
    search: &Search,
    lockers: &Lockers,
    selected: Option<Key>,
    snapshot: Option<&Snapshot>,
    texts: &Texts,
) -> Shown {
    let folder = lockers.folder.as_deref();
    let looking = search.id.is_some();
    let complete = lockers.complete && !search.stopped;
    let mut users: Vec<(User, Who<'_>)> = users(lockers, search, snapshot)
        .into_iter()
        .map(|user| {
            let service = user.service.as_deref().map(str::to_owned);
            let who = who(Some(user.proc), user.proc.pid, service, snapshot, texts);
            (user, who)
        })
        .collect();
    users.sort_by_cached_key(|(user, who)| {
        (!user.certain, who.name.text.to_lowercase(), user.proc.pid)
    });

    let mut notes = Vec::new();
    if looking {
        notes.push(note(texts, None, "find-seconds"));
    } else {
        if !users.is_empty() && users.iter().any(|(user, _)| !user.certain) {
            notes.push(note(texts, None, "find-likely-means"));
        }
        if !complete {
            notes.push(if search.network_ok {
                note(texts, None, "find-only-this-pc")
            } else if search.stopped {
                note(texts, Some("find-partial"), "find-partial-stopped")
            } else if folder.is_some() {
                note(texts, Some("find-partial"), "find-partial-folder")
            } else {
                note(texts, Some("find-partial"), "find-partial-file")
            });
        } else if users.is_empty() {
            notes.push(note(
                texts,
                None,
                if folder.is_some() {
                    "find-permissions-folder"
                } else {
                    "find-permissions-file"
                },
            ));
        }
    }

    let (apps, rows): (Vec<_>, Vec<_>) = users
        .into_iter()
        .map(|(user, who)| {
            let key = Key::File(user.proc);
            let row = Row {
                key,
                proc: who.group.map(|_| user.proc),
                name: who.name.clone(),
                detail: who.detail.clone(),
                cells: vec![
                    uses(&user.files, folder, texts),
                    Cell::value(words(
                        texts,
                        if user.certain {
                            "find-certain"
                        } else {
                            "find-likely"
                        },
                    )),
                    user_of(user.proc, snapshot, texts),
                    Cell::value(user.proc.pid.to_string()),
                ],
                selected: selected == Some(key),
            };
            (who, row)
        })
        .unzip();
    let empty = rows.is_empty();
    let heading = if looking {
        title(
            texts,
            if folder.is_some() {
                "find-looking-folder"
            } else {
                "find-looking-file"
            },
        )
    } else if empty {
        title(
            texts,
            match (complete, folder.is_some()) {
                (false, _) => "find-nobody-partial",
                (true, true) => "find-nobody-folder",
                (true, false) => "find-nobody-file",
            },
        )
    } else if folder.is_some() {
        title_of(&apps, "find-folder", "find-folder-many", None, texts)
    } else {
        title_of(&apps, "find-file", "find-file-many", None, texts)
    };
    let count = if looking {
        text(
            texts,
            "find-so-far",
            &[("count", Value::Number(rows.len() as f64))],
        )
    } else {
        count_of(rows.len(), texts)
    };
    Shown {
        title: heading,
        looking,
        table: (!empty).then_some(Table {
            count,
            columns: &Column::FILE,
            rows,
        }),
        notes,
        again: !looking,
        // Explorer would go to the other computer again, and the answer was for one search.
        location: (!looking && !search.network_ok).then(|| search.path.clone()),
        ..Shown::default()
    }
}

fn count_of(rows: usize, texts: &Texts) -> String {
    text(
        texts,
        "find-entries",
        &[("count", Value::Number(rows as f64))],
    )
}

fn user_of(id: ProcId, snapshot: Option<&Snapshot>, texts: &Texts) -> Cell {
    let procs = snapshot.and_then(|snapshot| snapshot.procs.data.value());
    let Some(row) = procs.and_then(|procs| procs.get(id)) else {
        return Cell::missing(words(texts, "find-no-app"));
    };
    let user = details::user(texts, row);
    Cell {
        text: user.text,
        missing: user.why.is_some(),
        tip: user.why,
    }
}

fn refused_page(search: &Search, refused: &Refused, texts: &Texts) -> Shown {
    let failed = |heading: &str, notes: Vec<Note>| Shown {
        title: title(texts, heading),
        notes,
        again: true,
        ..Shown::default()
    };
    match refused {
        Refused::NotAPath => Shown {
            title: title(texts, "find-title"),
            wrong: true,
            start: true,
            ..Shown::default()
        },
        Refused::LeavesThisPc { server } => {
            let server = plain_name(server);
            let name = [("server", Value::Text(server.clone()))];
            Shown {
                title: texts.marked_with("find-server", &Args::default(), &name),
                notes: ["find-server-why", "find-server-not-yet"]
                    .map(|id| Note {
                        head: None,
                        text: text(texts, id, &name),
                    })
                    .into(),
                server: Some(server),
                ..Shown::default()
            }
        }
        Refused::NotFound => failed(
            "find-nothing-there",
            vec![note(texts, None, "find-nothing-there-why")],
        ),
        Refused::AccessDenied => Shown {
            location: (!search.network_ok).then(|| search.path.clone()),
            ..failed("find-denied", vec![note(texts, None, "find-denied-why")])
        },
        Refused::Failed(code) => failed(
            "find-failed",
            vec![Note {
                head: None,
                text: text(
                    texts,
                    "find-failed-why",
                    &[("code", Value::Text(code.to_string()))],
                ),
            }],
        ),
        Refused::Ended => failed("find-failed", Vec::new()),
    }
}

/// The name of another computer, so that nothing in it can hide or turn around what stands beside
/// it: letters that cannot be seen, that change the direction or that could open a mark are "?".
fn plain_name(name: &str) -> String {
    let odd = |letter: char| {
        letter.is_control()
            || (letter.is_whitespace() && letter != ' ')
            || matches!(letter,
                '<' | '>'
                | '\u{AD}'
                | '\u{34F}'
                | '\u{61C}'
                | '\u{115F}'..='\u{1160}'
                | '\u{17B4}'..='\u{17B5}'
                | '\u{180B}'..='\u{180F}'
                | '\u{200B}'..='\u{200F}'
                | '\u{202A}'..='\u{202E}'
                | '\u{2060}'..='\u{206F}'
                | '\u{2800}'
                | '\u{3164}'
                | '\u{E000}'..='\u{F8FF}'
                | '\u{FE00}'..='\u{FE0F}'
                | '\u{FEFF}'
                | '\u{FFA0}'
                | '\u{FFF0}'..='\u{FFFD}'
                | '\u{1D173}'..='\u{1D17A}'
                | '\u{E0000}'..='\u{10FFFF}')
    };
    name.chars()
        .map(|letter| if odd(letter) { '?' } else { letter })
        .collect()
}

/// The name of the only service behind a port, for people.
fn service_of(row: &PortRow, snapshot: Option<&Snapshot>) -> Option<String> {
    let [name] = row.services.as_slice() else {
        return None;
    };
    let services = snapshot.and_then(|snapshot| snapshot.services.data.value());
    let known = services.and_then(|rows| rows.iter().find(|service| service.name == *name));
    Some(
        known
            .map_or(name, |service| &service.display_name)
            .to_string(),
    )
}

fn state_of(row: &PortRow) -> &'static str {
    match (row.proto, row.state) {
        (Proto::Tcp, Some(TcpState::Listen)) => "find-state-waiting",
        (Proto::Tcp, Some(TcpState::Established)) => "find-state-connected",
        (Proto::Tcp, Some(TcpState::SynSent | TcpState::SynReceived)) => "find-state-connecting",
        (Proto::Tcp, Some(_)) => "find-state-closing",
        (Proto::Tcp, None) | (Proto::Udp, _) => "find-state-open",
    }
}

fn address(address: SocketAddr) -> Cell {
    let address = address.to_string();
    Cell {
        tip: Some(address.clone()),
        ..Cell::value(address)
    }
}

/// So many connections of a port are shown, and the first one of every program beyond them. A server
/// can have thousands, and the page is made anew for each frame.
const MOST_ROWS: usize = 500;

fn port_page<'a>(
    port: u16,
    selected: Option<Key>,
    snapshot: Option<&'a Snapshot>,
    texts: &Texts,
) -> Shown {
    let number = [("port", Value::Text(port.to_string()))];
    let about = |id: &str| texts.marked_with(id, &Args::default(), &number);
    let ports = snapshot.and_then(|snapshot| snapshot.ports.as_ref());
    let all = match ports.map(|ports| &ports.data) {
        Some(Sig::Value(all)) => all,
        Some(Sig::Unavailable(why)) if *why != Why::NotSampledYet => {
            return Shown {
                title: title(texts, "find-ports-failed"),
                notes: vec![Note {
                    head: None,
                    text: crate::performance::why(texts, *why),
                }],
                ..Shown::default()
            };
        }
        _ => {
            return Shown {
                title: about("find-looking-port"),
                waits: true,
                ..Shown::default()
            };
        }
    };
    let (left, mut owners): (Vec<&PortRow>, Vec<&PortRow>) = all
        .iter()
        .filter(|row| row.local.port() == port)
        // Windows keeps the end of a connection for a while after its app has closed it.
        .partition(|row| row.pid == 0);
    owners.sort_by_key(|row| row.state != Some(TcpState::Listen) && row.proto == Proto::Tcp);
    // The programs on this PC that are connected to it.
    let ends: HashSet<(SocketAddr, SocketAddr)> = owners
        .iter()
        .filter_map(|owner| Some((owner.remote?, owner.local)))
        .collect();
    let other_end = |row: &&PortRow| {
        row.local.port() != port
            && row
                .remote
                .is_some_and(|remote| ends.contains(&(row.local, remote)))
    };
    let guests: Vec<&PortRow> = all.iter().filter(other_end).collect();

    // Thousands of connections belong to a few programs: each of these is looked up once.
    let mut apps: Vec<Who<'_>> = Vec::new();
    let mut places: HashMap<_, usize> = HashMap::new();
    let mut places_of = |rows: &[&'a PortRow], apps: &mut Vec<Who<'a>>| -> Vec<usize> {
        let place_of = |row: &'a PortRow| {
            let program = (row.owner, row.pid, row.services.as_slice());
            *places.entry(program).or_insert_with(|| {
                let service = service_of(row, snapshot);
                apps.push(who(row.owner, row.pid, service, snapshot, texts));
                apps.len() - 1
            })
        };
        rows.iter().copied().map(place_of).collect()
    };
    let of_owners = places_of(&owners, &mut apps);
    let heading = if owners.is_empty() {
        about("find-nobody-port")
    } else {
        title_of(&apps, "find-port", "find-port-many", Some(port), texts)
    };
    let of_guests = places_of(&guests, &mut apps);
    let count = owners.len() + guests.len();
    let mut has_a_row = vec![false; apps.len()];
    let rows: Vec<Row> = owners
        .iter()
        .chain(&guests)
        .zip(of_owners.into_iter().chain(of_guests))
        .enumerate()
        .filter_map(|(at, (row, place))| {
            let key = Key::Port(row.proto, row.local, row.remote, row.pid);
            // No program is left out because another one has many connections, and what is selected
            // stays there, wherever it is.
            let is_first = !std::mem::replace(&mut has_a_row[place], true);
            if at >= MOST_ROWS && !is_first && selected != Some(key) {
                return None;
            }
            let who = apps[place].clone();
            Some(Row {
                key,
                proc: row.owner.filter(|_| who.group.is_some()),
                name: who.name,
                detail: who.detail,
                cells: vec![
                    Cell::value(words(texts, state_of(row))),
                    Cell::value(match row.proto {
                        Proto::Tcp => "TCP",
                        Proto::Udp => "UDP",
                    }),
                    address(row.local),
                    match (row.remote, row.proto) {
                        (Some(remote), _) => address(remote),
                        (None, Proto::Tcp) => Cell::missing(words(texts, "find-no-other-side")),
                        (None, Proto::Udp) => Cell::missing(words(texts, "find-no-other-side-udp")),
                    },
                    Cell::value(row.pid.to_string()),
                ],
                selected: selected == Some(key),
            })
        })
        .collect();
    let more = count - rows.len();
    Shown {
        title: heading,
        table: (!rows.is_empty()).then(|| Table {
            count: count_of(count, texts),
            columns: &Column::PORT,
            rows,
        }),
        notes: if owners.is_empty() {
            let id = if left.is_empty() {
                "find-nobody-port-why"
            } else {
                "find-port-left"
            };
            vec![note(texts, None, id)]
        } else if more > 0 {
            let more = ("count", Value::Number(more as f64));
            vec![Note {
                head: None,
                text: text(texts, "find-rows-more", &[more]),
            }]
        } else {
            Vec::new()
        },
        ..Shown::default()
    }
}

#[cfg(test)]
mod tests;

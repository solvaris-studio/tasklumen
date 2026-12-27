//! What the page Users shows (`system-pages.md` 2.3): one row for each person who is signed in,
//! then "Windows and services". The three add up to the PC. An opened person shows their apps.

use std::collections::HashMap;
use tasklumen_core::model::{GroupId, ProcRow, SessionRow, SessionState, Sig, Snapshot, Why};
use tasklumen_i18n::{Texts, Units, Value};

use crate::{
    details::Cell,
    performance::Scale,
    processes::{Place, places_of},
    spoken,
};

/// A row at the top level.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Who {
    /// The session of a person.
    Person(u32),
    /// Everything that runs in no session of a person.
    Windows,
}

/// What is selected and opened. Until the user chooses, the other person is, or else you.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct View {
    pub(crate) selected: Option<Who>,
    pub(crate) open: Vec<Who>,
    /// The user has chosen a row or opened one.
    pub(crate) chosen: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Person,
    Windows,
    App,
    /// "14 more processes".
    More,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Line {
    pub(crate) who: Who,
    pub(crate) kind: Kind,
    /// Which app of `who`, for a row of an app.
    pub(crate) app: Option<GroupId>,
    pub(crate) name: String,
    /// The number of processes, small after the name.
    pub(crate) count: Option<usize>,
    /// "You" or "Disconnected".
    pub(crate) word: Option<String>,
    pub(crate) signed_in: Option<Cell>,
    pub(crate) cpu: Cell,
    pub(crate) memory: Cell,
    /// Of memory, for the bar.
    pub(crate) gigabytes: f32,
    pub(crate) disk: Cell,
    pub(crate) net: Cell,
    /// The highest of processor, memory, disk and network among the top rows is bold.
    pub(crate) top: [bool; 4],
    pub(crate) selected: bool,
    /// For a person: whether it is opened.
    pub(crate) open: Option<bool>,
    /// The last row under an opened person.
    pub(crate) last: bool,
}

/// The columns of numbers. Their units stand in the totals of the head only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Number {
    Cpu,
    Memory,
    Disk,
    Net,
}

impl Number {
    /// What is written in this column, as a screen reader says it.
    pub(crate) fn aloud(self, written: &str, texts: &Texts) -> String {
        let unit = match self {
            Self::Cpu => "%",
            Self::Memory => " GB",
            Self::Disk => " MB/s",
            Self::Net => " Mbps",
        };
        spoken::aloud(texts, &format!("{written}{unit}"))
    }
}

impl Line {
    /// What stands small after the name, for the screen reader: "You, 128 processes".
    pub(crate) fn detail(&self, texts: &Texts) -> Option<String> {
        let count = self.count.and_then(|count| {
            texts.text("processes-count", &[("count", Value::Number(count as f64))])
        });
        spoken::all(texts, self.word.clone().into_iter().chain(count))
    }
}

/// Where each row stands: the people and Windows beside each other, the apps under their person.
pub(crate) fn places(lines: &[Line]) -> Vec<Place> {
    places_of(lines.iter().map(|line| match line.kind {
        Kind::Person | Kind::Windows => 1,
        Kind::App | Kind::More => 2,
    }))
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Table {
    pub(crate) title: String,
    pub(crate) count: String,
    /// Processor, memory, disk and network for the whole PC.
    pub(crate) totals: [String; 4],
    pub(crate) scale: Scale,
    pub(crate) lines: Vec<Line>,
    /// The selected person is connected, so Disconnect could apply.
    pub(crate) connected: bool,
}

const GB: f32 = 1024. * 1024. * 1024.;
/// The apps that an opened person shows before "N more processes".
const APPS: usize = 12;

fn text(texts: &Texts, id: &str) -> String {
    texts.text(id, &[]).unwrap_or_else(|| id.to_owned())
}

/// Processor, memory, disk and network of some processes.
#[derive(Clone, Copy, Debug, Default)]
struct Sum {
    count: usize,
    cpu: Option<f32>,
    cpu_missing: Option<Why>,
    memory: u64,
    disk: Option<f32>,
    disk_missing: Option<Why>,
    net: Option<f32>,
    net_missing: Option<Why>,
}

impl Sum {
    fn add(&mut self, row: &ProcRow) {
        self.count += 1;
        self.memory += row.ws_private;
        match row.cpu {
            Sig::Value(share) => *self.cpu.get_or_insert(0.) += share.get(),
            Sig::Unavailable(why) => self.cpu_missing = Some(why),
        }
        match row.disk {
            Sig::Value(rate) => *self.disk.get_or_insert(0.) += rate.total(),
            Sig::Unavailable(why) => self.disk_missing = Some(why),
        }
        match row.net {
            Sig::Value(rate) => *self.net.get_or_insert(0.) += rate.total(),
            Sig::Unavailable(why) => self.net_missing = Some(why),
        }
    }

    fn merge(&mut self, other: &Self) {
        self.count += other.count;
        self.memory += other.memory;
        let both = |a: Option<f32>, b: Option<f32>| match (a, b) {
            (None, None) => None,
            (a, b) => Some(a.unwrap_or(0.) + b.unwrap_or(0.)),
        };
        self.cpu = both(self.cpu, other.cpu);
        self.disk = both(self.disk, other.disk);
        self.net = both(self.net, other.net);
        self.cpu_missing = self.cpu_missing.or(other.cpu_missing);
        self.disk_missing = self.disk_missing.or(other.disk_missing);
        self.net_missing = self.net_missing.or(other.net_missing);
    }
}

/// "19.9", "19,9": one decimal, and a plain 0 for nothing.
fn tenths(value: f32, units: Units) -> String {
    if value < 0.05 {
        "0".to_owned()
    } else {
        units.number(f64::from(value), 1)
    }
}

/// A value, the dash with its reason when none of the processes could be read, and a "+" when
/// only some could (`system-pages.md` 2.3).
fn cell(
    texts: &Texts,
    value: Option<f32>,
    missing: Option<Why>,
    head: &str,
    show: impl Fn(f32) -> String,
) -> Cell {
    match (value, missing) {
        (Some(value), None) => Cell::value(show(value), value < 0.05),
        (Some(value), Some(_)) => Cell::at_least(&show(value)),
        (None, why) => {
            let why = why.unwrap_or(Why::NotSampledYet);
            let words = format!(
                "{} {}",
                text(texts, head),
                crate::performance::why(texts, why)
            );
            Cell::unread(words, why)
        }
    }
}

fn cells(texts: &Texts, sum: &Sum) -> (Cell, Cell, f32, Cell, Cell) {
    let gigabytes = sum.memory as f32 / GB;
    let units = texts.units();
    let memory = if sum.memory == 0 {
        "0".to_owned()
    } else {
        units.number(f64::from(gigabytes), 2)
    };
    let tenths = |value| tenths(value, units);
    (
        cell(
            texts,
            sum.cpu.map(|cpu| cpu * 100.),
            sum.cpu_missing,
            "users-no-cpu",
            tenths,
        ),
        Cell::value(memory, sum.memory == 0),
        gigabytes,
        cell(
            texts,
            sum.disk.map(|disk| disk / 1024. / 1024.),
            sum.disk_missing,
            "users-no-disk",
            tenths,
        ),
        cell(
            texts,
            sum.net.map(|net| net * 8. / 1e6),
            sum.net_missing,
            "users-no-net",
            tenths,
        ),
    )
}

/// "08:57": the local time of a moment in 100 ns since 1601, UTC.
fn clock(start: u64, utc_offset_s: i64) -> String {
    let unix = (start / 10_000_000) as i64 - 11_644_473_600;
    let day = (unix + utc_offset_s).rem_euclid(86_400);
    format!("{:02}:{:02}", day / 3600, day / 60 % 60)
}

fn person_name(texts: &Texts, session: &SessionRow) -> String {
    match &session.user {
        Sig::Value(user) => texts.name(user).into_owned(),
        Sig::Unavailable(_) => texts
            .text("users-session", &[("id", Value::Number(session.id.into()))])
            .unwrap_or_default(),
    }
}

/// Who is selected and who is open, also before the user chose.
pub(crate) fn resolve(snapshot: Option<&Snapshot>, view: &View) -> (Option<Who>, Vec<Who>) {
    if view.chosen {
        return (view.selected, view.open.clone());
    }
    let sessions = snapshot.and_then(|snapshot| snapshot.sessions.data.value());
    let first = sessions.and_then(|sessions| {
        let other = sessions.iter().find(|session| !session.own);
        let own = sessions.iter().find(|session| session.own);
        other.or(own).map(|session| Who::Person(session.id))
    });
    (first, first.into_iter().collect())
}

/// The rows at the top level, in their order: the people, then Windows.
pub(crate) fn tops(snapshot: Option<&Snapshot>) -> Vec<Who> {
    let Some(sessions) = snapshot.and_then(|snapshot| snapshot.sessions.data.value()) else {
        return Vec::new();
    };
    let mut people: Vec<&SessionRow> = sessions.iter().collect();
    people.sort_by_key(|session| (!session.own, session.id));
    people
        .into_iter()
        .map(|session| Who::Person(session.id))
        .chain([Who::Windows])
        .collect()
}

pub(crate) fn table(
    snapshot: Option<&Snapshot>,
    view: &View,
    utc_offset_s: i64,
    texts: &Texts,
) -> Option<Table> {
    let snapshot = snapshot?;
    let procs = snapshot.procs.data.value()?;
    let sessions = snapshot.sessions.data.value()?;
    let apps = snapshot.apps.data.value();
    let units = texts.units();
    let (selected, open) = resolve(Some(snapshot), view);

    // Every process belongs to one person or to Windows; within a person, to one app.
    let of = |row: &ProcRow| {
        if sessions.iter().any(|session| session.id == row.session) {
            Who::Person(row.session)
        } else {
            Who::Windows
        }
    };
    let mut sums: HashMap<Who, Sum> = HashMap::new();
    let mut groups: HashMap<(Who, GroupId), (Sum, String)> = HashMap::new();
    let mut all = Sum::default();
    for row in &procs.rows {
        let who = of(row);
        sums.entry(who).or_default().add(row);
        all.add(row);
        let name = apps.and_then(|apps| apps.group(row.group)).map_or_else(
            || texts.name(&row.name).into_owned(),
            |group| texts.title(&group.title),
        );
        groups
            .entry((who, row.group))
            .or_insert_with(|| (Sum::default(), name))
            .0
            .add(row);
    }

    let order = tops(Some(snapshot));
    let mut lines = Vec::new();
    for who in &order {
        let sum = sums.get(who).copied().unwrap_or_default();
        let (cpu, memory, gigabytes, disk, net) = cells(texts, &sum);
        let session = match who {
            Who::Person(id) => sessions.iter().find(|session| session.id == *id),
            Who::Windows => None,
        };
        let (name, word, signed_in, kind) = match session {
            Some(session) => (
                person_name(texts, session),
                if session.own {
                    Some(text(texts, "users-you"))
                } else if session.state == SessionState::Disconnected {
                    Some(text(texts, "users-disconnected"))
                } else {
                    None
                },
                Some(match session.signin {
                    Sig::Value(start) => Cell::value(clock(start, utc_offset_s), false),
                    Sig::Unavailable(why) => Cell::missing(format!(
                        "{} {}",
                        text(texts, "users-no-signin"),
                        crate::performance::why(texts, why)
                    )),
                }),
                Kind::Person,
            ),
            None => (text(texts, "users-windows"), None, None, Kind::Windows),
        };
        let opened = open.contains(who);
        lines.push(Line {
            who: *who,
            kind,
            app: None,
            name,
            count: Some(sum.count),
            word,
            signed_in,
            cpu,
            memory,
            gigabytes,
            disk,
            net,
            top: [false; 4],
            selected: selected == Some(*who),
            open: (kind == Kind::Person).then_some(opened),
            last: false,
        });
        if opened && kind == Kind::Person {
            let mut mine: Vec<(GroupId, &Sum, &String)> = groups
                .iter()
                .filter(|((owner, _), _)| owner == who)
                .map(|((_, app), (sum, name))| (*app, sum, name))
                .collect();
            mine.sort_by(|a, b| b.1.memory.cmp(&a.1.memory).then_with(|| a.2.cmp(b.2)));
            let mut rest = Sum::default();
            for (at, (app, sum, name)) in mine.into_iter().enumerate() {
                if at >= APPS {
                    rest.merge(sum);
                    continue;
                }
                let (cpu, memory, gigabytes, disk, net) = cells(texts, sum);
                lines.push(Line {
                    who: *who,
                    kind: Kind::App,
                    app: Some(app),
                    name: name.clone(),
                    count: (sum.count > 1).then_some(sum.count),
                    word: None,
                    signed_in: None,
                    cpu,
                    memory,
                    gigabytes,
                    disk,
                    net,
                    top: [false; 4],
                    selected: false,
                    open: None,
                    last: false,
                });
            }
            if rest.count > 0 {
                let (cpu, memory, gigabytes, disk, net) = cells(texts, &rest);
                let more = texts
                    .text("users-more", &[("count", Value::Number(rest.count as f64))])
                    .unwrap_or_default();
                lines.push(Line {
                    who: *who,
                    kind: Kind::More,
                    app: None,
                    name: more,
                    count: None,
                    word: None,
                    signed_in: None,
                    cpu,
                    memory,
                    gigabytes,
                    disk,
                    net,
                    top: [false; 4],
                    selected: false,
                    open: None,
                    last: false,
                });
            }
            if let Some(last) = lines.last_mut()
                && last.kind != Kind::Person
            {
                last.last = true;
            }
        }
    }

    // The highest value of each column among the top rows is bold.
    let number = |cell: &Cell| cell.text.trim_end_matches('+').parse::<f32>().ok();
    for column in 0..4 {
        let value = |line: &Line| match column {
            0 => number(&line.cpu),
            1 => Some(line.gigabytes),
            2 => number(&line.disk),
            _ => number(&line.net),
        };
        let best = lines
            .iter()
            .enumerate()
            .filter(|(_, line)| matches!(line.kind, Kind::Person | Kind::Windows))
            .filter_map(|(at, line)| value(line).filter(|v| *v > 0.).map(|v| (at, v)))
            .max_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((at, _)) = best {
            lines[at].top[column] = true;
        }
    }

    let highest = lines
        .iter()
        .filter(|line| matches!(line.kind, Kind::Person | Kind::Windows))
        .map(|line| line.gigabytes)
        .fold(0., f32::max);
    let size = |sum: &Sum| Value::Text(units.bytes(sum.memory));
    let people = sessions.len();
    let title = match selected {
        Some(Who::Person(id)) => {
            let session = sessions.iter().find(|session| session.id == id);
            let sum = sums.get(&Who::Person(id)).copied().unwrap_or_default();
            match session {
                Some(session) if session.own && people == 1 => texts.text("users-title-alone", &[]),
                Some(session) => {
                    let name = Value::Text(person_name(texts, session));
                    let id = if session.own {
                        "users-title-you"
                    } else if session.state == SessionState::Disconnected {
                        "users-title-away"
                    } else {
                        "users-title-other"
                    };
                    texts.text(
                        id,
                        &[
                            ("name", name),
                            ("size", size(&sum)),
                            ("count", Value::Number(sum.count as f64)),
                        ],
                    )
                }
                None => None,
            }
        }
        Some(Who::Windows) => {
            let sum = sums.get(&Who::Windows).copied().unwrap_or_default();
            texts.text(
                "users-title-windows",
                &[
                    ("size", size(&sum)),
                    ("count", Value::Number(sum.count as f64)),
                ],
            )
        }
        None => texts.text("users-title-alone", &[]).filter(|_| people == 1),
    }
    .unwrap_or_default();
    let connected = match selected {
        Some(Who::Person(id)) => sessions
            .iter()
            .any(|session| session.id == id && session.state != SessionState::Disconnected),
        _ => false,
    };
    Some(Table {
        title,
        count: texts
            .text(
                "processes-count",
                &[("count", Value::Number(all.count as f64))],
            )
            .unwrap_or_default(),
        totals: [
            total(all.cpu.map(|cpu| units.share(cpu.min(1.)))),
            units.bytes(all.memory),
            total(all.disk.map(|disk| units.speed(disk))),
            total(all.net.map(|net| units.bits(net * 8.))),
        ],
        scale: Scale::by_value(highest, 1.),
        lines,
        connected,
    })
}

/// A total of nothing that could be read is a dash, not a 0. Its cells say why.
fn total(written: Option<String>) -> String {
    written.unwrap_or_else(|| crate::now::MISSING.to_owned())
}

/// Which of Signed in, Processor, Disk and Network fit in this width, in that order. Memory never
/// goes, and the name keeps 244 px (`system-pages.md` 2.3).
pub(crate) fn fit(width: f32) -> [bool; 4] {
    let room = width - 244. - MEMORY;
    let need = |columns: &[f32]| columns.iter().sum::<f32>() <= room;
    if need(&[SIGNED_IN, NUMBER, NUMBER, NUMBER]) {
        [true; 4]
    } else if need(&[NUMBER, NUMBER]) {
        [false, false, true, true]
    } else if need(&[NUMBER]) {
        [false, false, false, true]
    } else {
        [false; 4]
    }
}

pub(crate) const SIGNED_IN: f32 = 78.;
pub(crate) const NUMBER: f32 = 84.;
/// The value and its ruler.
pub(crate) const MEMORY: f32 = 268.;

#[cfg(test)]
mod tests;

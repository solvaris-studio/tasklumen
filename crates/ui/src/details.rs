//! What the page Details shows (`system-pages.md` 2.4): one row for each process, no groups and no
//! bars, in the columns that Windows Task Manager shows at first.

use tasklumen_core::model::{
    Eco, ProcClass, ProcId, ProcRow, ProcSnapshot, ProcState, Sig, Snapshot, Ticks, Why,
};
use tasklumen_core::shown;
use tasklumen_i18n::{Texts, Value};

use crate::{now::MISSING, spoken};

/// The columns, in their order. Name stands first and cannot be taken away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sort {
    Name,
    Pid,
    Status,
    User,
    Cpu,
    Memory,
    CpuTime,
}

impl Sort {
    /// The columns after the name, with their width at 1120 (`system-pages.md` 2.4).
    pub(crate) const COLUMNS: [(Self, f32); 6] = [
        (Self::Pid, 66.),
        (Self::Status, 138.),
        (Self::User, 90.),
        (Self::Cpu, 73.),
        (Self::Memory, 111.),
        (Self::CpuTime, 102.),
    ];

    /// Amounts are sorted from the largest, words from A.
    fn amount(self) -> bool {
        matches!(self, Self::Cpu | Self::Memory | Self::CpuTime)
    }

    /// Numbers stand at the end of their column.
    pub(crate) fn number(self) -> bool {
        matches!(self, Self::Pid | Self::Cpu | Self::Memory | Self::CpuTime)
    }

    fn label(self) -> &'static str {
        match self {
            Self::Name => "details-name",
            Self::Pid => "details-pid",
            Self::Status => "details-status",
            Self::User => "details-user",
            Self::Cpu => "details-cpu",
            Self::Memory => "details-memory",
            Self::CpuTime => "details-cpu-time",
        }
    }

    /// The same without the unit, for the screen reader: its values say the unit.
    fn heard(self) -> &'static str {
        match self {
            Self::Memory => "resource-memory",
            other => other.label(),
        }
    }

    /// What is written in this column, as a screen reader says it.
    pub(crate) fn aloud(self, written: &str, texts: &Texts) -> String {
        match self {
            Self::Cpu => spoken::aloud(texts, written),
            // The unit stands in the head, and the comma only separates the thousands.
            Self::Memory => spoken::aloud(texts, &format!("{} MB", written.replace(',', ""))),
            Self::CpuTime => spoken::time(texts, written),
            Self::Name | Self::Pid | Self::Status | Self::User => written.to_owned(),
        }
    }

    /// The text that says how the table is sorted by this column.
    pub(crate) fn order(self) -> &'static str {
        match self {
            Self::Name | Self::Status | Self::User => "a11y-sorted-a",
            Self::Pid => "a11y-sorted-up",
            Self::Cpu | Self::Memory | Self::CpuTime => "a11y-sorted",
        }
    }
}

/// How the table is sorted, what is selected, and the filter of the search field.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct View {
    pub(crate) sort: Sort,
    pub(crate) selected: Option<ProcId>,
}

impl Default for View {
    fn default() -> Self {
        Self {
            sort: Sort::Memory,
            selected: None,
        }
    }
}

/// A value, or a dash with the reason (`system-pages.md` 1.6).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Cell {
    pub(crate) text: String,
    pub(crate) why: Option<String>,
    /// The reason alone, if it is one of those for a value that cannot be read.
    unread: Option<Why>,
    /// Only some of it could be read, so the real number may be higher.
    partial: bool,
    /// A zero is drawn in `ink-3`.
    pub(crate) zero: bool,
}

impl Cell {
    pub(crate) fn value(text: String, zero: bool) -> Self {
        Self {
            text,
            why: None,
            unread: None,
            partial: false,
            zero,
        }
    }

    /// "4.1+": a number of which only some could be read.
    pub(crate) fn at_least(number: &str) -> Self {
        Self {
            partial: true,
            ..Self::value(format!("{number}+"), false)
        }
    }

    /// A dash that explains itself in a sentence.
    pub(crate) fn missing(why: String) -> Self {
        Self {
            why: Some(why),
            ..Self::value(MISSING.to_owned(), false)
        }
    }

    /// A dash for a value that cannot be read, with the words for its tooltip.
    pub(crate) fn unread(words: String, why: Why) -> Self {
        Self {
            unread: Some(why),
            ..Self::missing(words)
        }
    }

    /// As a screen reader says it, in the column with this name. `aloud` says what is written.
    pub(crate) fn said(
        &self,
        column: &str,
        texts: &Texts,
        aloud: impl FnOnce(&str) -> String,
    ) -> String {
        match (self.unread, &self.why) {
            (Some(why), _) => spoken::unread(texts, column, why),
            (None, Some(words)) => words.clone(),
            // The plus is only for the eye. A name can end in one too, such as "Notepad++".
            (None, None) if self.partial => {
                spoken::at_least(texts, aloud(self.text.trim_end_matches('+')))
            }
            (None, None) => aloud(&self.text),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Row {
    pub(crate) id: ProcId,
    pub(crate) name: String,
    /// In the order of [`Sort::COLUMNS`].
    pub(crate) cells: [Cell; 6],
    pub(crate) selected: bool,
    /// The highest value of the sorted column.
    pub(crate) top: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Head {
    pub(crate) sort: Sort,
    pub(crate) label: String,
    /// The label for the screen reader.
    pub(crate) heard: String,
    /// The sum of the column, if it has one.
    pub(crate) total: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Table {
    pub(crate) title: String,
    /// "142 processes", the whole list.
    pub(crate) count: String,
    pub(crate) name: String,
    pub(crate) heads: Vec<Head>,
    pub(crate) rows: Vec<Row>,
    /// While filtering without a hit: "No process matches “zebra”."
    pub(crate) none: Option<String>,
}

fn text(texts: &Texts, id: &str) -> String {
    texts.text(id, &[]).unwrap_or_else(|| id.to_owned())
}

const MB: u64 = 1024 * 1024;

/// "1,124": whole MB with a separator of thousands.
fn megabytes(bytes: u64) -> String {
    let whole = (bytes + MB / 2) / MB;
    let digits = whole.to_string();
    let mut out = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// "2:04:51": hours, minutes and seconds.
fn duration(ticks: Ticks) -> String {
    let seconds = ticks.0 / 10_000_000;
    format!(
        "{}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}

fn status(texts: &Texts, row: &ProcRow) -> String {
    text(
        texts,
        match (row.state, row.eco.value()) {
            (ProcState::Suspended, _) => "details-suspended",
            (ProcState::NotResponding, _) => "details-not-responding",
            (ProcState::Running, Some(Eco::EfficiencyMode)) => "details-efficiency",
            (ProcState::Running, _) => "details-running",
        },
    )
}

/// What a missing value says: the head of the tooltip and the reason.
fn missing(texts: &Texts, head: &str, why: Why) -> Cell {
    let words = format!(
        "{} {}",
        text(texts, head),
        crate::performance::why(texts, why)
    );
    Cell::unread(words, why)
}

pub(crate) fn user(texts: &Texts, row: &ProcRow) -> Cell {
    // Parts of Windows itself run as SYSTEM and have no program to ask.
    if row.class != ProcClass::Program {
        return Cell::value("SYSTEM".to_owned(), false);
    }
    match row.slow.as_ref().map(|slow| &slow.user) {
        Some(Sig::Value(user)) => Cell::value(texts.name(user).into_owned(), false),
        Some(Sig::Unavailable(why)) => missing(texts, "details-no-user", *why),
        None => missing(texts, "details-no-user", Why::NotSampledYet),
    }
}

fn cells(texts: &Texts, row: &ProcRow) -> [Cell; 6] {
    let units = texts.units();
    let cpu = match row.cpu {
        Sig::Value(share) => Cell::value(units.share(share.get()), share.get() <= 0.),
        Sig::Unavailable(why) => missing(texts, "details-no-cpu", why),
    };
    [
        Cell::value(row.id.pid.to_string(), false),
        Cell::value(status(texts, row), false),
        user(texts, row),
        cpu,
        Cell::value(megabytes(row.ws_private), row.ws_private < MB / 2),
        Cell::value(duration(row.cpu_time), row.cpu_time.0 < 10_000_000),
    ]
}

/// The order of the rows. Equal values keep the order of the names, then of the PIDs.
fn order(rows: &mut [&ProcRow], sort: Sort, texts: &Texts) {
    let key = |row: &ProcRow| (row.name.to_lowercase(), row.id.pid);
    match sort {
        Sort::Name => rows.sort_by_cached_key(|row| key(row)),
        Sort::Pid => rows.sort_by_key(|row| row.id.pid),
        Sort::Status => rows.sort_by_cached_key(|row| (status(texts, row), key(row))),
        Sort::User => rows.sort_by_cached_key(|row| (user(texts, row).text, key(row))),
        Sort::Cpu => rows.sort_by(|a, b| {
            let cpu = |row: &ProcRow| row.cpu.value().map_or(-1., |share| share.get());
            cpu(b).total_cmp(&cpu(a)).then_with(|| key(a).cmp(&key(b)))
        }),
        Sort::Memory => rows.sort_by(|a, b| {
            b.ws_private
                .cmp(&a.ws_private)
                .then_with(|| key(a).cmp(&key(b)))
        }),
        Sort::CpuTime => {
            rows.sort_by(|a, b| b.cpu_time.0.cmp(&a.cpu_time.0).then(key(a).cmp(&key(b))))
        }
    }
}

/// Name, description and PID (`system-pages.md` 2.4).
fn matches(row: &ProcRow, filter: &str, texts: &Texts) -> bool {
    let filter = filter.trim().to_lowercase();
    if filter.is_empty() {
        return true;
    }
    let description = row
        .slow
        .as_ref()
        .and_then(|slow| slow.description.value().map(|words| words.to_lowercase()));
    let holds = |words: &str| words.to_lowercase().contains(&filter);
    let name = texts.name(&row.name);
    holds(&name)
        // The middle of a long name is not shown, and what stands there is found too.
        || (*name != *row.name && (holds(&row.name) || holds(&shown::line(&row.name))))
        || description.is_some_and(|words| words.contains(&filter))
        || row.id.pid.to_string().starts_with(&filter)
}

fn sorted<'a>(
    procs: &'a ProcSnapshot,
    view: &View,
    filter: &str,
    texts: &Texts,
) -> Vec<&'a ProcRow> {
    let mut rows: Vec<&ProcRow> = procs
        .rows
        .iter()
        .filter(|row| matches(row, filter, texts))
        .collect();
    order(&mut rows, view.sort, texts);
    rows
}

pub(crate) fn table(
    snapshot: Option<&Snapshot>,
    view: &View,
    filter: &str,
    texts: &Texts,
) -> Option<Table> {
    let procs = snapshot?.procs.data.value()?;
    let units = texts.units();
    let rows = sorted(procs, view, filter, texts);
    let count = texts
        .text(
            "processes-count",
            &[("count", Value::Number(procs.rows.len() as f64))],
        )
        .unwrap_or_default();
    let memory: u64 = procs.rows.iter().map(|row| row.ws_private).sum();
    // A total of nothing that could be read is a dash, not a 0. Its cells say why.
    let cpu = procs
        .rows
        .iter()
        .filter_map(|row| row.cpu.value().map(|share| share.get()))
        .reduce(|sum, share| sum + share)
        .map_or_else(|| MISSING.to_owned(), |sum| units.share(sum.min(1.)));
    let heads = Sort::COLUMNS
        .iter()
        .map(|(sort, _)| Head {
            sort: *sort,
            label: text(texts, sort.label()),
            heard: text(texts, sort.heard()),
            total: match sort {
                Sort::Cpu => Some(cpu.clone()),
                Sort::Memory => Some(units.bytes(memory)),
                _ => None,
            },
        })
        .collect();
    let chosen = view
        .selected
        .and_then(|id| procs.get(id))
        .filter(|row| matches(row, filter, texts));
    let title = match chosen {
        Some(row) => texts.text(
            "details-title",
            &[
                ("name", Value::Text(texts.name(&row.name).into_owned())),
                ("pid", Value::Text(row.id.pid.to_string())),
                ("size", Value::Text(units.bytes(row.ws_private))),
            ],
        ),
        None => texts.text(
            "details-title-all",
            &[
                ("count", Value::Number(procs.rows.len() as f64)),
                ("size", Value::Text(units.bytes(memory))),
            ],
        ),
    }
    .unwrap_or_default();
    let none = (rows.is_empty() && !filter.trim().is_empty()).then(|| {
        texts
            .text(
                "details-none",
                &[("filter", Value::Text(filter.trim().to_owned()))],
            )
            .unwrap_or_default()
    });
    let rows = rows
        .into_iter()
        .enumerate()
        .map(|(at, row)| Row {
            id: row.id,
            name: texts.name(&row.name).into_owned(),
            cells: cells(texts, row),
            selected: view.selected == Some(row.id),
            top: at == 0 && view.sort.amount(),
        })
        .collect();
    Some(Table {
        title,
        count,
        name: text(texts, Sort::Name.label()),
        heads,
        rows,
        none,
    })
}

/// "4 of 312": how many rows this filter keeps.
pub(crate) fn hits(snapshot: Option<&Snapshot>, filter: &str, texts: &Texts) -> Option<String> {
    let rows = &snapshot?.procs.data.value()?.rows;
    let hits = rows
        .iter()
        .filter(|row| matches(row, filter, texts))
        .count();
    let count = |many: usize| Value::Number(many as f64);
    texts.text(
        "processes-hits",
        &[("hits", count(hits)), ("total", count(rows.len()))],
    )
}

/// The processes from this row on, for the demand: only they get the user read.
pub(crate) fn shown(
    snapshot: Option<&Snapshot>,
    view: &View,
    filter: &str,
    from: usize,
    texts: &Texts,
) -> Vec<ProcId> {
    let Some(procs) = snapshot.and_then(|snapshot| snapshot.procs.data.value()) else {
        return Vec::new();
    };
    let mut ids: Vec<ProcId> = sorted(procs, view, filter, texts)
        .into_iter()
        .skip(from)
        .take(48)
        .map(|row| row.id)
        .collect();
    if let Some(selected) = view.selected
        && !ids.contains(&selected)
    {
        ids.push(selected);
    }
    ids
}

/// The columns after the name that fit in this width, from the start. The name keeps 196 px and the
/// sorted column always stays. Until Details scrolls sideways (`system-pages.md` 1.4), the others
/// leave from the end.
pub(crate) fn fit(width: f32, sort: Sort) -> Vec<Sort> {
    let kept = Sort::COLUMNS
        .iter()
        .find(|(column, _)| *column == sort)
        .map_or(0., |(_, w)| *w);
    let mut room = width - 196. - kept;
    let mut shown = Vec::new();
    for (column, w) in Sort::COLUMNS {
        if column == sort {
            shown.push(column);
        } else if room >= w {
            room -= w;
            shown.push(column);
        } else {
            room = -1.;
        }
    }
    shown
}

#[cfg(test)]
mod tests;

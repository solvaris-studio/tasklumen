//! What the page Processes shows, made from a snapshot (`system.md` 10): a sentence about what is
//! selected, the head of the table with the totals, and the rows by section.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;
use tasklumen_core::model::{
    AppGroup, Column, Eco, GroupId, ProcClass, ProcId, ProcRow, RowRef, Section, Sig, Snapshot,
    Sum, Title, Why,
};
use tasklumen_core::rules::{Arg, ArgName};
use tasklumen_core::shown;
use tasklumen_i18n::{Texts, Units, Value};

use crate::{now::MISSING, spoken};

/// The columns of numbers, in their order on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Measure {
    Processor,
    Memory,
    Disk,
    Network,
    Graphics,
}

impl Measure {
    pub(crate) const ALL: [Self; 5] = [
        Self::Processor,
        Self::Memory,
        Self::Disk,
        Self::Network,
        Self::Graphics,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::Processor => "resource-processor",
            Self::Memory => "resource-memory",
            Self::Disk => "resource-disk",
            Self::Network => "resource-network",
            Self::Graphics => "resource-graphics",
        }
    }

    /// What the probe has to read for it.
    pub(crate) fn column(self) -> Column {
        match self {
            Self::Processor => Column::Cpu,
            Self::Memory => Column::Memory,
            Self::Disk => Column::Disk,
            Self::Network => Column::Network,
            Self::Graphics => Column::Gpu,
        }
    }

    /// The number of a process, in the unit of the column.
    fn of_process(self, row: &ProcRow) -> Sig<f32> {
        match self {
            Self::Processor => row.cpu.map(|cpu| cpu.get()),
            Self::Memory => Sig::Value(row.ws_private as f32),
            Self::Disk => row.disk.map(|disk| disk.total()),
            Self::Network => row.net.map(|net| net.total()),
            Self::Graphics => row.gpu.map(|gpu| gpu.load.get()),
        }
    }

    /// The number of an app, and whether some of its processes could not be read.
    pub(crate) fn of_group(self, group: &AppGroup) -> (Sig<f32>, bool) {
        fn of<T: Copy>(sum: &Sum<T>, get: impl Fn(T) -> f32) -> (Sig<f32>, bool) {
            (sum.value.map(get), sum.partial)
        }
        let sum = &group.sum;
        match self {
            Self::Processor => of(&sum.cpu, |cpu| cpu.get()),
            Self::Memory => (Sig::Value(sum.ws_private as f32), false),
            Self::Disk => of(&sum.disk, |disk| disk.total()),
            Self::Network => of(&sum.net, |net| net.total()),
            Self::Graphics => of(&sum.gpu, |gpu| gpu.load.get()),
        }
    }

    /// The unit that the table writes after the number.
    fn unit(self) -> &'static str {
        match self {
            Self::Processor | Self::Graphics => "%",
            Self::Memory => " GB",
            Self::Disk => " MB/s",
            Self::Network => " Mbps",
        }
    }

    /// As the table writes it (`system.md` 10.5): memory in GB with two decimals, the others with
    /// one, with the decimal mark of the language. Something that is not 0 is never written as 0.
    pub(crate) fn text(self, value: f32, units: Units) -> String {
        if value <= 0. {
            return "0".to_owned();
        }
        let number = |value: f32, decimals| units.number(f64::from(value), decimals);
        match self {
            Self::Processor | Self::Graphics => {
                units.percent(f64::from((value * 100.).max(0.1)), 1)
            }
            Self::Memory => format!("{} GB", number((value / GIB).max(0.01), 2)),
            Self::Disk => format!("{} MB/s", number((value / MIB).max(0.1), 1)),
            Self::Network => format!("{} Mbps", number((value * 8. / 1e6).max(0.1), 1)),
        }
    }
}

const GIB: f32 = 1024. * 1024. * 1024.;
const MIB: f32 = 1024. * 1024.;

/// How the user has set the table up.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct View {
    /// `None`: by name.
    pub(crate) sort: Option<Measure>,
    pub(crate) selected: Option<RowRef>,
    /// Apps whose processes are shown.
    pub(crate) open: HashSet<GroupId>,
    /// What the user typed into the search field (`system.md` 10.7). Empty: no filter.
    pub(crate) filter: String,
}

impl Default for View {
    fn default() -> Self {
        Self {
            sort: Some(Measure::Memory),
            selected: None,
            open: HashSet::new(),
            filter: String::new(),
        }
    }
}

/// One number of a row.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Cell {
    pub(crate) text: String,
    /// From 0 to 1 of the largest app in the list, for the bar. `None`: no bar.
    pub(crate) bar: Option<f32>,
    /// The largest app of the column: written in 700.
    pub(crate) top: bool,
    pub(crate) zero: bool,
    /// Some processes could not be read, so the real number may be higher.
    pub(crate) partial: bool,
    /// Why there is a dash instead of a number.
    pub(crate) why: Option<Why>,
}

impl Row {
    /// The detail as a screen reader says it: "4 processes" for an app, not "(4)". A section counts
    /// its apps, and its number stands alone.
    pub(crate) fn detail_said(&self, texts: &Texts) -> Option<String> {
        let detail = self.detail.as_deref()?;
        let count = detail.strip_prefix('(').and_then(|it| it.strip_suffix(')'));
        let Some(count) = count else {
            return Some(detail.to_owned());
        };
        let processes = count.parse().ok().filter(|_| self.open.is_some());
        processes
            .and_then(|many| texts.text("processes-count", &[("count", Value::Number(many))]))
            .or_else(|| Some(count.to_owned()))
    }
}

impl Cell {
    /// As a screen reader says it: the unit in words, also after a 0, which has none on the screen.
    pub(crate) fn said(&self, head: &Head, texts: &Texts) -> String {
        if let Some(why) = self.why {
            return spoken::unread(texts, &head.name, why);
        }
        let words = if self.zero {
            spoken::aloud(texts, &format!("{}{}", self.text, head.measure.unit()))
        } else {
            spoken::aloud(texts, &self.text)
        };
        if self.partial {
            spoken::at_least(texts, words)
        } else {
            words
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// The name of a section: Apps, Background, Windows.
    Section,
    App,
    /// A process inside an opened app.
    Process,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Row {
    pub(crate) kind: Kind,
    /// What a click selects. `None` for a section.
    pub(crate) id: Option<RowRef>,
    pub(crate) name: String,
    /// The number of processes, a PID or a state.
    pub(crate) detail: Option<String>,
    /// For an app with more than one process: whether they are shown.
    pub(crate) open: Option<bool>,
    pub(crate) cells: Vec<Cell>,
    /// The app of the finding.
    pub(crate) lit: bool,
    pub(crate) selected: bool,
    /// The letters of the name that the filter found: drawn in 700 with a line under them.
    pub(crate) found: Option<Range<usize>>,
}

/// Where a row stands in the tree, for the screen reader (`system.md` 15).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Place {
    /// 1 for the outermost rows.
    pub(crate) level: usize,
    /// From 1, among the rows of the same level under the same row.
    pub(crate) at: usize,
    pub(crate) of: usize,
}

/// The place of every row: a process stands under its app, and an app under its section if the
/// table has sections.
pub(crate) fn places(rows: &[Row]) -> Vec<Place> {
    let sections = rows.iter().any(|row| row.kind == Kind::Section);
    let level = |row: &Row| match row.kind {
        Kind::Section => 1,
        Kind::App => 1 + usize::from(sections),
        Kind::Process => 2 + usize::from(sections),
    };
    places_of(rows.iter().map(level))
}

/// The place of every row of a tree, from the levels of its rows: 1 for the outermost, at most 3.
pub(crate) fn places_of(levels: impl Iterator<Item = usize>) -> Vec<Place> {
    // A row starts new sets for every level under its own.
    let mut counts = [0; 4];
    let mut places: Vec<Place> = levels
        .map(|level| {
            counts[level + 1..].fill(0);
            counts[level] += 1;
            Place {
                level,
                at: counts[level],
                of: 0,
            }
        })
        .collect();
    // Backwards, the last of each set says how many it has.
    let mut last = [None; 4];
    for place in places.iter_mut().rev() {
        let of = *last[place.level].get_or_insert(place.at);
        place.of = of;
        last[place.level + 1..].fill(None);
    }
    places
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Head {
    pub(crate) measure: Measure,
    pub(crate) name: String,
    pub(crate) total: String,
    /// Why the total is a dash.
    pub(crate) why: Option<Why>,
    pub(crate) sorted: bool,
}

impl Head {
    /// The total for a screen reader. Those of Processor and Memory are readings of their own, so
    /// one can be a dash over cells that all have values. Then the head itself says why.
    pub(crate) fn total_said(&self, texts: &Texts) -> String {
        match self.why {
            Some(why) => spoken::unread(texts, &self.name, why),
            None => spoken::aloud(texts, &self.total),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Table {
    /// "Northwind Browser is using 4.1 GB of memory in 23 processes."
    pub(crate) title: String,
    pub(crate) name: String,
    /// "142 processes".
    pub(crate) count: String,
    pub(crate) heads: Vec<Head>,
    pub(crate) rows: Vec<Row>,
    /// While the filter is on: the link under the last hit, "Show all 142 processes".
    pub(crate) show_all: Option<String>,
}

impl Table {
    /// Leaves out the columns for which there is no room. They join in their order; the sorted one,
    /// which is `wide`, always stays (`system.md` 10.3).
    pub(crate) fn fit(&mut self, room: f32, wide: f32, narrow: f32) {
        let sorted = self.heads.iter().any(|head| head.sorted);
        let room = if sorted { room - wide } else { room };
        let others = (room / narrow).max(0.) as usize;
        let mut joined = 0;
        let keep: Vec<bool> = self
            .heads
            .iter()
            .map(|head| {
                joined += usize::from(!head.sorted);
                head.sorted || joined <= others
            })
            .collect();
        let mut at = keep.iter();
        self.heads.retain(|_| at.next() == Some(&true));
        for row in &mut self.rows {
            let mut at = keep.iter();
            row.cells.retain(|_| at.next() == Some(&true));
        }
    }
}

pub(crate) fn table(snapshot: Option<&Snapshot>, view: &View, texts: &Texts) -> Option<Table> {
    let snapshot = snapshot?;
    let procs = snapshot.procs.data.value()?;
    let apps = snapshot.apps.data.value()?;
    let text =
        |id: &str, args: &[(&str, Value)]| texts.text(id, args).unwrap_or_else(|| id.to_owned());
    let count = |n: usize| Value::Number(n as f64);
    // Network per app needs the service. Without it the column would be dashes only.
    let measures: Vec<Measure> = Measure::ALL
        .into_iter()
        .filter(|measure| {
            *measure != Measure::Network
                || apps
                    .iter()
                    .any(|group| group.sum.net.value.value().is_some())
        })
        .collect();
    let lit = snapshot
        .verdict
        .as_deref()
        .filter(|verdict| !verdict.ended)
        .and_then(|verdict| verdict.headline.as_ref())
        .and_then(|finding| match finding.args.get(ArgName::App) {
            Some(Arg::App { group, .. }) => Some(*group),
            _ => None,
        });

    // The scale of each column comes from its largest app.
    let largest = |measure: Measure| {
        apps.iter()
            .filter_map(|group| measure.of_group(group).0.value().copied())
            .fold(0., f32::max)
    };
    let scales: Vec<f32> = measures.iter().map(|measure| largest(*measure)).collect();
    let cell = |at: usize, value: (Sig<f32>, bool), bar: bool| {
        let measure = measures[at];
        match value.0 {
            Sig::Value(number) => Cell {
                text: measure.text(number, texts.units()),
                bar: (bar && scales[at] > 0.).then(|| (number / scales[at]).clamp(0., 1.)),
                top: number > 0. && number >= scales[at],
                zero: number <= 0.,
                partial: value.1,
                why: None,
            },
            Sig::Unavailable(why) => Cell {
                text: MISSING.to_owned(),
                bar: None,
                top: false,
                zero: false,
                partial: false,
                why: Some(why),
            },
        }
    };
    let key = |value: (Sig<f32>, bool)| value.0.value().copied().unwrap_or(-1.);
    let query = view.filter.trim();
    let filtering = !query.is_empty();
    let hit = |group: &AppGroup| filter(query, group, procs, texts);

    let mut rows = Vec::new();
    for (section, id) in [
        (Section::App, "processes-group-apps"),
        (Section::Background, "processes-group-background"),
        (Section::Windows, "processes-group-windows"),
    ] {
        let mut groups: Vec<&AppGroup> = apps
            .iter()
            .filter(|group| group.section == section)
            .filter(|group| !filtering || hit(group).is_some())
            .collect();
        if groups.is_empty() {
            continue;
        }
        match view.sort {
            Some(measure) => {
                groups.sort_by(|a, b| key(measure.of_group(b)).total_cmp(&key(measure.of_group(a))))
            }
            None => groups.sort_by_key(|group| texts.title(&group.title).to_lowercase()),
        }
        rows.push(Row {
            kind: Kind::Section,
            id: None,
            name: text(id, &[]),
            detail: Some(format!("({})", groups.len())),
            open: None,
            cells: Vec::new(),
            lit: false,
            selected: false,
            found: None,
        });
        for group in groups {
            let members = group.members.len();
            // While filtering, every app is closed.
            let open = !filtering && view.open.contains(&group.id);
            let id = RowRef::App(group.id);
            rows.push(Row {
                kind: Kind::App,
                id: Some(id),
                name: texts.title(&group.title),
                detail: state(group, procs, texts)
                    .or_else(|| (members > 1).then(|| format!("({members})"))),
                open: (members > 1).then_some(open),
                cells: (0..measures.len())
                    .map(|at| cell(at, measures[at].of_group(group), true))
                    .collect(),
                lit: lit == Some(group.id),
                selected: view.selected == Some(id),
                found: hit(group).flatten(),
            });
            if open {
                let mut members: Vec<&ProcRow> = group
                    .members
                    .iter()
                    .filter_map(|member| procs.get(*member))
                    .collect();
                if let Some(measure) = view.sort {
                    members.sort_by(|a, b| {
                        key((measure.of_process(b), false))
                            .total_cmp(&key((measure.of_process(a), false)))
                    });
                }
                for member in members {
                    let id = RowRef::Process(member.id);
                    rows.push(Row {
                        kind: Kind::Process,
                        id: Some(id),
                        name: texts.name(&member.name).into_owned(),
                        detail: Some(format!("PID {}", member.id.pid)),
                        open: None,
                        cells: (0..measures.len())
                            .map(|at| cell(at, (measures[at].of_process(member), false), true))
                            .collect(),
                        lit: false,
                        selected: view.selected == Some(id),
                        found: None,
                    });
                }
            }
        }
    }

    let heads = measures
        .iter()
        .map(|measure| {
            let total: Sig<f32> = match measure {
                Measure::Processor => snapshot.cpu.read(|cpu| cpu.total.map(|total| total.get())),
                Measure::Memory => snapshot
                    .mem
                    .read(|mem| Sig::Value(mem.total.saturating_sub(mem.available) as f32)),
                _ => apps
                    .iter()
                    .map(|group| measure.of_group(group).0)
                    .reduce(|sum, one| match (sum, one) {
                        (Sig::Value(sum), Sig::Value(one)) => Sig::Value(sum + one),
                        (Sig::Value(some), _) | (_, Sig::Value(some)) => Sig::Value(some),
                        (missing, _) => missing,
                    })
                    .unwrap_or(Sig::Unavailable(Why::NotSampledYet)),
            };
            Head {
                measure: *measure,
                name: text(measure.name(), &[]),
                total: total.value().map_or(MISSING.to_owned(), |total| {
                    measure.text(*total, texts.units())
                }),
                why: total.why(),
                sorted: view.sort == Some(*measure),
            }
        })
        .collect();

    let size = |bytes: u64| Value::Text(texts.units().bytes(bytes));
    let title = match view.selected {
        Some(RowRef::App(id)) if let Some(group) = apps.group(id) => text(
            "processes-selected",
            &[
                ("count", count(group.members.len())),
                ("app", Value::Text(texts.title(&group.title))),
                ("size", size(group.sum.ws_private)),
            ],
        ),
        Some(RowRef::Process(id)) if let Some(row) = procs.get(id) => text(
            "processes-selected-one",
            &[
                ("name", Value::Text(texts.name(&row.name).into_owned())),
                ("pid", Value::Number(f64::from(row.id.pid))),
                ("size", size(row.ws_private)),
            ],
        ),
        _ if filtering => text(
            "processes-found",
            &[
                ("count", count(hits(&rows, apps))),
                ("text", Value::Text(query.to_owned())),
            ],
        ),
        _ => {
            let memory: u64 = procs.rows.iter().map(|row| row.ws_private).sum();
            text(
                "processes-none",
                &[("count", count(procs.rows.len())), ("size", size(memory))],
            )
        }
    };
    let total = procs.rows.len();
    Some(Table {
        title,
        name: text("processes-name", &[]),
        count: if filtering {
            text(
                "processes-hits",
                &[("hits", count(hits(&rows, apps))), ("total", count(total))],
            )
        } else {
            text("processes-count", &[("count", count(total))])
        },
        heads,
        rows,
        show_all: filtering.then(|| text("processes-show-all", &[("count", count(total))])),
    })
}

/// The processes of the apps in the table.
fn hits(rows: &[Row], apps: &tasklumen_core::model::AppTable) -> usize {
    rows.iter()
        .filter_map(|row| match row.id {
            Some(RowRef::App(id)) => apps.group(id).map(|group| group.members.len()),
            _ => None,
        })
        .sum()
}

/// Whether the filter keeps an app: by its name, its publisher, the name of one of its processes
/// or a PID. `Some(None)`: kept, but its own name does not show the letters.
fn filter(
    query: &str,
    group: &AppGroup,
    procs: &tasklumen_core::model::ProcSnapshot,
    texts: &Texts,
) -> Option<Option<Range<usize>>> {
    if query.is_empty() {
        return Some(None);
    }
    if let Some(found) = find_in_title(&group.title, query, texts) {
        return Some(found);
    }
    let digits = query.chars().all(|letter| letter.is_ascii_digit());
    let other = group
        .publisher
        .as_deref()
        .is_some_and(|publisher| find(publisher, query).is_some())
        || group.members.iter().any(|id| {
            (digits && id.pid.to_string().starts_with(query))
                || procs
                    .get(*id)
                    .is_some_and(|row| find_in_name(&row.name, query, texts).is_some())
        });
    other.then_some(None)
}

/// Where `query` is in `text`, whatever the case of the letters. The range is in bytes of `text`.
pub(crate) fn find(text: &str, query: &str) -> Option<Range<usize>> {
    let query: Vec<char> = query.chars().flat_map(char::to_lowercase).collect();
    if query.is_empty() {
        return None;
    }
    text.char_indices().find_map(|(start, _)| {
        let mut need = query.as_slice();
        let mut end = start;
        for (offset, letter) in text[start..].char_indices() {
            if need.is_empty() {
                break;
            }
            let lower: Vec<char> = letter.to_lowercase().collect();
            need = need.strip_prefix(lower.as_slice())?;
            end = start + offset + letter.len_utf8();
        }
        need.is_empty().then_some(start..end)
    })
}

/// Where `query` is in a name that somebody else chose, as it is shown. `Some(None)`: only in the whole
/// name. The middle of a long one is not shown, and what stands there is found too.
pub(crate) fn find_in_name(raw: &str, query: &str, texts: &Texts) -> Option<Option<Range<usize>>> {
    let name = texts.name(raw);
    if let Some(found) = find(&name, query) {
        return Some(Some(found));
    }
    // Nearly every name is shown as it is, and then there is nothing more to look into.
    let in_all_of_it =
        *name != *raw && (find(raw, query).is_some() || find(&shown::line(raw), query).is_some());
    in_all_of_it.then_some(None)
}

/// The same for the title of an app.
pub(crate) fn find_in_title(
    title: &Title,
    query: &str,
    texts: &Texts,
) -> Option<Option<Range<usize>>> {
    match title {
        Title::Name(raw) | Title::ServiceHost(raw) => find_in_name(raw, query, texts),
        Title::SharedHost(_) | Title::VirtualMachines => find(&texts.title(title), query).map(Some),
    }
}

/// "Not responding", "Paused" or "Efficiency mode", if all of the app is in that state.
fn state(
    group: &AppGroup,
    procs: &tasklumen_core::model::ProcSnapshot,
    texts: &Texts,
) -> Option<String> {
    use tasklumen_core::model::{Eco, ProcState};
    let lead = procs.get(group.lead)?;
    let id = match (lead.state, lead.eco) {
        (ProcState::NotResponding, _) => "processes-state-not-responding",
        (ProcState::Suspended, _) => "processes-state-paused",
        (_, Sig::Value(Eco::EfficiencyMode)) => "processes-state-efficiency",
        _ => return None,
    };
    texts.text(id, &[])
}

/// What the selected row allows (`system.md` 10.1).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Target {
    pub(crate) name: String,
    /// The processes it is made of: all of an app, or one.
    pub(crate) ids: Vec<ProcId>,
    /// It has a window of this user that can be asked to close.
    pub(crate) closable: bool,
    /// A part of Windows: it is not offered to end it.
    pub(crate) windows: bool,
    /// Also what it started, so programs with other names: the question says how many end.
    pub(crate) with_started: bool,
}

pub(crate) fn target(
    snapshot: Option<&Snapshot>,
    selected: RowRef,
    texts: &Texts,
) -> Option<Target> {
    let snapshot = snapshot?;
    let apps = snapshot.apps.data.value()?;
    let procs = snapshot.procs.data.value()?;
    let of = |group: &AppGroup| {
        (
            group.closable == Sig::Value(true) && group.section != Section::Windows,
            group.section == Section::Windows,
        )
    };
    match selected {
        RowRef::App(id) => {
            let group = apps.group(id)?;
            let (closable, windows) = of(group);
            // The process that gives the app its name ends last: it may take the others along.
            let mut ids: Vec<ProcId> = group
                .members
                .iter()
                .copied()
                .filter(|id| *id != group.lead)
                .collect();
            ids.push(group.lead);
            Some(Target {
                name: texts.title(&group.title),
                ids,
                closable,
                windows,
                with_started: false,
            })
        }
        RowRef::Process(id) => {
            let row = procs.get(id)?;
            let (closable, windows) = apps.group(row.group).map_or((false, true), of);
            Some(Target {
                name: texts.name(&row.name).into_owned(),
                ids: vec![id],
                closable,
                windows,
                with_started: false,
            })
        }
    }
}

/// The question before a target is ended. A single process also shows its number: others can have the
/// same name.
pub(crate) fn end_title(target: &Target, texts: &Texts) -> String {
    let app = ("app", Value::Text(target.name.clone()));
    match target.ids.as_slice() {
        [id] => {
            let pid = ("pid", Value::Text(id.pid.to_string()));
            texts.text("end-title-one", &[app, pid])
        }
        _ => texts.text("end-title", &[app]),
    }
    .unwrap_or_default()
}

/// What is lost when the target is ended. With all that it started, how many processes that are.
pub(crate) fn end_reason(target: &Target, texts: &Texts) -> String {
    let word = |id: &str| texts.text(id, &[]).unwrap_or_default();
    if !target.with_started {
        return word(if target.windows {
            "end-text-windows"
        } else {
            "end-text"
        });
    }
    let count = [("count", Value::Number(target.ids.len() as f64))];
    let all = texts.text("end-text-started", &count).unwrap_or_default();
    if target.windows {
        format!("{} {all}", word("end-text-windows"))
    } else {
        all
    }
}

/// What the menu of a row offers for what is selected (`system.md` 10.6).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Offer {
    pub(crate) target: Target,
    /// What "End task and everything it started" ends: the processes that it started, and those
    /// that these started, the last started first; then the target. `None` if it started nothing.
    /// Tasklumen and what it started stay: whoever ends Windows Explorer with all of it wants to see
    /// what came of it.
    pub(crate) tree: Option<Target>,
    /// The processes whose efficiency mode can be changed from here.
    pub(crate) eco: Vec<ProcId>,
    /// The entry turns efficiency mode on; off if all of them have it already.
    pub(crate) eco_on: bool,
    /// The program file of the app, or of the process.
    pub(crate) file: Option<Arc<str>>,
    /// The name and the PID, with a tab between them.
    pub(crate) copy: String,
}

/// `own`: the process of Tasklumen.
pub(crate) fn offer(
    snapshot: Option<&Snapshot>,
    selected: RowRef,
    own: Option<ProcId>,
    texts: &Texts,
) -> Option<Offer> {
    let target = target(snapshot, selected, texts)?;
    let snapshot = snapshot?;
    let procs = snapshot.procs.data.value()?;
    let apps = snapshot.apps.data.value()?;
    let lead = *target.ids.last()?;

    let mut children: HashMap<ProcId, Vec<ProcId>> = HashMap::new();
    for row in &procs.rows {
        if let Some(parent) = row.parent {
            children.entry(parent).or_default().push(row.id);
        }
    }
    let group_of = |id: ProcId| procs.get(id).map(|row| row.group);
    let own_group = own.and_then(group_of);
    let is_own = |id: ProcId| Some(id) == own || (own_group.is_some() && group_of(id) == own_group);
    let mut started: Vec<ProcId> = Vec::new();
    let mut next = if target.ids.iter().any(|id| is_own(*id)) {
        Vec::new()
    } else {
        target.ids.clone()
    };
    while let Some(id) = next.pop() {
        for child in children.get(&id).into_iter().flatten() {
            if !target.ids.contains(child) && !started.contains(child) && !is_own(*child) {
                started.push(*child);
                next.push(*child);
            }
        }
    }
    let tree = (!started.is_empty()).then(|| {
        started.reverse();
        Target {
            ids: started
                .into_iter()
                .chain(target.ids.iter().copied())
                .collect(),
            // Other programs would be asked too, and nothing would say so.
            closable: false,
            with_started: true,
            ..target.clone()
        }
    });

    let windows = |row: &ProcRow| {
        apps.group(row.group)
            .is_none_or(|group| group.section == Section::Windows)
    };
    let eco: Vec<&ProcRow> = target
        .ids
        .iter()
        .filter_map(|id| procs.get(*id))
        .filter(|row| {
            row.class == ProcClass::Program && row.critical == Sig::Value(false) && !windows(row)
        })
        .collect();
    // Only what is known counts: efficiency mode is read for the rows on the screen.
    let known: Vec<Eco> = eco
        .iter()
        .filter_map(|row| row.eco.value().copied())
        .collect();
    let eco_on = known.is_empty() || known.iter().any(|eco| *eco != Eco::EfficiencyMode);
    let file = procs
        .get(lead)
        .and_then(|row| row.slow.as_ref())
        .and_then(|slow| slow.path.value().cloned());
    let copy = format!("{}\t{}", target.name, lead.pid);
    Some(Offer {
        eco: eco.iter().map(|row| row.id).collect(),
        eco_on,
        file,
        copy,
        tree,
        target,
    })
}

/// The processes that the table needs the expensive columns for: those of opened apps, and the
/// one that gives the selected app its name, for its program file.
pub(crate) fn shown(snapshot: Option<&Snapshot>, view: &View) -> Vec<ProcId> {
    let Some(apps) = snapshot.and_then(|snapshot| snapshot.apps.data.value()) else {
        return Vec::new();
    };
    let selected = match view.selected {
        Some(RowRef::App(id)) => apps.group(id).map(|group| group.lead),
        Some(RowRef::Process(id)) => Some(id),
        None => None,
    };
    view.open
        .iter()
        .filter_map(|id| apps.group(*id))
        .flat_map(|group| group.members.iter().copied())
        .chain(selected)
        .collect()
}

#[cfg(test)]
mod tests;

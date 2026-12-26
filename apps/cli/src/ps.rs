//! `tl ps`: what the apps on this PC use now, or each of their processes.

mod json;
mod text;
mod tree;

use crate::{measure::start, output};
use anyhow::Context;
use std::{
    io,
    process::ExitCode,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};
use tasklumen_core::model::{
    Column, ColumnSet, Demand, GroupSum, Page, ProbeSource, Sig, Snapshot, Sum, Surface,
};
use tasklumen_i18n::Texts;

/// What an app or a process can use, in the order of the columns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Use {
    Processor,
    Memory,
    Disk,
    Network,
    Graphics,
}

impl Use {
    pub(crate) const ALL: [Self; 5] = [
        Self::Processor,
        Self::Memory,
        Self::Disk,
        Self::Network,
        Self::Graphics,
    ];

    /// As it is typed, and as scripts read it.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Processor => "cpu",
            Self::Memory => "memory",
            Self::Disk => "disk",
            Self::Network => "network",
            Self::Graphics => "gpu",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|what| what.name() == name)
    }

    fn column(self) -> Column {
        match self {
            Self::Processor => Column::Cpu,
            Self::Memory => Column::Memory,
            Self::Disk => Column::Disk,
            Self::Network => Column::Network,
            Self::Graphics => Column::Gpu,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Options {
    /// The line that uses the most of this comes first.
    pub(crate) sort: Use,
    /// At most so many lines. `None`: all of them.
    pub(crate) top: Option<usize>,
    /// Each process instead of the apps.
    pub(crate) processes: bool,
    /// Each process below the one that started it. Only together with `processes`.
    pub(crate) tree: bool,
    pub(crate) json: bool,
}

/// How much of one thing is used.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Amount {
    /// A share from 0 to 1, bytes, or bytes per second. `None`: it could not be read.
    value: Option<f64>,
    /// Some processes of the app could not be read, so it may be more.
    partial: bool,
}

/// An app with all its processes, or one process.
#[derive(Clone, Debug, PartialEq)]
struct Line {
    name: String,
    pids: Vec<u32>,
    /// The process that started this one, if it still runs. An app has none.
    parent: Option<u32>,
    /// So many lines of a tree are above this one, up to the one at the edge.
    depth: usize,
    /// In the order of [`Use::ALL`].
    amounts: [Amount; 5],
}

impl Line {
    fn of(&self, what: Use) -> Amount {
        self.amounts[what as usize]
    }
}

struct Table {
    lines: Vec<Line>,
    /// So many more there are.
    more: usize,
    processes: bool,
    /// When it was measured, in seconds since 1970, UTC.
    unix_s: i64,
}

pub(crate) fn run(options: &Options) -> anyhow::Result<ExitCode> {
    let texts = output::texts(options.json);
    let found = measure(options, &texts)?;
    let words = if options.json {
        json::of(&found)?
    } else {
        text::of(&found, &texts)
    };
    output::print(&words).context("The answer could not be written")?;
    Ok(ExitCode::SUCCESS)
}

/// The answer for an assistant: the fields of `--json`, with long names cut.
pub(crate) fn answer(options: &Options) -> anyhow::Result<String> {
    Ok(json::of(&measure(options, &Texts::english())?)?)
}

fn measure(options: &Options, texts: &Texts) -> anyhow::Result<Table> {
    let snapshot = read().context("This PC could not be measured")?;
    table(&snapshot, options, texts).context("The processes of this PC could not be read")
}

/// Between two looks at what has been read.
const PAUSE: Duration = Duration::from_millis(100);
/// After this, what could not be read stays missing. Some PCs have no graphics card to read.
const LONGEST: Duration = Duration::from_secs(5);

/// Most of it is a speed, so it takes two readings.
fn read() -> io::Result<Arc<Snapshot>> {
    let columns = Use::ALL.map(Use::column);
    let probe = start(Demand {
        surface: Surface::Visible,
        page: Page::Processes,
        columns: ColumnSet::of(&columns).with(Column::Name),
        ..Demand::none()
    })?;
    let begin = Instant::now();
    loop {
        thread::sleep(PAUSE);
        let is_late = begin.elapsed() >= LONGEST;
        match probe.latest() {
            Some(snapshot) if is_late || is_complete(&snapshot) => return Ok(snapshot),
            None if is_late => return Err(io::ErrorKind::TimedOut.into()),
            _ => {}
        }
    }
}

/// Whether everything has been read that this PC has. The network of an app needs the optional
/// service, so nobody waits for it.
fn is_complete(snapshot: &Snapshot) -> bool {
    let Some(apps) = snapshot.apps.data.value() else {
        return false;
    };
    let has = |is_there: fn(&GroupSum) -> bool| apps.iter().any(|app| is_there(&app.sum));
    // Some versions of Windows count the disk of a process wrong, and some PCs have no graphics card.
    let no_disk = snapshot.caps.disk_counters == Sig::Value(false);
    let no_card = snapshot.gpus.data.value().is_some_and(|all| all.is_empty());
    // At first the apps are guessed from the names of their processes. There is always one that has
    // only just started.
    let guessed = apps.iter().filter(|app| app.provisional).count();
    guessed * 10 <= apps.len()
        && has(|sum| sum.cpu.value.value().is_some())
        && (no_disk || has(|sum| sum.disk.value.value().is_some()))
        && (no_card || has(|sum| sum.gpu.value.value().is_some()))
}

fn table(snapshot: &Snapshot, options: &Options, texts: &Texts) -> Option<Table> {
    let apps = snapshot.apps.data.value()?;
    let procs = snapshot.procs.data.value()?;
    let mut lines: Vec<Line> = if options.processes {
        let members = apps.iter().flat_map(|app| &app.members);
        let rows = members.filter_map(|id| procs.get(*id));
        rows.map(|row| Line {
            name: texts.name(&row.name).into_owned(),
            pids: vec![row.id.pid],
            parent: row.parent.map(|parent| parent.pid),
            depth: 0,
            amounts: [
                one(row.cpu, |cpu| cpu.get()),
                all_of_it(row.ws_private),
                one(row.disk, |disk| disk.total()),
                one(row.net, |net| net.total()),
                one(row.gpu, |gpu| gpu.load.get()),
            ],
        })
        .collect()
    } else {
        let lines = apps.iter().map(|app| Line {
            name: texts.title(&app.title),
            pids: app.members.iter().map(|id| id.pid).collect(),
            parent: None,
            depth: 0,
            amounts: [
                sum(&app.sum.cpu, |cpu| cpu.get()),
                all_of_it(app.sum.ws_private),
                sum(&app.sum.disk, |disk| disk.total()),
                sum(&app.sum.net, |net| net.total()),
                sum(&app.sum.gpu, |gpu| gpu.load.get()),
            ],
        });
        lines.collect()
    };
    // What could not be read comes last, and lines that use the same are in the order of their names.
    let key = |line: &Line| line.of(options.sort).value.unwrap_or(-1.);
    lines.sort_by(|a, b| {
        let by_name = || a.name.to_lowercase().cmp(&b.name.to_lowercase());
        key(b).total_cmp(&key(a)).then_with(by_name)
    });
    if options.tree {
        lines = tree::of(lines, options.sort);
    }
    let found = lines.len();
    lines.truncate(options.top.unwrap_or(found));
    Some(Table {
        more: found - lines.len(),
        lines,
        processes: options.processes,
        unix_s: snapshot.unix_s,
    })
}

fn one<T>(value: Sig<T>, get: impl Fn(T) -> f32) -> Amount {
    Amount {
        value: value.into_value().map(|value| get(value).into()),
        partial: false,
    }
}

fn sum<T: Copy>(sum: &Sum<T>, get: impl Fn(T) -> f32) -> Amount {
    Amount {
        partial: sum.partial,
        ..one(sum.value, get)
    }
}

fn all_of_it(bytes: u64) -> Amount {
    Amount {
        value: Some(bytes as f64),
        partial: false,
    }
}

#[cfg(test)]
mod tests;

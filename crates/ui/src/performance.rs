//! What the page Performance shows (`system.md` 11, `proof.md` 11): the list of devices, the sentence
//! about the open one, its charts over the last minute, and what belongs to it. A snapshot holds one
//! moment, so the view keeps the numbers of the last minute itself, and only these numbers.

use std::collections::VecDeque;
use tasklumen_core::model::{
    DiskId, DiskSample, GpuId, GpuKind, Media, NicId, PerfView, Ratio, Section, Sig, SignalId,
    Snapshot, Statics, Why,
};
use tasklumen_core::rules::{Arg, Args, RuleId, Standing, Thresholds};
use tasklumen_i18n::{Sentence, Texts, Units, Value};

use crate::now::{self, MISSING, app_of};
use crate::processes::Measure;

/// Columns in the chart of one minute.
pub(crate) const SECONDS: usize = 60;
const MB: f64 = 1024. * 1024.;
const GB: f64 = MB * 1024.;

/// The numbers of one second that the charts need.
#[derive(Clone, Debug, Default, PartialEq)]
struct Moment {
    second: u64,
    cpu: Option<f32>,
    lps: Vec<f32>,
    /// Bytes of memory in use.
    used: Option<f32>,
    /// Active share, read and written bytes per second.
    disks: Vec<(DiskId, [Option<f32>; 3])>,
    /// Received and sent bits per second.
    nics: Vec<(NicId, [Option<f32>; 2])>,
    /// Load, and bytes of its own memory in use.
    gpus: Vec<(GpuId, [Option<f32>; 2])>,
}

/// The last minute, one moment for each second that was read.
#[derive(Clone, Debug, Default)]
pub(crate) struct Recent {
    moments: VecDeque<Moment>,
}

fn sig(value: &Sig<f32>) -> Option<f32> {
    value.value().copied()
}

impl Recent {
    /// Takes the numbers of a snapshot. A second that is already there is not taken again.
    pub(crate) fn push(&mut self, snapshot: &Snapshot) {
        let second = snapshot.at.0 / 1000;
        if self
            .moments
            .back()
            .is_some_and(|last| last.second >= second)
        {
            return;
        }
        let cpu = snapshot.cpu.get();
        let moment = Moment {
            second,
            cpu: cpu
                .and_then(|cpu| cpu.total.value())
                .map(|total| total.get()),
            lps: cpu
                .and_then(|cpu| cpu.per_lp.value())
                .map(|lps| lps.iter().map(|lp| lp.get()).collect())
                .unwrap_or_default(),
            used: snapshot
                .mem
                .get()
                .map(|mem| mem.total.saturating_sub(mem.available) as f32),
            disks: snapshot
                .disks
                .get()
                .map(|disks| {
                    disks
                        .iter()
                        .map(|disk| {
                            let active = disk.active.value().map(|active| active.get());
                            (disk.id, [active, sig(&disk.read), sig(&disk.write)])
                        })
                        .collect()
                })
                .unwrap_or_default(),
            nics: snapshot
                .nics
                .get()
                .map(|nics| {
                    let bits = |bytes: &Sig<f32>| sig(bytes).map(|bytes| bytes * 8.);
                    nics.iter()
                        .map(|nic| (nic.id, [bits(&nic.rx), bits(&nic.tx)]))
                        .collect()
                })
                .unwrap_or_default(),
            gpus: snapshot
                .gpus
                .get()
                .map(|gpus| {
                    gpus.iter()
                        .map(|gpu| {
                            let load = gpu.load.value().map(|load| load.get());
                            let used = gpu.dedicated.value().map(|used| *used as f32);
                            (gpu.id, [load, used])
                        })
                        .collect()
                })
                .unwrap_or_default(),
        };
        while self
            .moments
            .front()
            .is_some_and(|first| first.second + SECONDS as u64 <= second)
        {
            self.moments.pop_front();
        }
        self.moments.push_back(moment);
    }

    /// The minute up to the newest second, oldest first. `None` where nothing was read.
    fn series(&self, get: impl Fn(&Moment) -> Option<f32>) -> Vec<Option<f32>> {
        let mut values = vec![None; SECONDS];
        let Some(newest) = self.moments.back().map(|last| last.second) else {
            return values;
        };
        for moment in &self.moments {
            let age = (newest - moment.second) as usize;
            if age < SECONDS {
                values[SECONDS - 1 - age] = get(moment);
            }
        }
        values
    }

    /// The highest load of each logical processor in the last minute.
    fn highest_lps(&self) -> Vec<f32> {
        let mut highest: Vec<f32> = Vec::new();
        for moment in &self.moments {
            if highest.len() < moment.lps.len() {
                highest.resize(moment.lps.len(), 0.);
            }
            for (high, load) in highest.iter_mut().zip(&moment.lps) {
                *high = high.max(*load);
            }
        }
        highest
    }
}

/// One device in the list at the start of the page.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Entry {
    pub(crate) view: PerfView,
    pub(crate) name: String,
    /// One line, or two for an adapter: received and sent.
    pub(crate) reading: String,
    /// The tube, from 0 to 1. `None`: no reading, only the frame.
    pub(crate) fill: Option<f32>,
    pub(crate) lit: bool,
    /// What the screen reader says of it (`system.md` 15): "Memory, 97%, 15.5 GB of 16.0 GB".
    pub(crate) heard: String,
}

fn text(texts: &Texts, id: &str) -> String {
    texts.text(id, &[]).unwrap_or_else(|| id.to_owned())
}

/// The words for a reason why a value is missing (`system.md` 12).
pub(crate) fn why(texts: &Texts, why: Why) -> String {
    text(
        texts,
        match why {
            Why::NotSampledYet => "missing-not-sampled",
            Why::NotSupported => "missing-not-supported",
            Why::NeedsService => "missing-needs-service",
            Why::AccessDenied => "missing-access-denied",
            Why::SourceFailed => "missing-source-failed",
            Why::Paused => "missing-paused",
        },
    )
}

/// What the screen reader says of one value (`system.md` 15): "Processor, 62%", or "Temperature
/// cannot be read, not available on this PC" where the page draws a dash.
fn heard(texts: &Texts, name: &str, value: Result<&str, Why>) -> String {
    let name = Value::Text(name.to_owned());
    let words = match value {
        Ok(value) => {
            let value = Value::Text(value.to_owned());
            texts.text("a11y-reading", &[("resource", name), ("value", value)])
        }
        Err(reason) => {
            let why = Value::Text(within(&self::why(texts, reason)));
            match reason {
                Why::NotSupported | Why::NeedsService | Why::AccessDenied => {
                    texts.text("a11y-missing", &[("reading", name), ("why", why)])
                }
                // These say by themselves that there is no value: "Temperature, measuring".
                Why::NotSampledYet | Why::SourceFailed | Why::Paused => {
                    texts.text("a11y-reading", &[("resource", name), ("value", why)])
                }
            }
        }
    };
    words.unwrap_or_default()
}

/// Words that begin a line, as they stand within one. Names keep their capital.
fn within(words: &str) -> String {
    let mut letters = words.chars();
    match letters.next() {
        Some(first)
            if !["Windows", "Tasklumen"]
                .iter()
                .any(|name| words.starts_with(name)) =>
        {
            first.to_lowercase().chain(letters).collect()
        }
        _ => words.to_owned(),
    }
}

/// What the screen reader says of one reading over time (`system.md` 15): "Speed in the last minute.
/// Now 62%, lowest 60%, highest 100%." A time without any reading says so, and is never zero.
///
/// `now`: the newest one, as it is drawn. `limit`: the mark, if there is one.
pub(crate) fn heard_series(
    texts: &Texts,
    title: String,
    values: &[Option<f32>],
    now: Option<String>,
    limit: Option<String>,
    write: impl Fn(f32) -> String,
) -> String {
    let known = || values.iter().flatten().copied();
    let title = ("title", Value::Text(title));
    let (Some(low), Some(high)) = (known().reduce(f32::min), known().reduce(f32::max)) else {
        return texts.text("a11y-series-none", &[title]).unwrap_or_default();
    };
    let now = now.unwrap_or_else(|| text(texts, "a11y-no-reading"));
    let mut args = vec![
        title,
        ("now", Value::Text(now)),
        ("low", Value::Text(write(low))),
        ("high", Value::Text(write(high))),
    ];
    let id = if let Some(limit) = limit {
        args.push(("limit", Value::Text(limit)));
        "a11y-series-limit"
    } else {
        "a11y-series"
    };
    texts.text(id, &args).unwrap_or_default()
}

/// The drive letter of a disk, "C:", or its number if it has none.
fn drive(snapshot: &Snapshot, id: DiskId) -> String {
    snapshot
        .vols
        .get()
        .and_then(|vols| {
            let mut letters: Vec<char> = vols
                .iter()
                .filter(|vol| vol.disk == Some(id))
                .map(|vol| vol.letter)
                .collect();
            letters.sort_unstable();
            letters.first().map(|letter| format!("{letter}:"))
        })
        .unwrap_or_else(|| id.number.to_string())
}

fn nic_name(statics: &Statics, texts: &Texts, id: NicId) -> String {
    statics.nics.iter().find(|nic| nic.id == id).map_or_else(
        || text(texts, "resource-network"),
        |nic| texts.name(&nic.name).into_owned(),
    )
}

fn gpu_name(statics: &Statics, texts: &Texts, id: GpuId) -> String {
    statics
        .gpus
        .iter()
        .find(|gpu| gpu.id == id)
        .and_then(|gpu| gpu.name.value().map(|name| texts.name(name).into_owned()))
        .unwrap_or_else(|| text(texts, "resource-graphics"))
}

/// The name of a device, as the list and its sentence write it.
pub(crate) fn name(
    view: PerfView,
    snapshot: &Snapshot,
    statics: &Statics,
    texts: &Texts,
) -> String {
    match view {
        PerfView::Cpu => text(texts, "resource-processor"),
        PerfView::Memory => text(texts, "resource-memory"),
        PerfView::Disk(id) => texts
            .text(
                "device-disk",
                &[("drive", Value::Text(drive(snapshot, id)))],
            )
            .unwrap_or_else(|| drive(snapshot, id)),
        PerfView::Nic(id) => nic_name(statics, texts, id),
        PerfView::Gpu(id) => gpu_name(statics, texts, id),
    }
}

pub(crate) fn standing(snapshot: &Snapshot, view: PerfView) -> Option<Standing> {
    snapshot.verdict.as_ref()?.standing(view)
}

/// Whether the list has this disk: it is a fixed one, or it has a drive letter.
pub(crate) fn lists(snapshot: &Snapshot, disk: &DiskSample) -> bool {
    let letters = || {
        let vols = snapshot.vols.get();
        vols.is_some_and(|vols| vols.iter().any(|vol| vol.disk == Some(disk.id)))
    };
    disk.fixed || letters()
}

/// The devices that have a reading now: processor, memory, every fixed disk and every disk with a
/// drive letter, every adapter, every graphics card.
pub(crate) fn entries(snapshot: Option<&Snapshot>, statics: &Statics, texts: &Texts) -> Vec<Entry> {
    let Some(snapshot) = snapshot else {
        return Vec::new();
    };
    let units = texts.units();
    let entry = |view: PerfView, reading: Result<String, Why>, fill: Option<f32>| {
        let name = name(view, snapshot, statics, texts);
        Entry {
            view,
            heard: heard(texts, &name, reading.as_deref().map_err(|why| *why)),
            name,
            reading: reading.unwrap_or_else(|_| MISSING.to_owned()),
            fill: fill.map(|fill| fill.clamp(0., 1.)),
            lit: false,
        }
    };
    let share = |view: PerfView, value: Sig<Ratio>| {
        let value = value.map(Ratio::get).into_result();
        entry(view, value.map(|value| units.share(value)), value.ok())
    };
    let mut entries = vec![share(PerfView::Cpu, snapshot.cpu.read(|cpu| cpu.total))];
    entries.push(match snapshot.mem.data.as_ref().into_result() {
        Ok(mem) => {
            let used = mem.total.saturating_sub(mem.available);
            let fill = (mem.total > 0).then(|| used as f32 / mem.total as f32);
            let (value, total) = (units.bytes(used), units.bytes(mem.total));
            let mut memory = entry(PerfView::Memory, Ok(format!("{value} / {total}")), fill);
            if let Some(fill) = fill {
                let args = [
                    ("resource", Value::Text(memory.name.clone())),
                    ("pct", Value::Text(units.share(fill))),
                    ("value", Value::Text(value)),
                    ("total", Value::Text(total)),
                ];
                memory.heard = texts.text("a11y-reading-of", &args).unwrap_or_default();
            }
            memory
        }
        Err(why) => entry(PerfView::Memory, Err(why), None),
    });
    for disk in snapshot.disks.get().into_iter().flatten() {
        if lists(snapshot, disk) {
            entries.push(share(PerfView::Disk(disk.id), disk.active));
        }
    }
    for nic in snapshot.nics.get().into_iter().flatten() {
        let (rx, tx) = (
            sig(&nic.rx).map(|rx| rx * 8.),
            sig(&nic.tx).map(|tx| tx * 8.),
        );
        let fill = nic.link.value().and_then(|link| {
            let part = |value: Option<f32>, of: u64| {
                value.filter(|_| of > 0).map(|value| value / of as f32)
            };
            let parts = [part(rx, link.rx), part(tx, link.tx)];
            parts.into_iter().flatten().reduce(f32::max)
        });
        let view = PerfView::Nic(nic.id);
        entries.push(if let (Some(rx), Some(tx)) = (rx, tx) {
            let (down, up) = (units.bits(rx), units.bits(tx));
            let mut adapter = entry(view, Ok(format!("↓ {down}\n↑ {up}")), fill);
            // The arrows in words.
            let args = [
                ("name", Value::Text(adapter.name.clone())),
                ("down", Value::Text(down)),
                ("up", Value::Text(up)),
            ];
            adapter.heard = texts.text("a11y-adapter", &args).unwrap_or_default();
            adapter
        } else {
            let why = nic.rx.why().or(nic.tx.why()).unwrap_or(Why::NotSampledYet);
            entry(view, Err(why), fill)
        });
    }
    for gpu in snapshot.gpus.get().into_iter().flatten() {
        if gpu.kind == GpuKind::Gpu {
            entries.push(share(PerfView::Gpu(gpu.id), gpu.load));
        }
    }
    // Only a device that a rule reports carries the light (`system.md` 1.1), and of several the one
    // that Now is about. One that Now does not name, such as an early finding beside a surer one, has
    // the light without the words.
    let is_over = |entry: &Entry| standing(snapshot, entry.view) == Some(Standing::Over);
    let on_now = now::devices(Some(snapshot)).into_iter().find_map(|view| {
        let mut entries = entries.iter();
        entries.position(|entry| entry.view == view && is_over(entry))
    });
    if let Some(at) = on_now.or_else(|| entries.iter().position(is_over)) {
        let over = &mut entries[at];
        over.lit = true;
        if on_now.is_some() {
            let args = [
                ("reading", Value::Text(over.heard.clone())),
                ("page", Value::Text(text(texts, "nav-now"))),
            ];
            over.heard = texts.text("a11y-device-lit", &args).unwrap_or_default();
        }
    }
    entries
}

/// The first line of the page: the engine chooses it, the page adds the name (`proof.md` 11).
pub(crate) fn head(
    view: PerfView,
    snapshot: Option<&Snapshot>,
    statics: &Statics,
    texts: &Texts,
) -> Sentence {
    let Some(snapshot) = snapshot else {
        return Sentence::default();
    };
    let name = name(view, snapshot, statics, texts);
    let drive = match view {
        PerfView::Disk(id) => drive(snapshot, id),
        _ => String::new(),
    };
    let more = [("name", Value::Text(name)), ("drive", Value::Text(drive))];
    let device = snapshot
        .verdict
        .as_ref()
        .and_then(|verdict| verdict.devices.iter().find(|device| device.view == view))
        .filter(|device| device.fits());
    match device {
        Some(device) => texts.marked_with(device.head.name(), &device.args, &more),
        None => texts.marked_with("head-missing", &Args::default(), &more),
    }
}

/// How a chart writes its numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Unit {
    Share,
    Bytes,
    Speed,
    Bits,
}

impl Unit {
    fn write(self, texts: &Texts, value: f32) -> String {
        let units = texts.units();
        match self {
            Self::Share => units.share(value),
            Self::Bytes => units.bytes(value.max(0.) as u64),
            Self::Speed => units.speed(value),
            Self::Bits => units.bits(value),
        }
    }
}

/// From where to where a chart counts, and the steps of its ruler.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Scale {
    pub(crate) top: f32,
    pub(crate) step: f32,
}

impl Scale {
    /// The smallest 1, 2 or 5 times a power of ten that is at least 1.05 times the highest value,
    /// with two to five steps (`system.md` 11.2). `least` keeps a quiet chart from showing noise.
    pub(crate) fn by_value(highest: f32, least: f32) -> Self {
        let need = (highest * 1.05).max(least).max(f32::MIN_POSITIVE);
        let mut power = 10f32.powi(need.log10().floor() as i32);
        loop {
            for (times, steps) in [(1., 5.), (2., 4.), (5., 5.)] {
                let top = times * power;
                if top >= need * 0.999_9 {
                    return Self {
                        top,
                        step: top / steps,
                    };
                }
            }
            power *= 10.;
        }
    }

    fn of(&self, value: f32) -> f32 {
        if self.top > 0. {
            (value / self.top).clamp(0., 1.)
        } else {
            0.
        }
    }
}

/// One series of a chart.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Line {
    /// Only when two series share the chart.
    pub(crate) name: Option<String>,
    /// From 0 to 1 of the height, oldest first. `None`: no reading in that second.
    pub(crate) values: Vec<Option<f32>>,
    /// This second, for the tube.
    pub(crate) now: Option<f32>,
    pub(crate) reading: String,
}

/// A chart over the last minute (`system.md` 11.2).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Chart {
    pub(crate) heading: Option<String>,
    pub(crate) height: f32,
    pub(crate) lines: Vec<Line>,
    /// Numerals of the ruler with their place from 0 (the ground) to 1 (the top).
    pub(crate) ticks: Vec<(f32, String)>,
    /// The unit of the numerals, over the highest one: "%", "GB", "Mbps".
    pub(crate) unit: &'static str,
    /// The line from which a rule counts, from 0 to 1, with its words.
    pub(crate) limit: Option<(f32, String)>,
    /// "Lowest 28%, average 42%, highest 76%".
    pub(crate) stat: Option<String>,
    /// What the screen reader says of all of it (`system.md` 15).
    pub(crate) heard: String,
}

fn ruler(scale: Scale, write: impl Fn(f32) -> String) -> Vec<(f32, String)> {
    let steps = (scale.top / scale.step).round() as usize;
    (0..=steps)
        .map(|step| {
            let value = scale.step * step as f32;
            (scale.of(value), write(value))
        })
        .collect()
}

/// A number of a ruler without its unit: "0.5", "20".
fn numeral(value: f32, units: Units) -> String {
    let rounded = (value * 100.).round() / 100.;
    let decimals = if (rounded - rounded.round()).abs() < 0.005 {
        0
    } else if (rounded * 10. - (rounded * 10.).round()).abs() < 0.05 {
        1
    } else {
        2
    };
    units.number(f64::from(rounded), decimals)
}

/// The unit that keeps the numerals of a ruler short, with its divisor.
fn ruler_unit(unit: Unit, top: f32) -> (f32, &'static str) {
    let top = f64::from(top);
    match unit {
        Unit::Share => (0.01, "%"),
        Unit::Bytes if top >= 0.9995 * GB => (GB as f32, "GB"),
        Unit::Bytes => (MB as f32, "MB"),
        Unit::Speed if top >= 999.5 * MB => (GB as f32, "GB/s"),
        Unit::Speed if top >= MB => (MB as f32, "MB/s"),
        Unit::Speed => (1024., "KB/s"),
        Unit::Bits if top >= 999.5e6 => (1e9, "Gbps"),
        Unit::Bits if top >= 999.5e3 => (1e6, "Mbps"),
        Unit::Bits => (1e3, "Kbps"),
    }
}

/// One series as it was read.
struct Series {
    /// Only when two share the chart.
    name: Option<String>,
    /// What the screen reader calls it: "The disk in the last minute".
    title: String,
    values: Vec<Option<f32>>,
}

struct Plan<'a> {
    unit: Unit,
    scale: Scale,
    series: Vec<Series>,
    heading: Option<String>,
    height: f32,
    /// The value of the line from which a rule counts, with its words.
    limit: Option<(f32, String)>,
    texts: &'a Texts,
}

impl Plan<'_> {
    fn chart(self) -> Chart {
        let Self {
            unit,
            scale,
            series,
            heading,
            height,
            limit,
            texts,
        } = self;
        let (divisor, words) = ruler_unit(unit, scale.top);
        let ticks = ruler(scale, |value| numeral(value / divisor, texts.units()));
        let write = |value: f32| unit.write(texts, value);
        let limit = limit.filter(|(value, _)| *value <= scale.top);
        // Both series are said, and then the mark, which belongs to both.
        let last = series.len().saturating_sub(1);
        let heard: Vec<String> = series
            .iter()
            .enumerate()
            .map(|(at, one)| {
                let now = one.values.last().copied().flatten().map(write);
                let mark = limit.as_ref().filter(|_| at == last);
                let mark = mark.map(|(value, _)| write(*value));
                heard_series(texts, one.title.clone(), &one.values, now, mark, write)
            })
            .collect();
        let stat = series.first().and_then(|one| {
            let known: Vec<f32> = one.values.iter().flatten().copied().collect();
            let low = known.iter().copied().reduce(f32::min)?;
            let high = known.iter().copied().reduce(f32::max)?;
            let mean = known.iter().sum::<f32>() / known.len() as f32;
            texts.text(
                "performance-stat",
                &[
                    ("low", Value::Text(write(low))),
                    ("mean", Value::Text(write(mean))),
                    ("high", Value::Text(write(high))),
                ],
            )
        });
        let lines = series
            .into_iter()
            .map(|Series { name, values, .. }| {
                let newest = values.last().copied().flatten();
                Line {
                    name,
                    now: newest.map(|value| scale.of(value)),
                    reading: newest.map_or_else(|| MISSING.to_owned(), write),
                    values: values
                        .into_iter()
                        .map(|value| value.map(|value| scale.of(value)))
                        .collect(),
                }
            })
            .collect();
        Chart {
            heading,
            height,
            lines,
            ticks,
            unit: words,
            limit: limit.map(|(value, words)| (value / scale.top, words)),
            stat,
            heard: heard.join(" "),
        }
    }
}

fn highest(series: &[Series]) -> f32 {
    series
        .iter()
        .flat_map(|one| one.values.iter().flatten())
        .copied()
        .fold(0., f32::max)
}

/// The line of a rule in a chart: its value in the unit of the chart, and its words.
fn limit(
    view: PerfView,
    signal: SignalId,
    snapshot: &Snapshot,
    texts: &Texts,
) -> Option<(f32, String)> {
    let line = Thresholds::default().line(view, signal, snapshot)?;
    let (value, words) = match line {
        Arg::Share(share) => (share.get(), text(texts, "line-busy")),
        Arg::Bytes(free) if signal == SignalId::MemAvailable => {
            let total = snapshot.mem.get()?.total;
            (total.saturating_sub(free) as f32, text(texts, "line-low"))
        }
        Arg::Bytes(bytes) => (bytes as f32, text(texts, "line-low")),
        Arg::Bits(bits) => {
            let words = texts.text(
                "line-full",
                &[("limit", Value::Text(texts.units().bits(bits)))],
            )?;
            (bits, words)
        }
        _ => return None,
    };
    (value > 0.).then_some((value, words))
}

/// The charts of the open device, from top to bottom.
pub(crate) fn charts(
    view: PerfView,
    snapshot: Option<&Snapshot>,
    recent: &Recent,
    texts: &Texts,
) -> Vec<Chart> {
    let Some(snapshot) = snapshot else {
        return Vec::new();
    };
    let percent = Scale { top: 1., step: 0.2 };
    let half = Scale { top: 1., step: 0.5 };
    let plan = |unit, scale, series, heading, height, limit| {
        Plan {
            unit,
            scale,
            series,
            heading,
            height,
            limit,
            texts,
        }
        .chart()
    };
    let one = |title: String, values: Vec<Option<f32>>| {
        let name = None;
        vec![Series {
            name,
            title,
            values,
        }]
    };
    // "Processor in the last minute", "Received in the last minute".
    let minute = |id: &str| {
        let name = ("name", Value::Text(text(texts, id)));
        texts
            .text("performance-minute", &[name])
            .unwrap_or_default()
    };
    let two = |values: [Vec<Option<f32>>; 2], names: [&str; 2]| -> Vec<Series> {
        let both = names.into_iter().zip(values);
        both.map(|(id, values)| Series {
            name: Some(text(texts, id)),
            title: minute(id),
            values,
        })
        .collect()
    };
    match view {
        PerfView::Cpu => {
            let series = one(
                minute("resource-processor"),
                recent.series(|moment| moment.cpu),
            );
            let line = limit(view, SignalId::CpuTotal, snapshot, texts);
            vec![plan(Unit::Share, percent, series, None, 240., line)]
        }
        PerfView::Memory => {
            let Some(total) = snapshot.mem.get().map(|mem| mem.total as f32) else {
                return Vec::new();
            };
            let scale = Scale {
                top: total,
                step: total / 4.,
            };
            let series = one(
                minute("resource-memory"),
                recent.series(|moment| moment.used),
            );
            let line = limit(view, SignalId::MemAvailable, snapshot, texts);
            vec![plan(Unit::Bytes, scale, series, None, 112., line)]
        }
        PerfView::Disk(id) => {
            let of = |part: usize| {
                recent.series(move |moment| {
                    let disk = moment.disks.iter().find(|(disk, _)| *disk == id)?;
                    disk.1[part]
                })
            };
            let active = one(text(texts, "chart-disk"), of(0));
            let line = limit(view, SignalId::DiskActive, snapshot, texts);
            let moved = two([of(1), of(2)], ["fact-read", "fact-written"]);
            let scale = Scale::by_value(highest(&moved), MB as f32);
            vec![
                plan(Unit::Share, half, active, None, 120., line),
                plan(Unit::Speed, scale, moved, None, 120., None),
            ]
        }
        PerfView::Nic(id) => {
            let of = |part: usize| {
                recent.series(move |moment| {
                    let nic = moment.nics.iter().find(|(nic, _)| *nic == id)?;
                    nic.1[part]
                })
            };
            let series = two([of(0), of(1)], ["fact-received", "fact-sent"]);
            let high = highest(&series);
            let link = snapshot
                .nics
                .get()
                .and_then(|nics| nics.iter().find(|nic| nic.id == id))
                .and_then(|nic| nic.link.value().copied())
                .map(|link| link.rx.max(link.tx) as f32)
                .filter(|link| *link > 0.);
            // From half of the link on, the chart shows all of it.
            let scale = match link {
                Some(link) if high >= link / 2. => Scale::by_value(link / 1.05, 0.),
                _ => Scale::by_value(high, 1e6),
            };
            let line = limit(view, SignalId::NicRx, snapshot, texts);
            vec![plan(Unit::Bits, scale, series, None, 240., line)]
        }
        PerfView::Gpu(id) => {
            let of = |part: usize| {
                recent.series(move |moment| {
                    let gpu = moment.gpus.iter().find(|(gpu, _)| *gpu == id)?;
                    gpu.1[part]
                })
            };
            let load = one(text(texts, "chart-graphics"), of(0));
            let line = limit(view, SignalId::GpuLoad, snapshot, texts);
            let mut charts = vec![plan(Unit::Share, half, load, None, 120., line)];
            let total = snapshot
                .gpus
                .get()
                .and_then(|gpus| gpus.iter().find(|gpu| gpu.id == id))
                .and_then(|gpu| gpu.dedicated_total.value().copied())
                .filter(|total| *total > 0);
            if let Some(total) = total {
                let total = total as f32;
                let scale = Scale {
                    top: total,
                    step: total / 4.,
                };
                let heading = text(texts, "chart-graphics-memory");
                let used = one(heading.clone(), of(1));
                let line = limit(view, SignalId::GpuDedicated, snapshot, texts);
                charts.push(plan(Unit::Bytes, scale, used, Some(heading), 120., line));
            }
            charts
        }
    }
}

/// One fact: its name, and its value or a dash with the reason.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Fact {
    pub(crate) name: String,
    pub(crate) value: String,
    /// Why the value is missing, for its tooltip.
    pub(crate) why: Option<String>,
    /// What the screen reader says of it (`system.md` 15).
    pub(crate) heard: String,
}

fn temperature(value: &Sig<tasklumen_core::model::DeciC>) -> Sig<String> {
    value
        .as_ref()
        .map(|temp| format!("{} °C", (f32::from(temp.0) / 10.).round()))
}

fn ghz(mhz: f32, units: Units) -> String {
    format!("{} GHz", units.number(f64::from(mhz / 1000.), 2))
}

fn uptime(ms: u64) -> String {
    let seconds = ms / 1000;
    let (days, hours) = (seconds / 86_400, seconds / 3600 % 24);
    let (minutes, seconds) = (seconds / 60 % 60, seconds % 60);
    format!("{days}:{hours:02}:{minutes:02}:{seconds:02}")
}

/// The facts under the charts (`system.md` 11.3). A fact that cannot be read keeps its row.
pub(crate) fn facts(
    view: PerfView,
    snapshot: Option<&Snapshot>,
    statics: &Statics,
    texts: &Texts,
) -> Vec<Fact> {
    let Some(snapshot) = snapshot else {
        return Vec::new();
    };
    let units = texts.units();
    let mut facts = Vec::new();
    let mut add = |id: &str, value: Sig<String>| {
        let (name, value) = (text(texts, id), value.into_result());
        facts.push(Fact {
            heard: heard(texts, &name, value.as_deref().map_err(|why| *why)),
            name,
            why: value.as_ref().err().map(|reason| why(texts, *reason)),
            value: value.unwrap_or_else(|_| MISSING.to_owned()),
        });
    };
    fn missing<T>(reason: Why) -> Sig<T> {
        Sig::Unavailable(reason)
    }
    match view {
        PerfView::Cpu => {
            let cpu = snapshot.cpu.get();
            let speed = cpu.map_or(missing(Why::NotSampledYet), |cpu| {
                cpu.mhz
                    .val
                    .as_ref()
                    .map(|mhz| ghz(mhz.value, texts.units()))
            });
            add("fact-speed", speed);
            let base = statics
                .cpu
                .base_mhz
                .as_ref()
                .map(|mhz| ghz(*mhz as f32, texts.units()));
            add("fact-base-speed", base);
            let counts = cpu.map_or(missing(Why::NotSampledYet), |cpu| cpu.counts.val);
            add("fact-processes", counts.map(|it| it.processes.to_string()));
            add("fact-threads", counts.map(|it| it.threads.to_string()));
            add("fact-handles", counts.map(|it| it.handles.to_string()));
            let up = cpu.map_or(missing(Why::NotSampledYet), |cpu| {
                Sig::Value(uptime(cpu.uptime_ms))
            });
            add("fact-uptime", up);
            let caches = [&statics.cpu.l1, &statics.cpu.l2, &statics.cpu.l3];
            let cache = caches
                .iter()
                .map(|cache| cache.value().map(|bytes| units.bytes(*bytes)))
                .collect::<Option<Vec<_>>>()
                .map_or(missing(Why::NotSampledYet), |all| {
                    Sig::Value(all.join(", "))
                });
            add("fact-cache", cache);
            let zone = snapshot
                .thermal
                .get()
                .and_then(|thermal| thermal.zones.first())
                .map_or(missing(Why::NotSupported), |zone| temperature(&zone.temp));
            add("fact-temperature", zone);
        }
        PerfView::Memory => {
            let Some(mem) = snapshot.mem.get() else {
                return facts;
            };
            add("fact-available", Sig::Value(units.bytes(mem.available)));
            let cached = mem
                .composition
                .val
                .as_ref()
                .map(|parts| units.bytes(parts.standby + parts.modified));
            add("fact-cached", cached);
            let committed = match (mem.commit.value(), mem.commit_limit.value()) {
                (Some(commit), Some(limit)) => Sig::Value(format!(
                    "{} / {}",
                    units.bytes(*commit),
                    units.bytes(*limit)
                )),
                _ => mem.commit.as_ref().map(|commit| units.bytes(*commit)),
            };
            add("fact-committed", committed);
            let read_back = mem
                .page_reads
                .as_ref()
                .map(|reads| format!("{reads:.0} /s"));
            add("fact-read-back", read_back);
            add(
                "fact-paged-pool",
                mem.paged_pool.as_ref().map(|it| units.bytes(*it)),
            );
            add(
                "fact-non-paged-pool",
                mem.nonpaged_pool.as_ref().map(|it| units.bytes(*it)),
            );
            let slots = match (
                statics.memory.slots_used.value(),
                statics.memory.slots.value(),
            ) {
                (Some(used), Some(all)) => Sig::Value(format!("{used} / {all}")),
                _ => statics.memory.slots_used.as_ref().map(ToString::to_string),
            };
            add("fact-slots", slots);
            add(
                "fact-speed",
                statics
                    .memory
                    .speed
                    .as_ref()
                    .map(|speed| format!("{speed} MT/s")),
            );
        }
        PerfView::Disk(id) => {
            let disk = snapshot
                .disks
                .get()
                .and_then(|disks| disks.iter().find(|disk| disk.id == id));
            let latency = disk.map_or(missing(Why::NotSampledYet), |disk| {
                disk.latency.as_ref().map(|ms| units.latency(*ms))
            });
            add("fact-answer-time", latency);
            let free = snapshot
                .vols
                .get()
                .map_or(missing(Why::NotSampledYet), |vols| {
                    let mine = vols.iter().filter(|vol| vol.disk == Some(id));
                    let sums = mine
                        .map(|vol| vol.free.value().copied())
                        .collect::<Option<Vec<u64>>>();
                    match sums {
                        Some(sums) if !sums.is_empty() => {
                            Sig::Value(units.bytes(sums.iter().sum()))
                        }
                        _ => missing(Why::NotSupported),
                    }
                });
            add("fact-free-space", free);
            let info = statics.disks.iter().find(|info| info.id == id);
            let media = disk.map(|disk| disk.media).or(info.map(|info| info.media));
            let kind = match media {
                Some(Media::Ssd) => Some("SSD"),
                Some(Media::Hdd) => Some("HDD"),
                _ => None,
            };
            let bus =
                info.and_then(|info| info.bus.value().map(|bus| texts.name(bus).into_owned()));
            let kind = match (kind, bus) {
                (Some(kind), Some(bus)) => Sig::Value(format!("{kind} ({bus})")),
                (Some(kind), None) => Sig::Value(kind.to_owned()),
                (None, Some(bus)) => Sig::Value(bus),
                (None, None) => missing(Why::NotSupported),
            };
            add("fact-type", kind);
            let temp = disk.map_or(missing(Why::NotSampledYet), |disk| {
                temperature(&disk.temp.val)
            });
            add("fact-temperature", temp);
        }
        PerfView::Nic(id) => {
            let nic = snapshot
                .nics
                .get()
                .and_then(|nics| nics.iter().find(|nic| nic.id == id));
            let link = nic.map_or(missing(Why::NotSampledYet), |nic| {
                nic.link
                    .as_ref()
                    .map(|link| units.bits(link.rx.max(link.tx) as f32))
            });
            add("fact-link-speed", link);
            let info = statics.nics.iter().find(|info| info.id == id);
            let adapter = info.map_or(missing(Why::NotSupported), |info| {
                Sig::Value(texts.name(&info.description).into_owned())
            });
            add("fact-adapter", adapter);
            let address = |v4: bool| {
                info.and_then(|info| {
                    info.addresses
                        .iter()
                        .find(|address| address.is_ipv4() == v4)
                        .map(ToString::to_string)
                })
                .map_or(missing(Why::NotSupported), Sig::Value)
            };
            add("fact-ipv4", address(true));
            add("fact-ipv6", address(false));
        }
        PerfView::Gpu(id) => {
            let gpu = snapshot
                .gpus
                .get()
                .and_then(|gpus| gpus.iter().find(|gpu| gpu.id == id));
            let memory = gpu.map_or(missing(Why::NotSampledYet), |gpu| {
                match (gpu.dedicated.value(), gpu.dedicated_total.value()) {
                    (Some(used), Some(total)) => {
                        Sig::Value(format!("{} / {}", units.bytes(*used), units.bytes(*total)))
                    }
                    _ => gpu.dedicated.as_ref().map(|used| units.bytes(*used)),
                }
            });
            add("fact-graphics-memory", memory);
            let temp = gpu.map_or(missing(Why::NotSampledYet), |gpu| {
                temperature(&gpu.temp.val)
            });
            add("fact-temperature", temp);
            let fan = gpu.map_or(missing(Why::NotSampledYet), |gpu| {
                gpu.fan_rpm.val.as_ref().map(|rpm| format!("{rpm} RPM"))
            });
            add("fact-fan", fan);
            let power = gpu.map_or(missing(Why::NotSampledYet), |gpu| {
                gpu.power.val.as_ref().map(|power| units.share(power.get()))
            });
            add("fact-power", power);
        }
    }
    facts
}

/// The measure of Processes that belongs to a device: its "Busiest right now" and its link.
pub(crate) fn measure(view: PerfView) -> Measure {
    match view {
        PerfView::Cpu => Measure::Processor,
        PerfView::Memory => Measure::Memory,
        PerfView::Disk(_) => Measure::Disk,
        PerfView::Nic(_) => Measure::Network,
        PerfView::Gpu(_) => Measure::Graphics,
    }
}

/// One of the apps that use the device most.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Busy {
    pub(crate) name: String,
    pub(crate) value: String,
    /// From 0 to 1, compared with the first one.
    pub(crate) share: f32,
    /// What the screen reader says of it (`system.md` 15).
    pub(crate) heard: String,
}

/// What the screen reader says of an app, or of a part of the memory: "Northwind Browser, 4.1 GB".
fn heard_app(texts: &Texts, name: &str, value: &str, lit: bool) -> String {
    let id = if lit {
        "a11y-column-lit"
    } else {
        "a11y-column"
    };
    let args = [
        ("app", Value::Text(name.to_owned())),
        ("value", Value::Text(value.to_owned())),
    ];
    texts.text(id, &args).unwrap_or_default()
}

/// The busiest apps now (`system.md` 11.3). `Err`: why none can be shown.
pub(crate) fn busiest(
    view: PerfView,
    snapshot: Option<&Snapshot>,
    texts: &Texts,
    count: usize,
) -> Result<Vec<Busy>, Why> {
    let apps = snapshot
        .and_then(|snapshot| snapshot.apps.data.value())
        .ok_or(Why::NotSampledYet)?;
    let measure = measure(view);
    let mut found = Vec::new();
    let mut reasons = Vec::new();
    for group in apps.iter() {
        match measure.of_group(group).0 {
            Sig::Value(value) if value > 0. => found.push((value, group)),
            Sig::Value(_) => {}
            Sig::Unavailable(reason) => reasons.push(reason),
        }
    }
    if found.is_empty()
        && let Some(reason) = reasons.into_iter().reduce(Why::more_useful)
    {
        return Err(reason);
    }
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    let top = found.first().map_or(1., |first| first.0);
    Ok(found
        .into_iter()
        .take(count)
        .map(|(value, group)| {
            let share = if top > 0. { value / top } else { 0. };
            let name = texts.title(&group.title);
            let value = measure.text(value, texts.units());
            Busy {
                heard: heard_app(texts, &name, &value, false),
                name,
                value,
                share,
            }
        })
        .collect())
}

/// The cores of the processor, each with its threads (`system.md` 11.3).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Cores {
    pub(crate) heading: String,
    /// Threads of one core, side by side.
    pub(crate) threads: usize,
    /// For each logical processor: the load now and the highest of the last minute.
    pub(crate) loads: Vec<(f32, f32)>,
    /// What the screen reader says of each core (`system.md` 15).
    pub(crate) heard: Vec<String>,
}

pub(crate) fn cores(
    snapshot: Option<&Snapshot>,
    statics: &Statics,
    recent: &Recent,
    texts: &Texts,
) -> Option<Cores> {
    let now = snapshot?.cpu.get()?.per_lp.value()?;
    let highest = recent.highest_lps();
    let loads: Vec<(f32, f32)> = now
        .iter()
        .enumerate()
        .map(|(at, load)| {
            let load = load.get();
            (load, highest.get(at).copied().unwrap_or(load).max(load))
        })
        .collect();
    let logical = loads.len();
    let cores = statics.cpu.cores.value().map(|cores| *cores as usize);
    let threads = match cores {
        Some(cores) if cores > 0 && logical == cores * 2 => 2,
        _ => 1,
    };
    let count = cores.unwrap_or(logical);
    let id = if threads == 2 {
        "performance-cores"
    } else {
        "performance-cores-plain"
    };
    let heading = texts
        .text(id, &[("cores", Value::Number(count as f64))])
        .unwrap_or_default();
    let share = |load: f32| Value::Text(texts.units().share(load));
    let heard = loads
        .chunks(threads)
        .enumerate()
        .map(|(at, loads)| {
            // As it is drawn under the columns: from 0 on.
            let mut args = vec![("core", Value::Text(at.to_string()))];
            let names = [("now", "high"), ("other", "other-high")];
            for ((now, high), load) in names.into_iter().zip(loads) {
                args.extend([(now, share(load.0)), (high, share(load.1))]);
            }
            let id = match (loads.len(), count == logical) {
                (2, _) => "a11y-core-two",
                (_, true) => "a11y-core",
                // Some cores have two threads and some have one: which is which is not known.
                (_, false) => "a11y-thread",
            };
            texts.text(id, &args).unwrap_or_default()
        })
        .collect();
    Some(Cores {
        heading,
        threads,
        loads,
        heard,
    })
}

/// A rectangle in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Rect {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) w: f32,
    pub(crate) h: f32,
}

/// Places the values, largest first, in rows along the shorter side, so that the tiles stay close
/// to squares (squarified treemap). The areas are in proportion to the values.
pub(crate) fn squarify(values: &[f32], within: Rect) -> Vec<Rect> {
    let total: f32 = values.iter().sum();
    let mut out = Vec::with_capacity(values.len());
    if total <= 0. || within.w <= 0. || within.h <= 0. {
        return values
            .iter()
            .map(|_| Rect {
                w: 0.,
                h: 0.,
                ..within
            })
            .collect();
    }
    let scale = within.w * within.h / total;
    let areas: Vec<f32> = values.iter().map(|value| value * scale).collect();
    let mut rest = within;
    let mut start = 0;
    while start < areas.len() {
        let side = rest.w.min(rest.h);
        let worst = |row: &[f32]| {
            let sum: f32 = row.iter().sum();
            let (max, min) = row.iter().fold((0f32, f32::MAX), |(max, min), area| {
                (max.max(*area), min.min(*area))
            });
            let side2 = side * side;
            (side2 * max / (sum * sum)).max(sum * sum / (side2 * min.max(f32::MIN_POSITIVE)))
        };
        let mut end = start + 1;
        while end < areas.len() && worst(&areas[start..=end]) <= worst(&areas[start..end]) {
            end += 1;
        }
        let row = &areas[start..end];
        let sum: f32 = row.iter().sum();
        if rest.w >= rest.h {
            // A column at the start, as wide as its area needs.
            let width = if rest.h > 0. { sum / rest.h } else { 0. };
            let mut y = rest.y;
            for area in row {
                let height = if width > 0. { area / width } else { 0. };
                out.push(Rect {
                    x: rest.x,
                    y,
                    w: width,
                    h: height,
                });
                y += height;
            }
            rest.x += width;
            rest.w = (rest.w - width).max(0.);
        } else {
            let height = if rest.w > 0. { sum / rest.w } else { 0. };
            let mut x = rest.x;
            for area in row {
                let width = if height > 0. { area / height } else { 0. };
                out.push(Rect {
                    x,
                    y: rest.y,
                    w: width,
                    h: height,
                });
                x += width;
            }
            rest.y += height;
            rest.h = (rest.h - height).max(0.);
        }
        start = end;
    }
    out
}

/// One tile of the memory map.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Tile {
    pub(crate) name: String,
    pub(crate) value: String,
    pub(crate) at: Rect,
    pub(crate) lit: bool,
}

/// One group of the memory map: Apps, Background or Windows, from zero on.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Group {
    pub(crate) section: Section,
    pub(crate) name: String,
    pub(crate) value: String,
    pub(crate) x: f32,
    pub(crate) w: f32,
    pub(crate) tiles: Vec<Tile>,
}

/// The memory map (`system.md` 11.4): its width is the whole memory.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Map {
    pub(crate) groups: Vec<Group>,
    /// Where the free memory begins, and its words.
    pub(crate) free: (f32, String),
    /// Ticks of the scale: where, and the numeral of every fourth.
    pub(crate) ticks: Vec<(f32, Option<String>)>,
    /// What the screen reader says (`system.md` 15): each group and then its parts, at the end what
    /// is free. Also the parts whose tile is too small for words.
    pub(crate) heard: Vec<String>,
}

/// The smallest tile that keeps its own place; smaller ones join "12 more".
const LEAST_TILE: f32 = 34. * 24.;

pub(crate) fn map(
    snapshot: Option<&Snapshot>,
    texts: &Texts,
    width: f32,
    height: f32,
) -> Option<Map> {
    let snapshot = snapshot?;
    let mem = snapshot.mem.get()?;
    let apps = snapshot.apps.data.value()?;
    let installed = mem.total as f32;
    if installed <= 0. || width <= 0. {
        return None;
    }
    let units = texts.units();
    let per_byte = width / installed;
    // The app of the sentence, if the sentence is about the memory. Low memory can also stand below a
    // sentence about something else, and that names another app.
    let headline = snapshot
        .verdict
        .as_ref()
        .and_then(|it| it.headline.as_ref());
    let lit_app = headline
        .filter(|found| matches!(found.rule, RuleId::R01 | RuleId::R07))
        .and_then(|found| app_of(&found.args));
    let used = mem.total.saturating_sub(mem.available) as f32;
    let sections = [
        (Section::App, "processes-group-apps"),
        (Section::Background, "processes-group-background"),
        (Section::Windows, "processes-group-windows"),
    ];
    let mut groups = Vec::new();
    let mut x = 0.;
    let mut counted = 0.;
    for (at, (section, id)) in sections.into_iter().enumerate() {
        let mut parts: Vec<(f32, String, bool)> = apps
            .iter()
            .filter(|group| group.section == section)
            .map(|group| {
                let lit = lit_app == Some(group.id);
                (group.sum.ws_private as f32, texts.title(&group.title), lit)
            })
            .filter(|(bytes, _, _)| *bytes > 0.)
            .collect();
        let last = at == sections.len() - 1;
        if last {
            // What belongs to no process: drivers, and memory that several share.
            let known: f32 = counted + parts.iter().map(|part| part.0).sum::<f32>();
            let shared = used - known;
            if shared > 0. {
                parts.push((shared, text(texts, "performance-map-shared"), false));
            }
        }
        parts.sort_by(|a, b| b.0.total_cmp(&a.0));
        let sum: f32 = parts.iter().map(|part| part.0).sum();
        counted += sum;
        let w = (sum * per_byte).min(width - x).max(0.);
        // The small ones together.
        let area = |bytes: f32| bytes * per_byte * height;
        let keep = parts
            .iter()
            .position(|part| area(part.0) < LEAST_TILE)
            .unwrap_or(parts.len());
        let rest: Vec<_> = parts.split_off(keep);
        if !rest.is_empty() {
            let bytes = rest.iter().map(|part| part.0).sum();
            let words = texts
                .text(
                    "performance-map-rest",
                    &[("count", Value::Number(rest.len() as f64))],
                )
                .unwrap_or_default();
            parts.push((bytes, words, false));
        }
        let values: Vec<f32> = parts.iter().map(|part| part.0).collect();
        let rects = squarify(
            &values,
            Rect {
                x,
                y: 0.,
                w,
                h: height,
            },
        );
        let tiles = parts
            .into_iter()
            .zip(rects)
            .map(|((bytes, name, lit), at)| Tile {
                name,
                value: units.bytes(bytes as u64),
                at,
                lit,
            })
            .collect();
        groups.push(Group {
            section,
            name: text(texts, id),
            value: units.bytes(sum as u64),
            x,
            w,
            tiles,
        });
        x += w;
    }
    let mut heard = Vec::new();
    for group in groups.iter().filter(|group| !group.tiles.is_empty()) {
        let args = [
            ("app", Value::Text(group.name.clone())),
            ("value", Value::Text(group.value.clone())),
            ("total", Value::Text(units.bytes(mem.total))),
        ];
        heard.extend(texts.text("a11y-tile", &args));
        let tiles = group.tiles.iter();
        heard.extend(tiles.map(|tile| heard_app(texts, &tile.name, &tile.value, tile.lit)));
    }
    let free = [("value", Value::Text(units.bytes(mem.available)))];
    heard.extend(texts.text("a11y-free", &free));
    let gb = GB as f32;
    let every = match installed / gb {
        size if size >= 128. => 8.,
        size if size >= 64. => 4.,
        size if size >= 32. => 2.,
        _ => 1.,
    };
    let count = (installed / gb / every).floor() as usize;
    let ticks = (0..=count)
        .map(|tick| {
            let size = tick as f32 * every;
            let words = (tick % 4 == 0 || tick == count).then(|| format!("{size:.0} GB"));
            (size * gb * per_byte, words)
        })
        .collect();
    Some(Map {
        groups,
        free: (x, text(texts, "performance-map-free")),
        ticks,
        heard,
    })
}

#[cfg(test)]
mod tests;

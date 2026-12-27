//! `tl doctor`: what Tasklumen can read on this PC, and what not and why.
//!
//! People put it into a public report about a problem. So it names no app, no file, no user and no
//! device with a number of its own, and it is always in English.

mod json;
mod text;

use crate::{measure, output};
use anyhow::Context;
use std::{
    borrow::Cow,
    io,
    process::ExitCode,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};
use tasklumen_core::model::{
    Arch, CollectorCost, CollectorState, Demand, GpuKind, ProbeSource, ServiceLink, Sig, SignalId,
    Snapshot, Statics, Why,
};
use tasklumen_core::shown;
use tasklumen_ipc::win::instance::{Found, find};

pub(crate) struct Options {
    pub(crate) json: bool,
}

/// Whether the app of this Windows session can be asked.
#[derive(Clone, Debug, PartialEq, Eq)]
enum App {
    NotRunning,
    /// With its version, which may be another one than that of this command.
    Running(String),
    /// Something is there, but nobody can talk to it.
    Unreachable,
}

struct Report {
    statics: Arc<Statics>,
    /// Bytes.
    memory: Option<u64>,
    app: App,
    service: ServiceLink,
    /// Whether the disk counters that Windows keeps for each process are right.
    disk_counters: Sig<bool>,
    /// Everything that was asked for, in the order of the list of what Tasklumen measures.
    readings: Vec<(SignalId, Sig<()>)>,
    /// The parts that met an error, hang or were switched off. One that only says that there is
    /// nothing to read is none of them.
    broken: Vec<CollectorCost>,
    /// How long it took.
    took: Duration,
}

pub(crate) fn run(options: &Options) -> anyhow::Result<ExitCode> {
    measure::tell("This takes up to 10 seconds.");
    let begin = Instant::now();
    let (snapshot, statics) = read().context("This PC could not be measured")?;
    let report = report(&snapshot, statics, app(), begin.elapsed());
    let words = if options.json {
        json::of(&report)?
    } else {
        text::of(&report)
    };
    output::print(&words).context("The answer could not be written")?;
    Ok(ExitCode::SUCCESS)
}

/// Between two looks at what has been read.
const PAUSE: Duration = Duration::from_millis(100);
/// Before this, something that fails has not failed yet.
const SHORTEST: Duration = Duration::from_secs(3);
/// What has no value after this is reported as that.
const LONGEST: Duration = Duration::from_secs(10);

/// Only the window asks a disk for its temperature: first it writes a mark, which tells the next
/// start if the driver of the disk made Windows crash. A command writes nothing.
const NOT_ASKED: SignalId = SignalId::DiskTemp;

fn asked() -> impl Iterator<Item = SignalId> {
    let all = SignalId::ALL.iter().copied();
    all.filter(|id| *id != NOT_ASKED)
}

/// Asks for everything at once.
fn read() -> io::Result<(Arc<Snapshot>, Arc<Statics>)> {
    let probe = measure::start(Demand {
        signals: asked().collect(),
        ..Demand::none()
    })?;
    let begin = Instant::now();
    loop {
        thread::sleep(PAUSE);
        let time = begin.elapsed();
        match probe.latest() {
            Some(snapshot) if time >= LONGEST || (time >= SHORTEST && is_complete(&snapshot)) => {
                return Ok((snapshot, probe.statics()));
            }
            None if time >= LONGEST => return Err(io::ErrorKind::TimedOut.into()),
            _ => {}
        }
    }
}

/// Nothing is still being measured for the first time.
fn is_complete(snapshot: &Snapshot) -> bool {
    asked().all(|id| snapshot.signal(id) != Sig::Unavailable(Why::NotSampledYet))
}

fn app() -> App {
    match find() {
        Ok(Found::Nobody) => App::NotRunning,
        Ok(Found::Running(app)) => App::Running(app.info.version.as_str().to_owned()),
        Ok(Found::Unreachable) | Err(_) => App::Unreachable,
    }
}

fn report(snapshot: &Snapshot, statics: Arc<Statics>, app: App, took: Duration) -> Report {
    let is_broken = |part: &&CollectorCost| match part.state {
        CollectorState::Stuck | CollectorState::Off => true,
        CollectorState::Working | CollectorState::Retrying(_) => part.error.is_some(),
    };
    let parts = snapshot.self_cost.collectors.iter();
    Report {
        statics,
        memory: snapshot.mem.get().map(|memory| memory.total),
        app,
        service: snapshot.caps.service,
        disk_counters: snapshot.caps.disk_counters,
        readings: asked().map(|id| (id, snapshot.signal(id))).collect(),
        broken: parts.filter(is_broken).copied().collect(),
        took,
    }
}

impl Report {
    fn working(&self) -> usize {
        let all = self.readings.iter();
        all.filter(|(_, reading)| reading.value().is_some()).count()
    }

    /// The readings that are missing for this reason.
    fn missing(&self, why: Why) -> Vec<&'static str> {
        let all = self.readings.iter();
        all.filter(|(_, reading)| *reading == Sig::Unavailable(why))
            .map(|(id, _)| id.name())
            .collect()
    }

    /// Their names, and the versions of their drivers.
    fn graphics(&self) -> Vec<(GpuKind, Option<&str>, Option<&str>)> {
        let all = self.statics.gpus.iter();
        all.map(|gpu| {
            let name = gpu.name.value().map(|name| &**name);
            let driver = gpu.driver_version.value().map(|version| &**version);
            (gpu.kind, name, driver)
        })
        .collect()
    }
}

/// The name of a device, which its maker chose. `None`: there is nothing to see in it.
fn device(name: Option<&str>) -> Option<String> {
    seen(shown::name(name?))
}

/// The same for a script, which gets all of it.
fn whole_device(name: Option<&str>) -> Option<String> {
    seen(shown::line(name?))
}

fn seen(name: Cow<'_, str>) -> Option<String> {
    (!name.is_empty()).then(|| name.into_owned())
}

/// Why a reading can be missing, what may be a mistake of ours first.
const REASONS: [Why; 6] = [
    Why::SourceFailed,
    Why::AccessDenied,
    Why::NeedsService,
    Why::NotSupported,
    Why::Paused,
    Why::NotSampledYet,
];

/// As scripts read it.
fn name_of(why: Why) -> &'static str {
    match why {
        Why::SourceFailed => "failed",
        Why::AccessDenied => "refused",
        Why::NeedsService => "needs_service",
        Why::NotSupported => "not_there",
        Why::Paused => "paused",
        Why::NotSampledYet => "no_value_yet",
    }
}

/// Windows 11 still calls itself version 10.0; only the number of its build tells them apart.
fn windows(build: u32) -> &'static str {
    if build >= 22_000 {
        "Windows 11"
    } else {
        "Windows 10"
    }
}

fn kind_of_pc(arch: Arch) -> &'static str {
    match arch {
        Arch::X86 => "x86",
        Arch::X64 => "x64",
        Arch::Arm32 => "ARM32",
        Arch::Arm64 | Arch::Arm64Ec => "ARM64",
    }
}

#[cfg(test)]
mod tests;

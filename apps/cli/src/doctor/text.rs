//! The report for people.

use super::{App, REASONS, Report, device, kind_of_pc, windows};
use crate::output::{clean, width, wrap};
use std::fmt::Write as _;
use tasklumen_core::model::{CollectorCost, CollectorState, GpuKind, ServiceLink, Sig, Why};

pub(super) fn of(report: &Report) -> String {
    of_width(report, width())
}

pub(super) fn of_width(report: &Report, width: usize) -> String {
    let mut lines = about_the_pc(report);
    lines.push(String::new());
    lines.extend(
        state(report)
            .into_iter()
            .flat_map(|line| wrap(&line, width, 2)),
    );
    lines.push(String::new());
    let (working, all) = (report.working(), report.readings.len());
    lines.push(format!("{working} of {all} readings have a value."));
    for why in REASONS {
        let missing = report.missing(why);
        if missing.is_empty() {
            continue;
        }
        lines.push(String::new());
        lines.extend(wrap(reason(why), width, 0));
        let names = wrap(&missing.join(", "), width.saturating_sub(2), 0);
        lines.extend(names.iter().map(|line| format!("  {line}")));
    }
    lines.push(String::new());
    lines.extend(wrap(
        "Only the window asks a disk for its temperature, so nothing is said about that.",
        width,
        0,
    ));
    if !report.broken.is_empty() {
        lines.push(String::new());
        lines.push("Parts of Tasklumen that met an error:".to_owned());
        lines.extend(report.broken.iter().map(broken));
    }
    lines.push(String::new());
    lines.extend(wrap(
        "This names no app, no file and no user, so it can go into a report:",
        width,
        0,
    ));
    lines.push(concat!(env!("CARGO_PKG_REPOSITORY"), "/issues").to_owned());
    let mut text = lines.join("\n");
    text.push('\n');
    text
}

fn about_the_pc(report: &Report) -> Vec<String> {
    let statics = &report.statics;
    let mut lines = vec![
        format!("Tasklumen {}", env!("CARGO_PKG_VERSION")),
        format!(
            "{}, build {}.{}, {}",
            windows(statics.os_build),
            statics.os_build,
            statics.os_revision,
            kind_of_pc(statics.arch)
        ),
    ];
    let cpu = &statics.cpu;
    let name = device(cpu.name.value().map(|name| &**name));
    let mut line = name.unwrap_or_else(|| "Unknown processor".to_owned());
    if let Some(cores) = cpu.cores.value() {
        let _ = write!(line, ", {cores} cores");
    }
    let _ = write!(line, ", {} logical processors", cpu.logical);
    lines.push(line);
    if let Some(bytes) = report.memory {
        lines.push(format!(
            "{:.1} GB of memory",
            bytes as f64 / f64::from(1 << 30)
        ));
    }
    for (kind, name, driver) in report.graphics() {
        let unknown = match kind {
            GpuKind::Gpu => "Unknown graphics card",
            GpuKind::Npu => "Unknown processor for AI",
        };
        let name = device(name).unwrap_or_else(|| unknown.to_owned());
        lines.push(match driver {
            Some(driver) => format!("{name}, driver {}", clean(driver)),
            None => name,
        });
    }
    lines
}

fn state(report: &Report) -> [String; 3] {
    let app = match &report.app {
        App::NotRunning => "Tasklumen is not running.".to_owned(),
        App::Running(version) => format!("Tasklumen {version} is running."),
        App::Unreachable => "Tasklumen is running, but this command cannot talk to it.".to_owned(),
    };
    let service = match report.service {
        ServiceLink::NotInstalled => "The optional service is not installed.",
        ServiceLink::NotNeeded => "The optional service is installed, and nothing needs it now.",
        ServiceLink::Connected => "The optional service is connected.",
        ServiceLink::Failed => "The optional service is installed, but it does not answer.",
    };
    let disk = match report.disk_counters {
        Sig::Value(true) => "The disk counters of this version of Windows are right.",
        Sig::Value(false) => {
            "This version of Windows counts the disk of a process wrong, so Tasklumen does not show it."
        }
        Sig::Unavailable(_) => "Nobody knows yet whether the disk counters of Windows are right.",
    };
    [app, service.to_owned(), disk.to_owned()]
}

fn reason(why: Why) -> &'static str {
    match why {
        Why::SourceFailed => "Reading it failed:",
        Why::AccessDenied => "Windows does not allow it:",
        Why::NeedsService => "Only the optional service can read it:",
        Why::NotSupported => "Windows has no value for it on this PC:",
        Why::Paused => "Paused to save power:",
        Why::NotSampledYet => "No value came in this time:",
    }
}

fn broken(part: &CollectorCost) -> String {
    let mut line = format!("  {:?}", part.collector);
    line.push_str(&match part.state {
        CollectorState::Working => ": works again".to_owned(),
        CollectorState::Retrying(..=1) => ": failed once".to_owned(),
        CollectorState::Retrying(times) => format!(": failed {times} times in a row"),
        CollectorState::Stuck => ": does not answer".to_owned(),
        CollectorState::Off => ": switched off after a mistake of its own".to_owned(),
    });
    if let Some(number) = part.error {
        let _ = write!(line, ", error 0x{number:08X}");
    }
    line
}

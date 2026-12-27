//! What was measured, as rows of a table for people.

use crate::{Texts, Value};
use tasklumen_core::model::SignalId;
use tasklumen_core::rules::Evidence;

/// One row. A cell is empty where there is nothing to say: an app has no limit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    /// The reading, the app or the process.
    pub name: String,
    pub value: String,
    pub limit: String,
    /// For how long it has been like this.
    pub held: String,
}

impl Row {
    pub fn cells(self) -> [String; 4] {
        [self.name, self.value, self.limit, self.held]
    }
}

impl Texts {
    /// The heads of the columns.
    pub fn evidence_heads(&self) -> [String; 4] {
        [
            "evidence-reading",
            "evidence-value",
            "evidence-limit",
            "evidence-held",
        ]
        .map(|id| self.text(id, &[]).unwrap_or_default())
    }

    pub fn evidence(&self, evidence: &Evidence) -> Row {
        match evidence {
            Evidence::Limit {
                signal,
                value,
                limit,
                held_s,
            } => {
                let held = if *held_s == 0 {
                    String::new()
                } else {
                    self.time(*held_s)
                };
                let name = self.reading(*signal);
                // Windows said it, or it simply is so. A number beside it would say nothing.
                if is_said(*signal) {
                    return Row {
                        name,
                        held,
                        ..Row::default()
                    };
                }
                Row {
                    name,
                    value: self.arg(value),
                    limit: self.arg(limit),
                    held,
                }
            }
            Evidence::App { title, value, .. } => Row {
                name: self.title(title),
                value: self.arg(value),
                ..Row::default()
            },
            Evidence::Process { id, name } => Row {
                name: format!("{} (PID {})", self.name(name), id.pid),
                ..Row::default()
            },
        }
    }

    /// What people call a reading. Those that are never evidence keep their own name.
    fn reading(&self, signal: SignalId) -> String {
        text_of(signal)
            .and_then(|id| self.text(id, &[]))
            .unwrap_or_else(|| signal.name().to_owned())
    }

    /// A time in a table: "22 s", "3 min", "2 h".
    pub fn time(&self, seconds: u32) -> String {
        let (id, count) = match seconds {
            0..120 => ("evidence-seconds", seconds),
            120..7200 => ("evidence-minutes", seconds / 60),
            _ => ("evidence-hours", seconds / 3600),
        };
        let count = Value::Number(f64::from(count));
        self.text(id, &[("count", count)]).unwrap_or_default()
    }
}

fn is_said(signal: SignalId) -> bool {
    SignalId::EVENTS.contains(&signal)
        || matches!(signal, SignalId::NetOnline | SignalId::UpdateRestartPending)
}

fn text_of(signal: SignalId) -> Option<&'static str> {
    Some(match signal {
        SignalId::CpuTotal => "evidence-processor",
        SignalId::CpuInterrupts => "evidence-interrupts",
        SignalId::ProcMaxThreadCpu => "evidence-one-part",
        SignalId::CpuLimit | SignalId::ThermalLimit => "evidence-speed",
        SignalId::MemAvailable => "evidence-free",
        SignalId::MemPages => "evidence-paging",
        SignalId::MemCommit => "evidence-taken",
        SignalId::ProcCommit => "evidence-grown",
        SignalId::DiskActive => "evidence-disk",
        SignalId::DiskLatency => "evidence-latency",
        SignalId::VolFree => "evidence-space",
        SignalId::GpuLoad => "evidence-graphics",
        SignalId::GpuDedicated => "evidence-graphics-memory",
        SignalId::NicRx => "evidence-down",
        SignalId::NicTx => "evidence-up",
        SignalId::TcpResent => "evidence-resent",
        SignalId::NetOnline => "evidence-offline",
        SignalId::ProcCpu => "evidence-work",
        SignalId::ProcIo => "evidence-work-disk",
        SignalId::ProcStarted => "evidence-opening",
        SignalId::WinHung => "evidence-hung",
        SignalId::UpdateRestartPending => "evidence-restart",
        SignalId::EvUpdate => "evidence-update",
        SignalId::EvDefender => "evidence-scan",
        SignalId::EvLowCommit => "evidence-warned",
        SignalId::EvFwLimit => "evidence-slowed",
        SignalId::EvThermal => "evidence-heat",
        _ => return None,
    })
}

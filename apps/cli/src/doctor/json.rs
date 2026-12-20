//! The report for scripts. A new version may add fields. It never changes one without a new number
//! in `format`.

use super::{App, NOT_ASKED, REASONS, Report, kind_of_pc, name_of};
use crate::output::clean;
use serde_json::{Map, Value as Json, json};
use tasklumen_core::model::{CollectorState, GpuKind, ServiceLink, Sig};

const FORMAT: u32 = 1;

pub(super) fn of(report: &Report) -> serde_json::Result<String> {
    let statics = &report.statics;
    let text = |value: Option<&str>| json!(value.map(clean));
    let graphics: Vec<Json> = report
        .graphics()
        .into_iter()
        .map(|(kind, name, driver)| {
            let kind = match kind {
                GpuKind::Gpu => "gpu",
                GpuKind::Npu => "npu",
            };
            json!({ "kind": kind, "name": text(name), "driver": text(driver) })
        })
        .collect();
    let missing: Map<String, Json> = REASONS
        .into_iter()
        .map(|why| (name_of(why).to_owned(), json!(report.missing(why))))
        .collect();
    let broken: Vec<Json> = report
        .broken
        .iter()
        .map(|part| {
            let (state, times) = match part.state {
                CollectorState::Working => ("works", None),
                CollectorState::Retrying(times) => ("failed", Some(times)),
                CollectorState::Stuck => ("stuck", None),
                CollectorState::Off => ("off", None),
            };
            json!({
                "part": part.collector,
                "state": state,
                "times": times,
                "error": part.error,
            })
        })
        .collect();
    let (app, app_version) = match &report.app {
        App::NotRunning => ("not_running", None),
        App::Running(version) => ("running", Some(version)),
        App::Unreachable => ("unreachable", None),
    };
    let service = match report.service {
        ServiceLink::NotInstalled => "not_installed",
        ServiceLink::NotNeeded => "not_needed",
        ServiceLink::Connected => "connected",
        ServiceLink::Failed => "failed",
    };
    let disk_counters = match report.disk_counters {
        Sig::Value(is_right) => Some(is_right),
        Sig::Unavailable(_) => None,
    };
    let mut json = serde_json::to_string_pretty(&json!({
        "format": FORMAT,
        "version": env!("CARGO_PKG_VERSION"),
        "windows": { "build": statics.os_build, "revision": statics.os_revision },
        "arch": kind_of_pc(statics.arch),
        "processor": {
            "name": text(statics.cpu.name.value().map(|name| &**name)),
            "cores": statics.cpu.cores.value(),
            "logical": statics.cpu.logical,
        },
        "memory": report.memory,
        "graphics": graphics,
        "app": { "state": app, "version": app_version },
        "service": service,
        "disk_counters_right": disk_counters,
        "readings": { "all": report.readings.len(), "working": report.working(), "missing": missing, "not_asked": [NOT_ASKED] },
        "problems": broken,
        "took_ms": report.took.as_millis() as u64,
    }))?;
    json.push('\n');
    Ok(json)
}

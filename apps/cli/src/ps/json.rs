//! The table for scripts. A new version may add fields. It never changes one without a new number
//! in `format`.

use super::{Line, Table, Use};
use crate::output::clean;
use serde_json::{Map, Value as Json, json};

const FORMAT: u32 = 1;

pub(super) fn of(found: &Table) -> serde_json::Result<String> {
    let lines: Vec<Json> = found
        .lines
        .iter()
        .map(|line| entry(line, found.processes))
        .collect();
    let mut json = serde_json::to_string_pretty(&json!({
        "format": FORMAT,
        "version": env!("CARGO_PKG_VERSION"),
        "time": found.unix_s,
        "more": found.more,
        (if found.processes { "processes" } else { "apps" }): lines,
    }))?;
    json.push('\n');
    Ok(json)
}

/// Shares are from 0 to 1, memory is in bytes, and speeds in bytes per second. `null`: it could not
/// be read.
fn entry(line: &Line, is_process: bool) -> Json {
    let mut entry = Map::new();
    entry.insert("name".into(), clean(&line.name).into());
    if is_process {
        entry.insert("pid".into(), json!(line.pids.first()));
        entry.insert("parent".into(), json!(line.parent));
    } else {
        entry.insert("pids".into(), json!(line.pids));
    }
    for what in Use::ALL {
        let value = line.of(what).value.map(|value| match what {
            Use::Processor | Use::Graphics => json!((value * 10_000.).round() / 10_000.),
            Use::Memory | Use::Disk | Use::Network => json!(value.round() as u64),
        });
        entry.insert(what.name().into(), json!(value));
    }
    if !is_process {
        let partial = Use::ALL.into_iter().filter(|what| line.of(*what).partial);
        let partial: Vec<&str> = partial.map(Use::name).collect();
        entry.insert("partial".into(), json!(partial));
    }
    entry.into()
}

//! The table for people.

use super::{Amount, Table, Use};
use crate::output::{clean, table};
use tasklumen_i18n::{Texts, Units, Value};

/// A value that nobody could read. It is never 0.
const MISSING: &str = "\u{2014}";

/// The names come last, so that a long one moves nothing.
pub(super) fn of(found: &Table, texts: &Texts) -> String {
    let known = |id: &str, args: &[(&str, Value)]| {
        let text = texts.text(id, args);
        text.unwrap_or_else(|| id.to_owned())
    };
    // Without the optional service, nobody knows the network of an app.
    let is_known = |what: &Use| {
        let mut lines = found.lines.iter();
        lines.any(|line| line.of(*what).value.is_some())
    };
    let columns: Vec<Use> = Use::ALL.into_iter().filter(is_known).collect();

    let mut head: Vec<String> = Vec::new();
    if found.processes {
        head.push("PID".to_owned());
    }
    head.extend(columns.iter().map(|what| known(title(*what), &[])));
    head.push(known("processes-name", &[]));
    let mut rows = vec![head];
    let units = texts.units();
    for line in &found.lines {
        let mut row = Vec::new();
        if found.processes {
            row.extend(line.pids.iter().map(u32::to_string));
        }
        row.extend(
            columns
                .iter()
                .map(|what| amount(*what, line.of(*what), units)),
        );
        let name = format!("{}{}", "  ".repeat(line.depth), clean(&line.name));
        row.push(match line.pids.len() {
            0 | 1 => name,
            several => format!("{name} ({several})"),
        });
        rows.push(row);
    }
    let mut text = table(&rows);
    if found.more > 0 {
        let count = [("count", Value::Number(found.more as f64))];
        text.push_str(&format!("\n{}\n", known("ps-more", &count)));
    }
    text
}

fn title(what: Use) -> &'static str {
    match what {
        Use::Processor => "resource-processor",
        Use::Memory => "resource-memory",
        Use::Disk => "resource-disk",
        Use::Network => "resource-network",
        Use::Graphics => "resource-graphics",
    }
}

/// With its unit. Something that is not 0 is never written as 0.
fn amount(what: Use, amount: Amount, units: Units) -> String {
    let Some(value) = amount.value else {
        return MISSING.to_owned();
    };
    if value <= 0. {
        return "0".to_owned();
    }
    match what {
        Use::Processor | Use::Graphics => format!("{:.1}%", (value * 100.).max(0.1)),
        Use::Memory => units.bytes(value as u64),
        Use::Disk => units.speed(value.max(1.) as f32),
        // The speed of a network is in bits.
        Use::Network => units.bits((value * 8.).max(100.) as f32),
    }
}

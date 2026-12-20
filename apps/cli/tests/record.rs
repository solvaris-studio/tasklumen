//! `tl record` on the PC that runs the test.
#![cfg(windows)]

use std::process::Command;
use tasklumen_core::model::Recording;

#[test]
fn it_records_this_pc_without_names() {
    let program = env!("CARGO_BIN_EXE_tl");
    let ask = ["record", "--seconds", "4"];
    let found = Command::new(program).args(ask).output().unwrap();
    assert!(found.status.success(), "{found:?}");
    // Only somebody in front of a console is told how long it takes.
    assert!(found.stderr.is_empty(), "{found:?}");
    let recording = Recording::parse(&found.stdout).unwrap();
    assert!(recording.snapshots.len() >= 2);
    assert!(recording.header.ram.value().is_some());
    let last = recording.snapshots.last().unwrap();
    let procs = last.procs.get().unwrap();
    assert!(procs.rows.len() > 10);
    // Tasklumen says who it is. This test is an app like any other.
    assert!(procs.rows.iter().any(|row| &*row.name == "tl.exe"));
    let is_me = |name: &str| name.starts_with("record-");
    assert!(!procs.rows.iter().any(|row| is_me(&row.name)));
    let text = String::from_utf8(found.stdout).unwrap();
    assert!(!text.contains("CARGO") && !text.contains(r":\\"), "a path");

    // The same program can play it.
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("recording.jsonl");
    std::fs::write(&file, text).unwrap();
    let ask = ["why", "--json", "--from", file.to_str().unwrap()];
    let found = Command::new(program).args(ask).output().unwrap();
    assert!(found.status.success(), "{found:?}");
    let json: serde_json::Value = serde_json::from_slice(&found.stdout).unwrap();
    assert_eq!(json["moments"][0]["at_s"], 0);
    assert!(json["then"].is_null(), "{json}");
}

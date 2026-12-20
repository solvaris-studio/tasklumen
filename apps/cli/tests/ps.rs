//! `tl ps` on the PC that runs the test.
#![cfg(windows)]

use std::process::{Command, id};

#[test]
fn it_finds_the_process_that_asks() {
    let ask = ["ps", "--processes", "--all", "--json"];
    let program = env!("CARGO_BIN_EXE_tl");
    let found = Command::new(program).args(ask).output().unwrap();
    assert!(found.status.success(), "{found:?}");
    let json: serde_json::Value = serde_json::from_slice(&found.stdout).unwrap();
    let processes = json["processes"].as_array().unwrap();
    let me = processes.iter().find(|one| one["pid"] == id()).unwrap();
    assert!(me["memory"].as_u64().unwrap() > 0, "{me}");
    // The processor is a speed, so it has been read twice.
    assert!(me["cpu"].is_number(), "{me}");
}

#[test]
fn a_tree_shows_who_started_it() {
    let program = env!("CARGO_BIN_EXE_tl");
    let ask = ["ps", "--tree", "--json"];
    let found = Command::new(program).args(ask).output().unwrap();
    assert!(found.status.success(), "{found:?}");
    let json: serde_json::Value = serde_json::from_slice(&found.stdout).unwrap();
    let processes = json["processes"].as_array().unwrap();
    let place = |test: &dyn Fn(&serde_json::Value) -> bool| processes.iter().position(test);
    let me = place(&|one| one["pid"] == id()).unwrap();
    // The other test of this file may run one as well.
    let child = place(&|one| one["parent"] == id() && one["name"] == "tl.exe").unwrap();
    assert!(me < child);
}

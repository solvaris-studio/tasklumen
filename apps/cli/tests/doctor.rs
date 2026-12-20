//! `tl doctor` on the PC that runs the test.
#![cfg(windows)]

use std::process::Command;

#[test]
fn it_reads_most_of_this_pc_and_names_nobody() {
    let program = env!("CARGO_BIN_EXE_tl");
    let found = Command::new(program)
        .args(["doctor", "--json"])
        .output()
        .unwrap();
    assert!(found.status.success(), "{found:?}");
    let text = String::from_utf8(found.stdout).unwrap();
    println!("{text}");
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert!(json["windows"]["build"].as_u64().unwrap() >= 19_045);
    let count = |what: &str| json["readings"][what].as_u64().unwrap();
    assert!(count("working") * 2 > count("all"), "{text}");
    for variable in ["USERNAME", "COMPUTERNAME"] {
        if let Ok(name) = std::env::var(variable) {
            let is_there = text.to_lowercase().contains(&name.to_lowercase());
            assert!(!is_there, "{variable} is in the report");
        }
    }
}

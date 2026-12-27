//! `tl history` beside a portable copy, with a file that the store of the app has written.
#![cfg(windows)]

mod past;

use std::{
    fs,
    path::Path,
    process::{Command, Output},
};
use tasklumen_ipc::names::file;

fn ask(program: &Path, words: &[&str]) -> Output {
    Command::new(program).args(words).output().unwrap()
}

#[test]
fn it_reads_what_the_app_beside_it_has_written() {
    let folder = tempfile::tempdir().unwrap();
    let program = folder.path().join(file::CLI);
    fs::copy(env!("CARGO_BIN_EXE_tl"), &program).unwrap();
    fs::write(folder.path().join(file::PORTABLE), b"").unwrap();
    let history = folder.path().join(file::HISTORY);
    past::write(&history);
    let before = fs::read(&history).unwrap();

    let found = ask(&program, &["history", "--last", "1h"]);
    let text = String::from_utf8(found.stdout).unwrap();
    println!("{text}");
    assert!(found.status.success());
    for words in [
        "Something slowed your PC down once in the last hour.",
        "Processor busy: Lanternfish Video",
    ] {
        assert!(text.contains(words), "{words}: {text}");
    }
    // The history begins six minutes ago: in the first minutes after midnight, that was yesterday.
    let since = ["Recorded since: Today ", "Recorded since: Yesterday "];
    assert!(since.iter().any(|words| text.contains(words)), "{text}");

    // A table has the start and the end of a long name, and a script gets all of it.
    let long = past::long_name();
    assert!(
        text.contains("Northwind xxx") && !text.contains(&long),
        "{text}"
    );
    let found = ask(&program, &["history", "--last", "1h", "--json"]);
    let json: serde_json::Value = serde_json::from_slice(&found.stdout).unwrap();
    assert_eq!(json["most_memory"][0]["name"], long, "{json:#}");

    let found = ask(
        &program,
        &["history", "--metric", "cpu", "--last", "1h", "--json"],
    );
    let json: serde_json::Value = serde_json::from_slice(&found.stdout).unwrap();
    let points = json["points"].as_array().unwrap();
    let busy = points.iter().filter_map(|point| point["value"].as_f64());
    assert!(
        busy.clone().count() >= 5 && busy.fold(0., f64::max) > 0.7,
        "{json:#}"
    );

    // The history stays as it was. SQLite makes the two files that the app has beside it while it
    // runs, and there is nothing in them.
    assert!(fs::read(&history).unwrap() == before);
    let newest = folder.path().join(format!("{}-wal", file::HISTORY));
    assert!(fs::metadata(newest).map_or(0, |newest| newest.len()) == 0);

    fs::write(&history, b"this is no history, but a text of some length").unwrap();
    let found = ask(&program, &["history"]);
    let error = String::from_utf8(found.stderr).unwrap();
    assert!(!found.status.success() && found.stdout.is_empty());
    assert_eq!(
        error.trim(),
        "The history could not be read: the history is damaged"
    );
}

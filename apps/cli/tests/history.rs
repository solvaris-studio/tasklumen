//! `tl history` beside a portable copy, with a file that the store of the app has written.
#![cfg(windows)]

use std::{
    fs,
    path::Path,
    process::{Command, Output},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tasklumen_core::{
    history::HistorySink as _,
    model::{Mono, ProbeSource as _},
    rules::Frame,
    sim::{SimProbe, Story},
};
use tasklumen_history::{PcFacts, SqliteStore};
use tasklumen_ipc::names::file;

const LONG: Duration = Duration::from_secs(60);

/// Six minutes that end now, in which one app takes most of the processor.
fn write(history: &Path) {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let source = SimProbe::new(Story::CpuHog, 7, now.as_secs() as i64 - 360);
    let facts = PcFacts {
        os_build: 26_100,
        ram_mib: 32_768,
        cpus: 16,
    };
    let mut store = SqliteStore::open(history, facts, false).unwrap();
    let begins = source.begins().0;
    for second in 0..=360 {
        source.pump(Mono(begins + second * 1000));
        let snapshot = source.latest().unwrap();
        let verdict = snapshot.verdict.clone().unwrap();
        store.push(&Frame::from(&*snapshot), &verdict);
    }
    assert!(store.close(LONG));
}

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
    write(&history);
    let before = fs::read(&history).unwrap();

    let found = ask(&program, &["history", "--last", "1h"]);
    let text = String::from_utf8(found.stdout).unwrap();
    println!("{text}");
    assert!(found.status.success());
    for words in [
        "Something slowed your PC down once in the last hour.",
        "Processor busy: Lanternfish Video",
        "Recorded since: Today ",
    ] {
        assert!(text.contains(words), "{words}: {text}");
    }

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

//! A history as the app writes it.

use std::{
    path::Path,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tasklumen_core::{
    history::HistorySink as _,
    model::{AppTable, Mono, ProbeSource as _, Sec, Snapshot, Title},
    rules::Frame,
    sim::{SimProbe, Story},
};
use tasklumen_history::{PcFacts, SqliteStore};

const LONG: Duration = Duration::from_secs(60);

/// The name of the app that uses the most memory: longer than a table shows.
pub(crate) fn long_name() -> String {
    format!("Northwind {} Browser", "x".repeat(100))
}

fn with_the_long_name(snapshot: &Snapshot) -> Snapshot {
    let mut snapshot = snapshot.clone();
    let mut apps = snapshot.apps.get().unwrap().to_vec();
    for app in &mut apps {
        if app.title == Title::Name("Northwind Browser".into()) {
            app.title = Title::Name(long_name().into());
        }
    }
    snapshot.apps = Sec::new(snapshot.apps.at, AppTable::from(apps));
    snapshot
}

/// Six minutes that end now, in which one app takes most of the processor.
pub(crate) fn write(history: &Path) {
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
        let snapshot = with_the_long_name(&source.latest().unwrap());
        let verdict = snapshot.verdict.clone().unwrap();
        store.push(&Frame::from(&snapshot), &verdict);
    }
    assert!(store.close(LONG));
}

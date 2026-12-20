//! A history as the app writes it.

use std::{
    path::Path,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tasklumen_core::{
    history::HistorySink as _,
    model::{Mono, ProbeSource as _},
    rules::Frame,
    sim::{SimProbe, Story},
};
use tasklumen_history::{PcFacts, SqliteStore};
const LONG: Duration = Duration::from_secs(60);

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
        let snapshot = source.latest().unwrap();
        let verdict = snapshot.verdict.clone().unwrap();
        store.push(&Frame::from(&*snapshot), &verdict);
    }
    assert!(store.close(LONG));
}

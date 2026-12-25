//! The invented PC of the demo.

use std::{sync::Arc, time::Duration};
use tasklumen_core::{
    history::MemStore,
    model::{Mono, ProbeSource as _},
    sim::{SimProbe, Story},
};

/// So much of the story has passed when the window opens. A visitor sees at once what slows the PC
/// down, and does not wait until the rules are sure.
const AHEAD: Duration = Duration::from_secs(60);
/// The PC is measured this often.
const STEP: Duration = Duration::from_secs(1);

/// A PC on which this story has played for a while.
pub(crate) struct Pc {
    pub(crate) probe: Arc<SimProbe>,
    /// Its 30 days before, and what comes. It is only in memory.
    pub(crate) history: MemStore,
    /// The time on its clock.
    now: Mono,
}

impl Pc {
    /// `unix_s`: the time of the visitor, so that the history says "today" for today.
    pub(crate) fn new(unix_s: i64) -> Self {
        let ahead = i64::try_from(AHEAD.as_secs()).unwrap_or_default();
        let probe = Arc::new(SimProbe::new(Story::MemoryPressure, 7, unix_s - ahead));
        let history = MemStore::with_past(probe.past());
        probe.record(history.clone());
        let begins = probe.begins();
        let mut pc = Self {
            probe,
            history,
            now: begins,
        };
        pc.probe.pump(begins);
        while pc.now.since(begins) < AHEAD {
            pc.goes_on(STEP);
        }
        pc
    }

    /// So much time passed since the last call. A page in the background stands still for a while;
    /// the PC did not sleep then, it only goes on later.
    pub(crate) fn goes_on(&mut self, passed: Duration) {
        self.now = self.now.plus(passed.min(STEP));
        self.probe.pump(self.now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tasklumen_core::{
        history::{HistoryRead as _, TimeRange},
        rules::VariantId,
    };

    fn finding(pc: &Pc) -> Option<VariantId> {
        let snapshot = pc.probe.latest()?;
        Some(snapshot.verdict.as_ref()?.variant())
    }

    #[test]
    fn the_first_picture_says_that_the_memory_is_nearly_full() {
        let pc = Pc::new(1_766_000_000);
        assert_eq!(finding(&pc), Some(VariantId::MemLowNamed));
        let shown = pc.probe.latest().map(|snapshot| snapshot.unix_s);
        assert_eq!(shown, Some(1_766_000_000));
    }

    #[test]
    fn the_finding_is_in_the_history_beside_the_30_days_before() {
        let (end, days) = (1_766_000_000, 30);
        let start = end - days * 24 * 60 * 60;
        let pc = Pc::new(end);
        let findings = pc.history.verdicts(TimeRange { start, end });
        let begins = end - AHEAD.as_secs() as i64;
        let (before, now): (Vec<_>, Vec<_>) = findings
            .iter()
            .partition(|finding| finding.t_start < begins);
        assert!(!before.is_empty());
        let still_true = now.iter().find(|finding| finding.t_end.is_none());
        let still_true = still_true.map(|finding| finding.variant);
        assert_eq!(still_true, Some(VariantId::MemLowNamed));
    }

    #[test]
    fn it_still_says_so_after_ten_minutes() {
        let mut pc = Pc::new(1_766_000_000);
        for _ in 0..4 * 600 {
            pc.goes_on(Duration::from_millis(250));
        }
        assert_eq!(finding(&pc), Some(VariantId::MemLowNamed));
    }

    #[test]
    fn a_page_in_the_background_is_no_sleeping_pc() {
        let mut pc = Pc::new(1_766_000_000);
        let before = pc.now;
        pc.goes_on(Duration::from_secs(3600));
        assert_eq!(pc.now.since(before), STEP);
        assert_eq!(finding(&pc), Some(VariantId::MemLowNamed));
    }
}

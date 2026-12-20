use super::{Held, NoSpeed, SpeedControl as _, group, paused, stands_still};
use crate::performance::Recent;
use std::sync::Arc;
use tasklumen_core::model::{
    Column, ColumnSet, Consumer, Demand, Mono, Page, ProbeSource, Snapshot, Speed, Surface,
};
use tasklumen_core::rules::{Basis, VerdictState};
use tasklumen_core::sim::{SimProbe, Story};
use tasklumen_i18n::Texts;

/// A window on the simulated PC.
struct Desk {
    source: SimProbe,
    second: u64,
    speed: Speed,
    held: Held,
}

impl Desk {
    /// The speed is chosen after 20 seconds on this page.
    fn new(speed: Speed, page: Page) -> Self {
        Self::after(20, speed, page)
    }

    fn after(second: u64, speed: Speed, page: Page) -> Self {
        let source = SimProbe::new(Story::Calm, 7, 1_766_000_000);
        show(&source, page, &[]);
        for second in 0..=second {
            source.pump(Mono(source.begins().0 + second * 1000));
        }
        source.set_update_speed(speed);
        let held = Held::new(source.latest(), Recent::default());
        Self {
            source,
            second,
            speed,
            held,
        }
    }

    /// Lets so many seconds pass. Returns at which of them the picture changed.
    fn pass(&mut self, seconds: u64) -> Vec<u64> {
        let mut changes = Vec::new();
        for _ in 0..seconds {
            self.second += 1;
            self.source
                .pump(Mono(self.source.begins().0 + self.second * 1000));
            let newest = self.source.latest().unwrap();
            if self.held.news(self.speed, &newest, &Recent::default()) {
                changes.push(self.second);
            }
        }
        changes
    }

    fn picture(&self) -> Arc<Snapshot> {
        self.held.picture().unwrap()
    }

    fn now(&self) -> Option<Mono> {
        self.source.latest().map(|newest| newest.at)
    }
}

fn show(source: &SimProbe, page: Page, rows: &[tasklumen_core::model::ProcId]) {
    source.set_demand(
        Consumer::Window,
        Demand {
            surface: Surface::Visible,
            page,
            columns: ColumnSet::of(&[Column::Name, Column::User, Column::Description]),
            rows: rows.iter().copied().collect(),
            ..Demand::none()
        },
    );
}

#[test]
fn a_low_speed_takes_a_picture_with_every_list_of_processes() {
    let mut desk = Desk::new(Speed::Low, Page::Details);
    let changes = desk.pass(40);
    assert!((9..=11).contains(&changes.len()), "{changes:?}");
    assert!(
        changes.windows(2).all(|pair| pair[1] - pair[0] == 4),
        "{changes:?}"
    );
    let picture = desk.picture();
    assert_eq!(picture.procs.at, picture.at);
}

#[test]
fn a_paused_window_changes_only_when_somebody_asks() {
    let mut desk = Desk::new(Speed::Paused, Page::Details);
    let before = desk.picture();
    assert_eq!(desk.pass(90), [0; 0]);
    assert!(Arc::ptr_eq(&before, &desk.picture()));

    desk.held.ask(desk.now());
    desk.source.measure_now();
    assert_eq!(desk.pass(20), [111, 112]);
    let after = desk.picture();
    assert!(after.procs.at.since(before.procs.at).as_secs() > 80);
}

#[test]
fn a_window_paused_at_once_stands_still_with_the_first_sentence() {
    let mut desk = Desk::after(2, Speed::Paused, Page::Now);
    let state = |desk: &Desk| crate::now::verdict(Some(&desk.picture())).state;
    assert_eq!(state(&desk), VerdictState::Checking);
    let changes = desk.pass(40);
    assert_eq!(state(&desk), VerdictState::Calm);
    assert!(*changes.last().unwrap() < 20, "{changes:?}");
}

#[test]
fn a_page_that_opens_while_the_window_stands_still_gets_what_it_lacks() {
    let mut desk = Desk::new(Speed::Paused, Page::Now);
    assert!(desk.picture().ports.is_none());
    desk.pass(10);
    show(&desk.source, Page::Ports, &[]);
    desk.held.page_opened(desk.now());
    assert!(!desk.pass(8).is_empty());
    assert!(desk.picture().ports.is_some());
    // Now it has everything, so it stands still again, and for a page that lacks nothing too.
    assert_eq!(desk.pass(20), [0; 0]);
    show(&desk.source, Page::Now, &[]);
    desk.held.page_opened(desk.now());
    assert_eq!(desk.pass(20), [0; 0]);
}

#[test]
fn rows_that_come_on_the_screen_get_their_names_and_keep_their_numbers() {
    let mut desk = Desk::new(Speed::Paused, Page::Details);
    let before = desk.picture();
    let row = |picture: &Snapshot| picture.procs.data.value().unwrap().rows[5].clone();
    assert!(row(&before).slow.is_none());
    show(&desk.source, Page::Details, &[row(&before).id]);
    assert_eq!(desk.pass(10).len(), 1);
    let after = desk.picture();
    assert!(row(&after).slow.unwrap().user.value().is_some());
    assert_eq!((after.at, row(&after).cpu), (before.at, row(&before).cpu));
}

#[test]
fn every_speed_says_what_it_does_and_one_is_chosen() {
    let texts = Texts::english();
    let mut lines = Vec::new();
    for speed in [Speed::High, Speed::Normal, Speed::Low, Speed::Paused] {
        let group = group(speed, &texts);
        let chosen: Vec<_> = group.speeds.iter().filter(|(.., chosen)| *chosen).collect();
        assert_eq!(chosen.len(), 1);
        assert_eq!(chosen[0].0, speed);
        lines.push(group.row.text);
    }
    lines.dedup();
    assert_eq!(lines.len(), 4);
    let control = NoSpeed::default();
    assert_eq!(control.speed(), Speed::Normal);
    control.set_speed(Speed::Low);
    assert_eq!(control.speed(), Speed::Low);
}

#[test]
fn an_early_result_counts_no_seconds_while_the_page_stands_still() {
    let texts = Texts::english();
    let source = SimProbe::new(Story::CpuHog, 7, 1_766_000_000);
    for second in 0..=60 {
        source.pump(Mono(source.begins().0 + second * 1000));
    }
    let mut snapshot = (*source.latest().unwrap()).clone();
    let mut verdict = crate::now::verdict(Some(&snapshot));
    let mut states = |early| {
        verdict.early = early;
        verdict.basis = Some(Basis::Measured { s: 9, of: Some(14) });
        snapshot.verdict = Some(Arc::new(verdict.clone()));
        let mut block = crate::now::block(Some(&snapshot), &texts);
        let moving = block.state.clone();
        stands_still(&mut block, &verdict, &texts);
        [moving, block.state].map(Option::unwrap_or_default)
    };
    assert_eq!(
        states(true),
        [
            "Early result, still measuring: 9 of 14 seconds.",
            "Early result. F5 measures again."
        ]
    );
    // A result that is sure has no such line.
    assert_eq!(states(false), ["", ""]);
}
#[test]
fn the_title_bar_says_since_when_the_numbers_stand_still() {
    let desk = Desk::new(Speed::Paused, Page::Now);
    let words = paused(Some(&desk.picture()), 2 * 60 * 60, &Texts::english());
    assert_eq!(words, ["Paused at 21:33:40", "Paused"]);
    assert_eq!(paused(None, 0, &Texts::english()), ["Paused"]);
}

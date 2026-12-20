use super::*;
use tasklumen_core::{
    model::{Mono, Recording},
    sim::{SimProbe, Story},
};

/// What is written about a story of so many seconds, if somebody looks twice in each of them.
fn record(story: Story, seconds: u64) -> (Vec<u8>, bool) {
    let source = SimProbe::new(story, 7, 1_766_000_000);
    let begins = source.begins().0;
    let mut output = Vec::new();
    let mut recording = Writer::new(&mut output);
    for second in 0..seconds {
        source.pump(Mono(begins + second * 1000));
        let snapshot = source.latest().unwrap();
        for _ in 0..2 {
            recording.add(&source.statics(), &snapshot).unwrap();
        }
    }
    let is_full = recording.is_full();
    (output, is_full)
}

#[test]
fn it_can_be_played_again() {
    let (text, is_full) = record(Story::CpuHog, 40);
    assert!(!is_full);
    let recording = Recording::parse(&text).unwrap();
    // Each snapshot is there once.
    assert_eq!(recording.snapshots.len(), 40);
    assert!(recording.header.ram.value().is_some());
    let at: Vec<u64> = recording.snapshots.iter().map(|one| one.at.0).collect();
    assert!(at.windows(2).all(|two| two[1] - two[0] == 1000), "{at:?}");

    // Somebody stopped it in the middle of a line.
    let half = &text[..text.len() - 100];
    assert_eq!(Recording::parse(half).unwrap().snapshots.len(), 39);
}

#[test]
fn no_app_has_its_name() {
    let (text, _) = record(Story::CpuHog, 40);
    let text = String::from_utf8(text).unwrap();
    assert!(text.contains("App-A"));
    for name in ["Lanternfish", "Northwind", "Tambourelle"] {
        assert!(!text.contains(name), "{name}");
    }
}

#[test]
fn it_does_not_grow_for_ever() {
    let most = Recorder::MOST_SNAPSHOTS as u64;
    assert!(!record(Story::Calm, most - 1).1);
    assert!(record(Story::Calm, most).1);
}

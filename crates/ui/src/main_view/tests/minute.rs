//! "Record one minute": from the button to the file, and what is not in the file.

use super::{SAVED, draw, now::now_after, run_until};
use crate::{
    Goes, Page,
    main_view::MainView,
    minute::{self, Stage},
    now,
};
use gpui_kit::{Entity, Modifiers, TestAppContext, VisualTestContext, px, size};
use std::path::PathBuf;
use tasklumen_core::{
    model::{Mono, ProbeSource as _, Recording, Speed},
    rules::{Engine, Frame, Thresholds, Unsure, VerdictState},
    sim::{SimProbe, Story},
};
use tasklumen_i18n::Texts;

fn click(what: &'static str, cx: &mut VisualTestContext) {
    let bounds = cx.debug_bounds(what).unwrap_or_else(|| panic!("no {what}"));
    cx.simulate_click(bounds.center(), Modifiers::default());
    draw(cx);
}

/// Lets the PC run from one second to another, as the window sees it: one reading after the other.
fn pass(source: &SimProbe, seconds: std::ops::RangeInclusive<u64>, cx: &mut VisualTestContext) {
    for second in seconds {
        source.pump(Mono(source.begins().0 + second * 1000));
        draw(cx);
    }
}

fn stage(view: &Entity<MainView>, cx: &mut VisualTestContext) -> Stage {
    view.read_with(cx, |view, _| view.minute.stage().clone())
}

/// What the title bar says about it.
fn said(view: &Entity<MainView>, cx: &mut VisualTestContext) -> String {
    let texts = Texts::english();
    let words = view.read_with(cx, |view, _| view.minute.words(&texts));
    words.first().cloned().unwrap_or_default()
}

/// The button on Now and the line under it.
fn block(view: &Entity<MainView>, cx: &mut VisualTestContext) -> (Option<String>, Option<String>) {
    let texts = Texts::english();
    view.read_with(cx, |view, _| {
        let mut block = now::block(view.source.latest().as_deref(), &texts);
        view.minute.put_into(&mut block, &texts);
        (block.button.map(|button| button.label), block.note)
    })
}

#[gpui_kit::test]
fn one_minute_is_recorded_and_saved_without_names(cx: &mut TestAppContext) {
    let (source, view, cx) = now_after(Story::Calm, 40, cx);
    click("now-button", cx);
    pass(&source, 41..=43, cx);
    assert_eq!(
        super::now::state(&source),
        VerdictState::NotSure(Unsure::Normal)
    );
    assert_eq!(stage(&view, cx), Stage::Idle);
    assert!(cx.debug_bounds("minute").is_none());

    click("now-button", cx);
    assert_eq!(said(&view, cx), "Recording: 0 of 60 seconds");
    pass(&source, 44..=64, cx);
    assert_eq!(said(&view, cx), "Recording: 20 of 60 seconds");
    // The page says what to do meanwhile. It has no button that would begin another one.
    let (button, note) = block(&view, cx);
    assert_eq!(button.as_deref(), Some("Show apps by use"));
    assert!(note.unwrap().starts_with("Recording, 20 of 60 seconds. "));
    // It goes on, whatever page is open.
    cx.update(|window, cx| view.update(cx, |view, cx| view.go_to(Page::Details, window, cx)));
    pass(&source, 65..=104, cx);
    assert_eq!(stage(&view, cx), Stage::Ready);
    assert_eq!(said(&view, cx), "Recorded: 60 seconds");
    pass(&source, 105..=110, cx);
    assert_eq!(said(&view, cx), "Recorded: 60 seconds");

    // "Cancel" in the dialog of Windows writes nothing, and the recording stays.
    let before = SAVED.lock().unwrap().len();
    click("minute-press", cx);
    assert_eq!(stage(&view, cx), Stage::Saving);
    assert!(cx.did_prompt_for_new_path());
    cx.simulate_new_path_selection(|_| None);
    draw(cx);
    assert_eq!(stage(&view, cx), Stage::Ready);
    assert_eq!(SAVED.lock().unwrap().len(), before);

    click("minute-press", cx);
    let file = PathBuf::from("C:/copies").join(minute::FILE);
    cx.simulate_new_path_selection(|_| Some(file.clone()));
    draw(cx);
    assert_eq!(stage(&view, cx), Stage::Saved(minute::FILE.into()));
    let saved = SAVED.lock().unwrap().clone();
    let (_, text) = saved.iter().rfind(|(path, _)| *path == file).unwrap();
    for private in ["Northwind", "Lanternfish", "Mossgate", r":\\"] {
        assert!(!text.contains(private), "{private}");
    }
    let recording = Recording::parse(text.as_bytes()).unwrap();
    assert_eq!(recording.snapshots.len(), 61);
    let mut engine = Engine::new(Thresholds::default());
    for snapshot in &recording.snapshots {
        engine.tick(&Frame::from(snapshot));
    }

    // The words about the file go when the user has read them.
    click("minute-close", cx);
    assert_eq!(stage(&view, cx), Stage::Idle);
    assert!(cx.debug_bounds("minute").is_none());
}

#[gpui_kit::test]
fn a_recording_can_end_early_and_be_discarded(cx: &mut TestAppContext) {
    let (source, view, cx) = now_after(Story::CpuHog, 40, cx);
    // Also without the button on Now: the palette always has it.
    let begin = |cx: &mut VisualTestContext| {
        cx.simulate_keystrokes("ctrl-k");
        draw(cx);
        cx.simulate_input("record one");
        draw(cx);
        cx.simulate_keystrokes("enter");
        draw(cx);
    };
    begin(cx);
    assert_eq!(stage(&view, cx), Stage::Runs);
    // Nothing is there yet, so nothing can be saved.
    click("minute-press", cx);
    assert_eq!(stage(&view, cx), Stage::Idle);

    begin(cx);
    pass(&source, 41..=42, cx);
    click("minute-press", cx);
    assert_eq!(said(&view, cx), "Recorded: 1 second");
    // Nothing begins a new one before this one is saved or gone.
    begin(cx);
    assert_eq!(stage(&view, cx), Stage::Ready);
    cx.simulate_keystrokes("escape");
    draw(cx);
    click("minute-close", cx);
    assert_eq!(stage(&view, cx), Stage::Idle);
    begin(cx);
    assert_eq!(stage(&view, cx), Stage::Runs);
}

#[gpui_kit::test]
fn a_window_that_stands_still_records_every_second(cx: &mut TestAppContext) {
    let (source, view, cx) = now_after(Story::CpuHog, 40, cx);
    view.update(cx, |view, cx| {
        view.choose_speed(Speed::Paused, cx);
        view.record_minute(cx);
    });
    let told = |cx: &mut VisualTestContext| view.read_with(cx, |view, _| view.told_speed);
    assert_eq!(told(cx), Some(Speed::Normal));
    let shown = |cx: &mut VisualTestContext| {
        view.read_with(cx, |view, _| view.latest().map(|shown| shown.seq))
    };
    pass(&source, 41..=50, cx);
    let still = shown(cx);
    pass(&source, 51..=60, cx);
    assert_eq!(shown(cx), still);
    assert_eq!(said(&view, cx), "Recording: 19 of 60 seconds");
    // Both stand in the title bar of a wide window, and the recording goes first in a narrow one.
    assert!(cx.debug_bounds("speed-go-on").is_some());
    cx.simulate_resize(size(px(720.), px(480.)));
    draw(cx);
    let chip = cx.debug_bounds("minute").unwrap();
    assert!(chip.right() < px(720. - 200. - 8. - 138.), "{chip:?}");
    assert!(cx.debug_bounds("speed-go-on").is_none());

    pass(&source, 61..=101, cx);
    assert_eq!(stage(&view, cx), Stage::Ready);
    assert_eq!(told(cx), Some(Speed::Paused));
}

#[gpui_kit::test]
fn the_small_window_at_the_tray_records_in_the_main_one(cx: &mut TestAppContext) {
    let (source, view, cx) = now_after(Story::Calm, 40, cx);
    cx.update(|window, cx| view.update(cx, |view, cx| view.go(Goes::Record, window, cx)));
    run_until(&source, 41);
    draw(cx);
    assert_eq!(stage(&view, cx), Stage::Runs);
}

//! The note at the first start, the small window at the tray and the widget for a screen reader and
//! for the keyboard (`system-surfaces.md` 2.4 to 2.6).

use super::{
    draw, open_with,
    quick_view::{after, is_open},
    reader::{focused, in_front, nodes, told, with_role},
    run_until, sim, widget,
};
use crate::{Goes, WidgetSize, main_view::reach::for_tests::control, now};
use gpui_kit::{KeyUpEvent, Keystroke, TestAppContext, VisualTestContext};
use std::sync::Arc;
use tasklumen_core::{history::NoFile, model::ProbeSource as _, sim::Story};
use tasklumen_i18n::Texts;

/// The key goes down and up again. The window may close by it.
fn tap(key: &'static str, cx: &mut VisualTestContext) {
    cx.simulate_keystrokes(key);
    if is_open(cx) {
        cx.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse(key).unwrap(),
        });
    }
    if is_open(cx) {
        draw(cx);
    }
}

#[gpui_kit::test]
fn the_note_at_the_first_start_is_a_group_with_a_button_and_a_link(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::Calm);
    let (_, cx, _) = open_with(source.clone(), Arc::new(NoFile::first_start()), cx);
    run_until(&source, 5);
    in_front(cx);
    draw(cx);
    let tree = nodes(cx);
    let has = |role: &str, label: &str| {
        let found = with_role(&tree, role);
        assert!(found.iter().any(|one| one["label"] == label), "{found:?}");
    };
    has("Group", "One thing to know");
    has("Heading", "One thing to know");
    has("Group", "History is kept on this PC for 30 days");
    has("Button", "Turn off");
    has("Link", "All settings");
}

#[gpui_kit::test]
fn the_small_window_begins_on_its_button_and_tab_goes_round(cx: &mut TestAppContext) {
    let (source, _, cx, seen) = after(Story::MemoryPressure, 40, cx);
    cx.simulate_accessibility_activation();
    draw(cx);
    let texts = Texts::english();
    let sentence = now::sentence(source.latest().as_deref(), &texts).plain();
    let button = focused(cx);
    assert_eq!(button["role"], "Button", "{button}");
    let name = button["label"].as_str().unwrap().to_owned();
    assert!(name.starts_with("Ask "), "{name}");
    let tree = nodes(cx);
    assert_eq!(with_role(&tree, "Heading")[0]["label"], sentence.as_str());
    let meters = with_role(&tree, "Meter");
    assert_eq!(meters.len(), 5);
    assert!(meters.iter().all(|one| one["label"].is_string()));
    assert_eq!(told(&tree), None);

    // Every word and link that the pointer can press is a stop, and the last leads to the first.
    let mut stops = Vec::new();
    loop {
        tap("tab", cx);
        let stop = focused(cx);
        let label = stop["label"].as_str().unwrap_or_default().to_owned();
        assert!(!label.is_empty(), "{stop} after {stops:?}");
        stops.push(label);
        if stops.last() == Some(&name) {
            break;
        }
        assert!(stops.len() < 10, "{stops:?}");
    }
    for expected in ["Open Tasklumen", "memory, show in Performance"] {
        assert!(stops.iter().any(|one| one == expected), "{stops:?}");
    }

    // While the keyboard is on the button, the sentence waits, so that Enter meets no other button.
    let snapshot = source.latest().unwrap();
    let app = now::block(Some(&snapshot), &texts).button.unwrap().app;
    let apps = snapshot.apps.data.value().unwrap();
    let hog = apps.group(app.unwrap()).unwrap().lead;
    source.end_process(hog).unwrap();
    run_until(&source, 90);
    draw(cx);
    assert_eq!(cx.window_title().as_deref(), Some(sentence.as_str()));
    tap("tab", cx);
    assert_ne!(cx.window_title().as_deref(), Some(sentence.as_str()));
    assert!(is_open(cx) && seen.went.borrow().is_empty());
}

/// Many programs switch the screen reader on in a window, and no key says that one is used.
#[gpui_kit::test]
fn the_sentence_goes_on_without_a_key_and_an_old_press_meets_no_new_button(
    cx: &mut TestAppContext,
) {
    let (source, view, cx, seen) = after(Story::MemoryPressure, 40, cx);
    cx.simulate_accessibility_activation();
    draw(cx);
    let before = cx.window_title().expect("the sentence");
    let button = control(cx.debug_bounds("quick-button").expect("the button"));
    let texts = Texts::english();
    let snapshot = source.latest().unwrap();
    let app = now::block(Some(&snapshot), &texts).button.unwrap().app;
    let apps = snapshot.apps.data.value().unwrap();
    source
        .end_process(apps.group(app.unwrap()).unwrap().lead)
        .unwrap();
    run_until(&source, 90);
    draw(cx);
    assert_ne!(cx.window_title().as_deref(), Some(before.as_str()));
    cx.update(|window, _| button.press(window));
    for _ in 0..5 {
        draw(cx);
    }
    assert!(view.read_with(cx, |view, _| view.said().is_none()));
    assert!(is_open(cx) && seen.went.borrow().is_empty());
}

#[gpui_kit::test]
fn what_came_of_its_button_is_told_and_its_links_open_with_enter(cx: &mut TestAppContext) {
    let (_, _, cx, seen) = after(Story::MemoryPressure, 40, cx);
    cx.simulate_accessibility_activation();
    draw(cx);
    tap("enter", cx);
    draw(cx);
    let asked = "Asked. Northwind Browser may be waiting for your answer.";
    assert_eq!(told(&nodes(cx)).as_deref(), Some(asked));
    // The button is gone, but not the keyboard.
    for _ in 0..10 {
        tap("tab", cx);
        if focused(cx)["label"] == "Open Tasklumen" {
            break;
        }
    }
    assert_eq!(focused(cx)["role"], "Link");
    tap("enter", cx);
    assert!(!is_open(cx));
    assert_eq!(*seen.went.borrow(), [Goes::Open]);
}

#[gpui_kit::test]
fn the_widget_says_the_sentence_and_the_five_readings_in_every_size(cx: &mut TestAppContext) {
    widget::start(cx);
    for size in WidgetSize::ALL {
        let source = sim(Story::MemoryPressure);
        run_until(&source, 40);
        let (_, cx, _) = widget::open(source.clone(), size, cx);
        cx.simulate_accessibility_activation();
        draw(cx);
        let tree = nodes(cx);
        let opens = with_role(&tree, "Button");
        assert_eq!(opens.len(), 1);
        assert_eq!(opens[0]["label"], "Open Tasklumen");
        let actions = opens[0]["on_action"].to_string();
        assert!(actions.contains("Click"), "{actions}");
        let texts = Texts::english();
        let sentence = now::sentence(source.latest().as_deref(), &texts).plain();
        let words = with_role(&tree, "Label");
        assert_eq!(words[0]["value"], sentence.as_str(), "{size:?}");

        // The readings are those of now, also where no tube looks different.
        let heard = |cx: &mut VisualTestContext| {
            let tree = nodes(cx);
            let meters = with_role(&tree, "Meter");
            let heard = meters.iter().map(|one| one["label"].as_str().unwrap());
            let mut heard: Vec<_> = heard.map(str::to_owned).collect();
            heard.sort_unstable();
            heard
        };
        for seconds in [40, 41, 42, 43] {
            run_until(&source, seconds);
            draw(cx);
            let now = now::readings(source.latest().as_deref(), &texts);
            let mut expected = now.map(|one| one.heard);
            expected.sort_unstable();
            assert_eq!(heard(cx), expected, "{size:?} after {seconds} s");
        }
        cx.update(|window, _| window.remove_window());
    }
}

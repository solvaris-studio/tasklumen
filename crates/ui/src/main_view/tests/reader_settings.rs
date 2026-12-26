//! Settings for a screen reader and for the keyboard (`system.md` 14 and 15): what stands there has a
//! role and a name, what came of a press is told once, and nothing needs the pointer.

use super::{
    draw,
    keyboard::{go_to, press},
    open_with,
    reader::{focused, in_front, nodes, told, with_role},
    run_until, sim,
};
use crate::{
    Page,
    main_view::{MainView, reach::for_tests::ask},
    settings::Picking,
};
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};
use serde_json::Value;
use std::sync::Arc;
use tasklumen_core::{
    history::{HistoryControl as _, MemStore, NoFile},
    model::Speed,
    sim::Story,
};

/// Settings on a PC with a month of history.
fn open_settings(
    cx: &mut TestAppContext,
) -> (Entity<MainView>, Arc<NoFile>, &mut VisualTestContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::Calm);
    let history = Arc::new(NoFile::with_past(MemStore::with_past(source.past())));
    let (view, cx, _) = open_with(source.clone(), history.clone(), cx);
    run_until(&source, 5);
    in_front(cx);
    draw(cx);
    go_to(&view, Page::Settings, cx);
    draw(cx);
    (view, history, cx)
}

fn text<'a>(node: &'a Value, key: &str) -> &'a str {
    node[key].as_str().unwrap_or_default()
}

/// Presses Tab until the reader stands on what has this role and this name.
fn tab_to(role: &str, name: &str, cx: &mut VisualTestContext) {
    for _ in 0..60 {
        press("tab", cx);
        let node = focused(cx);
        if node["role"] == role && node["label"] == name {
            return;
        }
    }
    panic!("Tab does not lead to {role} {name}");
}

#[gpui_kit::test]
fn the_reader_can_press_what_is_scrolled_out_of_view(cx: &mut TestAppContext) {
    let (view, _, cx) = open_settings(cx);
    cx.simulate_resize(size(px(720.), px(480.)));
    draw(cx);
    let place = |cx: &mut VisualTestContext| cx.debug_bounds("settings-all").expect("the button");
    assert!(place(cx).top() > px(480.), "{:?}", place(cx));
    // To see it does not press it.
    let at = place(cx);
    cx.update(|window, _| ask(at, false, window));
    for _ in 0..4 {
        draw(cx);
    }
    assert!(place(cx).bottom() < px(480.), "{:?}", place(cx));
    assert!(!view.read_with(cx, |view, _| view.asks()));

    // Away from it again: the press alone leads there too, and comes once.
    view.update(cx, |view, cx| view.scroll_page(-100., cx));
    draw(cx);
    let at = place(cx);
    assert!(at.top() > px(480.), "{at:?}");
    cx.update(|window, _| ask(at, true, window));
    for _ in 0..4 {
        draw(cx);
    }
    assert!(view.read_with(cx, |view, _| view.asks()));
    press("escape", cx);
    for _ in 0..4 {
        draw(cx);
    }
    assert!(!view.read_with(cx, |view, _| view.asks()));
}

/// The list of apps scrolls by itself inside the page. First the list goes there, then the page.
#[gpui_kit::test]
fn the_reader_can_press_an_app_that_its_list_does_not_show(cx: &mut TestAppContext) {
    let (view, _, cx) = open_settings(cx);
    cx.simulate_resize(size(px(720.), px(480.)));
    tab_to("Button", "Add an app", cx);
    press("enter", cx);
    let Picking::Open(apps) = view.read_with(cx, |view, _| view.picking.clone()) else {
        panic!("the apps are listed");
    };
    view.update(cx, |view, cx| view.scroll_page(-100., cx));
    draw(cx);
    let last = Box::leak(format!("settings-choice-{}", apps.len() - 1).into_boxed_str());
    let (first, at) = (
        cx.debug_bounds("settings-choice-0").unwrap(),
        cx.debug_bounds(last).unwrap(),
    );
    // The list is 240 high.
    assert!(at.top() - first.top() > px(240.), "{first:?} {at:?}");
    cx.update(|window, _| ask(at, true, window));
    for _ in 0..5 {
        draw(cx);
    }
    let tree = nodes(cx);
    let question = with_role(&tree, "AlertDialog");
    let expected = format!("Stop recording {}?", apps[apps.len() - 1].name);
    assert_eq!(question.len(), 1, "no question");
    assert_eq!(question[0]["label"], expected.as_str());
}

/// A press on a group would click its middle, and so choose what stands there.
#[gpui_kit::test]
fn the_reader_presses_a_choice_but_not_the_group_around_it(cx: &mut TestAppContext) {
    let (_, _, cx) = open_settings(cx);
    let nodes = nodes(cx);
    let takes_a_press = |node: &Value| {
        let actions = node["on_action"].as_array();
        actions.is_some_and(|actions| actions.iter().any(|action| action == "Click"))
    };
    let groups = with_role(&nodes, "RadioGroup");
    assert!(groups.len() >= 2, "{groups:?}");
    for group in groups {
        assert!(!takes_a_press(group), "{group}");
    }
    let choices = with_role(&nodes, "RadioButton");
    assert!(choices.iter().any(|one| takes_a_press(one)), "{choices:?}");
}

#[gpui_kit::test]
fn the_reader_finds_the_groups_the_switches_and_the_choices(cx: &mut TestAppContext) {
    let (_, _, cx) = open_settings(cx);
    let nodes = nodes(cx);
    let headings = with_role(&nodes, "Heading");
    let named = |level: u64| -> Vec<&str> {
        let of_level = headings.iter().filter(|one| one["level"] == level);
        of_level.map(|one| text(one, "label")).collect()
    };
    // The library counts levels from 0.
    assert_eq!(named(0), ["Settings"]);
    let mut groups = named(1);
    groups.sort_unstable();
    let expected = [
        "AI assistants",
        "Crash reports",
        "History",
        "Task Manager",
        "Tray",
        "Updates",
        "Window",
    ];
    assert_eq!(groups, expected);
    for group in expected {
        let found = with_role(&nodes, "Group");
        assert!(found.iter().any(|one| one["label"] == group), "{group}");
    }

    // A switch says what it switches, on or off, and what that means.
    let switches = with_role(&nodes, "Switch");
    assert!(switches.len() >= 6, "{switches:?}");
    for switch in &switches {
        assert!(!text(switch, "label").is_empty(), "{switch}");
        assert!(!text(switch, "description").is_empty(), "{switch}");
        assert!(
            ["True", "False"].contains(&text(switch, "toggled")),
            "{switch}"
        );
    }
    let keep = switches
        .iter()
        .find(|one| one["label"] == "Keep a history on this PC");
    assert_eq!(keep.expect("the history")["toggled"], "True");

    // Each choice is a group with one chosen button, and the buttons count from 0.
    let choices = with_role(&nodes, "RadioGroup");
    let names: Vec<_> = choices.iter().map(|one| text(one, "label")).collect();
    for name in ["Update speed", "Keep for", "Floating widget"] {
        assert!(names.contains(&name), "{names:?}");
    }
    let sizes: u64 = choices
        .iter()
        .map(|one| one["size_of_set"].as_u64().expect("a size"))
        .sum();
    let buttons = with_role(&nodes, "RadioButton");
    assert_eq!(buttons.len() as u64, sizes);
    let chosen: Vec<_> = buttons
        .iter()
        .filter(|one| one["toggled"] == "True")
        .map(|one| text(one, "label"))
        .collect();
    assert_eq!(chosen.len(), choices.len(), "{chosen:?}");
    assert!(chosen.contains(&"Normal"), "{chosen:?}");
    for button in with_role(&nodes, "Button") {
        assert!(!text(button, "label").is_empty(), "{button}");
    }
}

#[gpui_kit::test]
fn every_stop_of_the_tab_key_says_what_it_is(cx: &mut TestAppContext) {
    let (_, _, cx) = open_settings(cx);
    let mut seen = Vec::new();
    for _ in 0..40 {
        press("tab", cx);
        let node = focused(cx);
        let (role, label) = (text(&node, "role"), text(&node, "label"));
        assert!(!label.is_empty(), "{node} after {seen:?}");
        assert!(!["", "GenericContainer", "Group"].contains(&role), "{node}");
        seen.push(format!("{role} {label}"));
    }
    for expected in [
        "RadioButton Normal",
        "Switch Start with Windows",
        "Button Add an app",
        "Button Delete all",
        "Switch Check once a day for a new version",
    ] {
        assert!(
            seen.iter().any(|one| one == expected),
            "{expected}: {seen:?}"
        );
    }
}

#[gpui_kit::test]
fn the_arrows_choose_but_not_where_a_choice_deletes(cx: &mut TestAppContext) {
    let (view, history, cx) = open_settings(cx);
    let speed = |cx: &mut VisualTestContext| view.read_with(cx, |view, _| view.speed());
    tab_to("RadioButton", "Normal", cx);
    for (key, now, name) in [
        ("right", Speed::Low, "Low"),
        ("left", Speed::Normal, "Normal"),
        ("up", Speed::High, "High"),
        ("left", Speed::High, "High"),
        ("down", Speed::Normal, "Normal"),
    ] {
        press(key, cx);
        assert_eq!(speed(cx), now, "{key}");
        // The keyboard stays, and the reader follows to the chosen one.
        assert_eq!(focused(cx)["label"], name, "{key}");
    }
    // Paused: the button in the title bar says since when.
    press("end", cx);
    let tree = nodes(cx);
    let buttons = with_role(&tree, "Button");
    let go_on = buttons.iter().find(|one| one["label"] == "Go on");
    let since = text(go_on.expect("Go on"), "description");
    assert!(since.starts_with("Paused"), "{since}");
    press("up up", cx);
    assert_eq!(speed(cx), Speed::Normal);

    // A shorter time deletes what is older, so it has to be pressed.
    let days = history.state().keep_days;
    let chosen = nodes(cx)
        .iter()
        .filter(|one| one["role"] == "RadioButton" && one["toggled"] == "True")
        .map(|one| text(one, "label").to_owned())
        .find(|name| name.ends_with(" days") || name.ends_with(" day"))
        .expect("a number of days");
    tab_to("RadioButton", &chosen, cx);
    for key in ["left", "right", "home", "end"] {
        press(key, cx);
        assert_eq!(history.state().keep_days, days, "{key}");
    }
}

#[gpui_kit::test]
fn what_came_of_a_press_is_told_once_and_the_keyboard_stays(cx: &mut TestAppContext) {
    let (view, history, cx) = open_settings(cx);
    assert_eq!(told(&nodes(cx)), None, "what stands there is no news");

    // "1 hour" goes, and "Go on" comes in its place.
    tab_to("Button", "1 hour", cx);
    press("enter", cx);
    let words = told(&nodes(cx)).expect("the pause is told");
    assert!(words.starts_with("The history is paused until "), "{words}");
    assert_eq!(focused(cx)["label"], "Go on");
    press("space", cx);
    assert!(history.state().paused_until.is_none());
    assert_eq!(focused(cx)["label"], "1 hour");

    // The question gives the keyboard back to the button that opened it.
    tab_to("Button", "Delete all", cx);
    press("enter", cx);
    let alert = nodes(cx);
    let alert = with_role(&alert, "AlertDialog");
    assert_eq!(alert.len(), 1);
    assert_eq!(alert[0]["label"], "Delete all history?");
    press("escape", cx);
    assert_eq!(focused(cx)["label"], "Delete all");
    press("enter tab tab", cx);
    assert!(view.read_with(cx, |view, _| view.asks()));
    assert_eq!(focused(cx)["label"], "Delete all");
    press("enter", cx);
    assert!(!view.read_with(cx, |view, _| view.asks()));
    let words = told(&nodes(cx)).expect("the end of it is told");
    assert!(words.contains("History deleted."), "{words}");
    for _ in 0..3 {
        draw(cx);
        assert_eq!(told(&nodes(cx)).as_ref(), Some(&words), "only once");
    }
    assert_eq!(view.read_with(cx, |view, _| view.page), Page::Settings);
}

#[gpui_kit::test]
fn an_app_that_is_not_to_be_recorded_is_chosen_with_the_keys(cx: &mut TestAppContext) {
    let (view, history, cx) = open_settings(cx);
    let picking = |cx: &mut VisualTestContext| view.read_with(cx, |view, _| view.picking.clone());
    tab_to("Button", "Add an app", cx);
    press("enter", cx);
    let Picking::Open(apps) = picking(cx) else {
        panic!("the apps are listed");
    };
    let tree = nodes(cx);
    let lists = with_role(&tree, "ListBox");
    assert_eq!(lists.len(), 1);
    assert_eq!(lists[0]["size_of_set"], apps.len());
    let place = |cx: &mut VisualTestContext| {
        let node = focused(cx);
        assert_eq!(node["role"], "ListBoxOption");
        assert_eq!(node["selected"], true);
        let at = node["position_in_set"].as_u64().unwrap() as usize;
        assert_eq!(node["label"], apps[at].name);
        at
    };
    assert_eq!(place(cx), 0);
    press("down down up", cx);
    assert_eq!(place(cx), 1);
    press("end", cx);
    assert_eq!(place(cx), apps.len() - 1);

    // Esc closes the list and stays on the page, with the keyboard where it was.
    press("escape", cx);
    assert_eq!(picking(cx), Picking::Closed);
    assert_eq!(focused(cx)["label"], "Add an app");
    press("enter down enter", cx);
    let question = nodes(cx);
    let question = with_role(&question, "AlertDialog");
    let expected = format!("Stop recording {}?", apps[1].name);
    assert_eq!(question[0]["label"], expected.as_str());
    press("tab tab", cx);
    assert_eq!(focused(cx)["label"], "Stop recording");
    press("enter", cx);
    assert_eq!(history.state().not_recorded, [apps[1].clone()]);
    // Its row has a button to take it back, named after the app.
    let tree = nodes(cx);
    let rows = with_role(&tree, "Group");
    assert!(rows.iter().any(|one| one["label"] == apps[1].name.as_str()));
}

#[gpui_kit::test]
fn what_is_off_says_why(cx: &mut TestAppContext) {
    let (_, history, cx) = open_settings(cx);
    history.set_keep(false);
    draw(cx);
    let tree = nodes(cx);
    let why = "There is no history while it is off.";
    let off = |role: &str| {
        let found = with_role(&tree, role);
        let found = found.iter().filter(|one| one["description"] == why);
        found
            .map(|one| text(one, "label").to_owned())
            .collect::<Vec<_>>()
    };
    let buttons = off("Button");
    for name in [
        "1 hour",
        "Until tomorrow",
        "Add an app",
        "Save",
        "Delete all",
    ] {
        assert!(buttons.iter().any(|one| one == name), "{name}: {buttons:?}");
    }
    assert!(!off("RadioButton").is_empty());
}

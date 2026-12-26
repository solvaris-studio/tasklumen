//! Look back for a screen reader and for the keyboard (`system-surfaces.md` 2.2, `system.md` 15).

use super::{
    draw,
    keyboard::press,
    open_with,
    reader::{focused, in_front, nodes, with_role},
    run_until, sim,
};
use crate::{look_back::Shown, main_view::MainView};
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};
use serde_json::Value;
use std::sync::Arc;
use tasklumen_core::{
    history::{HistoryControl as _, MemStore, NoFile},
    sim::Story,
};

/// The last 24 hours of a PC with a month of history.
fn open_day(cx: &mut TestAppContext) -> (Entity<MainView>, Arc<NoFile>, &mut VisualTestContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::Calm);
    let history = Arc::new(NoFile::with_past(MemStore::with_past(source.past())));
    let (view, cx, _) = open_with(source.clone(), history.clone(), cx);
    run_until(&source, 5);
    in_front(cx);
    draw(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.open_look_back(1, None, window, cx));
    });
    for _ in 0..3 {
        draw(cx);
    }
    (view, history, cx)
}

fn shown(view: &Entity<MainView>, cx: &mut VisualTestContext) -> Shown {
    view.read_with(cx, |view, _| view.shown_look_back().unwrap())
}

fn label(node: &Value) -> &str {
    node["label"].as_str().unwrap_or_default()
}

#[gpui_kit::test]
fn the_last_hour_on_now_is_a_link_that_says_how_often_it_was_above_the_line(
    cx: &mut TestAppContext,
) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::Calm);
    let history = Arc::new(NoFile::with_past(MemStore::with_past(source.past())));
    let (view, cx, _) = open_with(source.clone(), history, cx);
    // High enough for the picture under the words.
    cx.simulate_resize(size(px(1120.), px(1200.)));
    // The start is settled with a frame that has data. The news after it asks for the hour.
    for seconds in [2, 15] {
        run_until(&source, seconds);
        for _ in 0..3 {
            draw(cx);
        }
    }
    in_front(cx);
    for _ in 0..3 {
        draw(cx);
    }
    let tree = nodes(cx);
    let headings = with_role(&tree, "Heading");
    let title = headings
        .iter()
        .find(|one| label(one).starts_with("The last hour, "))
        .unwrap_or_else(|| panic!("no heading: {headings:?}"));
    // The second level: the library counts from 0.
    assert_eq!(title["level"], 1, "{title}");
    let links = with_role(&tree, "Link");
    let event = links.iter().find(|one| label(one).contains("Lanternfish"));
    assert!(event.is_some(), "{links:?}");
    let hour = links
        .iter()
        .find(|one| label(one).starts_with("The last hour. "))
        .unwrap_or_else(|| panic!("no hour: {links:?}"));
    assert!(label(hour).ends_with(" above the line."), "{hour}");

    // Enter opens Look back over the hour, as a click does.
    for _ in 0..20 {
        press("tab", cx);
        if label(&focused(cx)).starts_with("The last hour. ") {
            break;
        }
    }
    press("enter", cx);
    let (page, range) = view.read_with(cx, |view, _| (view.page, view.look_back.range));
    assert_eq!((page, range), (crate::Page::LookBack, 0));
}

#[gpui_kit::test]
fn the_findings_are_a_list_that_the_arrows_walk_through(cx: &mut TestAppContext) {
    let (view, _, cx) = open_day(cx);
    let day = shown(&view, cx);
    let count = day.findings.len();
    assert!(count >= 2, "{count} findings");
    let tree = nodes(cx);
    let lists = with_role(&tree, "ListBox");
    assert_eq!(lists.len(), 1);
    assert_eq!(lists[0]["label"], "What slowed the PC down");
    assert_eq!(lists[0]["size_of_set"], count);
    assert_eq!(with_role(&tree, "ListBoxOption").len(), count);

    // The list has the keyboard. The newest is on top, and the oldest is the last.
    press("home", cx);
    let mut walked = Vec::new();
    for at in 0..count {
        let node = focused(cx);
        assert_eq!(node["role"], "ListBoxOption", "{node}");
        assert_eq!(node["selected"], true);
        assert_eq!(node["position_in_set"], at);
        // "14:05, Processor busy: Lanternfish Video, 3 min", and then what Tasklumen said.
        assert!(label(&node).matches(", ").count() >= 2, "{node}");
        let said = shown(&view, cx).said.expect("what was said").sentence;
        assert_eq!(node["description"], said.plain());
        assert_eq!(shown(&view, cx).chosen, Some(day.findings[count - 1 - at]));
        walked.push(label(&node).to_owned());
        press("down", cx);
    }
    walked.dedup();
    assert_eq!(walked.len(), count, "{walked:?}");
    press("home", cx);
    assert_eq!(focused(cx)["position_in_set"], 0);
    press("end", cx);
    assert_eq!(focused(cx)["position_in_set"], count - 1);

    // A row of yesterday says so itself, because the heading over it is not read with it.
    let has_days = day
        .rows
        .iter()
        .any(|row| matches!(row, crate::look_back::Row::Day(_)));
    let day = |one: &String| one.starts_with("Today, ") || one.starts_with("Yesterday, ");
    assert_eq!(walked.iter().all(day), has_days, "{walked:?}");
}

#[gpui_kit::test]
fn the_picture_is_one_text_and_the_page_has_its_headings(cx: &mut TestAppContext) {
    let (view, _, cx) = open_day(cx);
    press("home", cx);
    let day = shown(&view, cx);
    let tree = nodes(cx);
    let pictures = with_role(&tree, "Figure");
    assert_eq!(pictures.len(), 1, "{pictures:?}");
    let words = label(pictures[0]);
    let count = day.times_above();
    assert!(words.starts_with("24 hours. "), "{words}");
    assert!(words.contains(" to now. "), "{words}");
    let above = match count {
        0 => "Nothing was above the line.".to_owned(),
        1 => "Once above the line.".to_owned(),
        _ => format!("{count} times above the line."),
    };
    assert!(words.contains(&above), "{above}: {words}");
    // Why there are holes in it, with the day.
    for (times, why) in day.holes.iter().filter_map(|hole| hole.heard.as_ref()) {
        assert!(
            times.starts_with("Today ") || times.starts_with("Yesterday "),
            "{times}"
        );
        let gap = format!("{times}, {why}.");
        assert!(words.contains(&gap), "{gap}: {words}");
    }

    let headings = with_role(&tree, "Heading");
    let title = headings.iter().find(|one| one["level"] == 0);
    assert_eq!(label(title.expect("a title")), day.title.plain());
    let said = headings.iter().find(|one| one["level"] == 1);
    let said = label(said.expect("what was said"));
    assert!(said.starts_with("What Tasklumen said at "), "{said}");
    let buttons = with_role(&tree, "Button");
    assert!(buttons.iter().any(|one| label(one) == "Back"));
}

/// Not only for a screen reader: a click beside the list keeps the arrows for the list.
#[gpui_kit::test]
fn a_click_beside_the_list_keeps_the_arrows_working(cx: &mut TestAppContext) {
    let (view, _, cx) = open_day(cx);
    press("home", cx);
    let newest = shown(&view, cx).chosen;
    let window = cx.update(|window, _| window.viewport_size());
    let beside = gpui_kit::point(window.width - px(12.), window.height - px(12.));
    cx.simulate_click(beside, gpui_kit::Modifiers::default());
    draw(cx);
    assert_eq!(shown(&view, cx).chosen, newest);
    press("down", cx);
    let next = shown(&view, cx).chosen;
    assert!(next.is_some() && next != newest, "{next:?}");
}

/// The gap at the end is there also when nobody wrote down why.
#[gpui_kit::test]
fn a_history_that_ended_is_heard_as_a_gap(cx: &mut TestAppContext) {
    let (view, _, cx) = open_day(cx);
    view.update(cx, |view, cx| {
        let (_, answer) = view.look_back.answer.as_mut().expect("an answer");
        let last = answer.buckets.iter().map(|bucket| bucket.t).max().unwrap();
        answer.buckets.retain(|bucket| bucket.t < last - 3 * 3600);
        answer.gaps.clear();
        cx.notify();
    });
    let heard = view.read_with(cx, |view, _| {
        view.look_heard(&view.shown_look_back().unwrap())
    });
    assert!(heard.ends_with(", Nothing was measured here."), "{heard}");
}

#[gpui_kit::test]
fn the_range_is_a_choice_that_says_why_some_of_it_is_off(cx: &mut TestAppContext) {
    let (view, history, cx) = open_day(cx);
    history.keep_for(7);
    draw(cx);
    let tree = nodes(cx);
    let groups = with_role(&tree, "RadioGroup");
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0]["label"], "Time that is shown");
    let off = with_role(&tree, "RadioButton");
    let off: Vec<_> = off
        .iter()
        .filter(|one| one["description"] == "The history is not kept that long.")
        .collect();
    assert_eq!(off.len(), 1, "{off:?}");

    // From the list Shift+Tab leads to it. Left and Right choose, Up and Down are for the list.
    for _ in 0..20 {
        press("shift-tab", cx);
        if focused(cx)["role"] == "RadioButton" {
            break;
        }
    }
    assert_eq!(focused(cx)["label"], "24 hours");
    let range = |cx: &mut VisualTestContext| view.read_with(cx, |view, _| view.look_back.range);
    press("right", cx);
    assert_eq!(range(cx), 2);
    // 30 days cannot be chosen.
    press("right", cx);
    assert_eq!(range(cx), 2);
    press("left left", cx);
    assert_eq!(range(cx), 0);
    press("end", cx);
    assert_eq!(range(cx), 2);
    draw(cx);
    press("down", cx);
    assert_eq!(range(cx), 2);
    assert_eq!(focused(cx)["role"], "ListBoxOption");
}

#[gpui_kit::test]
fn without_a_history_the_page_says_so_and_leads_to_settings(cx: &mut TestAppContext) {
    let (_, history, cx) = open_day(cx);
    history.set_keep(false);
    for _ in 0..2 {
        draw(cx);
    }
    let tree = nodes(cx);
    let headings = with_role(&tree, "Heading");
    assert_eq!(label(headings[0]), "Look back needs the history.");
    let links = with_role(&tree, "Link");
    assert!(links.iter().any(|one| label(one) == "Open Settings"));
    assert!(with_role(&tree, "ListBox").is_empty());
}

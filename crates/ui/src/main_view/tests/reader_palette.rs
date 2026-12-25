//! The command palette for a screen reader (`system-pages.md` 6). The keyboard stays in the field, so
//! what the arrows choose is told.

use super::{
    draw,
    keyboard::press,
    now::now_after,
    reader::{focused, in_front, nodes, told, with_role},
};
use gpui_kit::{TestAppContext, VisualTestContext};
use std::time::Duration;
use tasklumen_core::sim::Story;

/// Nobody types for this long.
fn wait(milliseconds: u64, cx: &mut VisualTestContext) {
    cx.executor()
        .advance_clock(Duration::from_millis(milliseconds));
    draw(cx);
}

#[gpui_kit::test]
fn the_list_is_there_and_the_chosen_entry_is_told(cx: &mut TestAppContext) {
    let (_, view, cx) = now_after(Story::CpuHog, 40, cx);
    in_front(cx);
    press("ctrl-k", cx);
    let field = focused(cx);
    assert_eq!(field["role"], "ComboBox", "{field}");
    assert_eq!(field["label"], "App, page, command, file or port");

    let entries = view.read_with(cx, |view, _| view.palette_entries());
    let tree = nodes(cx);
    let lists = with_role(&tree, "ListBox");
    assert_eq!(lists.len(), 1);
    assert_eq!(lists[0]["size_of_set"], entries.len());
    let options = with_role(&tree, "ListBoxOption");
    assert_eq!(options.len(), entries.len());
    let chosen = |tree: &[serde_json::Value]| {
        let options = with_role(tree, "ListBoxOption");
        let chosen: Vec<_> = options
            .iter()
            .filter(|one| one["selected"] == true)
            .collect();
        assert_eq!(chosen.len(), 1);
        chosen[0]["position_in_set"].as_u64().unwrap()
    };
    assert_eq!(chosen(&tree), 0);

    press("down", cx);
    let tree = nodes(cx);
    assert_eq!(chosen(&tree), 1);
    assert_eq!(told(&tree), Some(entries[1].words.clone()));
    press("up", cx);
    assert_eq!(told(&nodes(cx)), Some(entries[0].words.clone()));
    // The keys stayed in the field all the time.
    assert_eq!(focused(cx)["role"], "ComboBox");
}

#[gpui_kit::test]
fn the_number_of_entries_is_told_once_nobody_types(cx: &mut TestAppContext) {
    let (_, view, cx) = now_after(Story::CpuHog, 40, cx);
    in_front(cx);
    press("ctrl-k", cx);
    let before = told(&nodes(cx));
    cx.simulate_input("lan");
    wait(400, cx);
    cx.simulate_input("tern");
    wait(400, cx);
    assert_eq!(told(&nodes(cx)), before, "not into the typing");
    wait(200, cx);
    let words = told(&nodes(cx)).expect("the number of entries");
    let count = view.read_with(cx, |view, _| view.palette_entries().len());
    let expected = format!("{count} entries. Lanternfish Video, ");
    assert!(words.starts_with(&expected), "{words}");

    cx.simulate_input("zzz");
    wait(600, cx);
    let nothing = "Nothing here is called “lanternzzz”.";
    assert_eq!(told(&nodes(cx)).as_deref(), Some(nothing));

    // Closed: what waited is not told any more.
    cx.simulate_input("z");
    press("escape", cx);
    wait(600, cx);
    assert_eq!(told(&nodes(cx)).as_deref(), Some(nothing));
}

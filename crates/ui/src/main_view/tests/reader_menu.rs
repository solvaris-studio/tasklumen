//! The menu of a row for a screen reader and for the keyboard (`system.md` 14 and 15).

use super::{
    draw,
    keyboard::{go_to, press},
    now::now_after,
    reader::{focused, in_front, nodes, told, with_role},
};
use crate::Page;
use gpui_kit::TestAppContext;
use tasklumen_core::{model::RowRef, sim::Story};
use tasklumen_i18n::Texts;

#[gpui_kit::test]
fn the_menu_has_its_entries_with_their_keys_and_the_reader_follows(cx: &mut TestAppContext) {
    let (source, view, cx) = now_after(Story::CpuHog, 40, cx);
    in_front(cx);
    go_to(&view, Page::Processes, cx);
    let texts = Texts::english();
    let hog = {
        use tasklumen_core::model::ProbeSource as _;
        let snapshot = source.latest().unwrap();
        let apps = snapshot.apps.data.value().unwrap();
        let mut apps = apps.iter();
        let hog = apps.find(|group| texts.title(&group.title) == "Lanternfish Video");
        hog.unwrap().id
    };
    view.update(cx, |view, cx| {
        view.select(Some(RowRef::App(hog)));
        cx.notify();
    });
    draw(cx);
    press("shift-f10", cx);

    let tree = nodes(cx);
    let menus = with_role(&tree, "Menu");
    assert_eq!(menus.len(), 1);
    assert_eq!(menus[0]["label"], "Lanternfish Video");
    assert_eq!(menus[0]["size_of_set"], 6);
    let items = with_role(&tree, "MenuItem");
    assert_eq!(items.len(), 6);
    let mut places: Vec<_> = items
        .iter()
        .map(|item| item["position_in_set"].as_u64().unwrap())
        .collect();
    places.sort_unstable();
    assert_eq!(places, [0, 1, 2, 3, 4, 5]);
    let keys = |name: &str| {
        let item = items.iter().find(|item| {
            let label = item["label"].as_str().unwrap_or_default();
            label.starts_with(name)
        });
        item.unwrap_or_else(|| panic!("{name}: {items:?}"))["keyboard_shortcut"].clone()
    };
    assert_eq!(keys("End task"), "Delete");
    assert_eq!(keys("Copy"), "Ctrl+C");

    // The first entry has the keyboard, and the arrows pass over the lines and what is off.
    let first = focused(cx);
    assert_eq!(first["role"], "MenuItem", "{first}");
    assert_eq!(first["position_in_set"], 0);
    press("end", cx);
    assert_eq!(focused(cx)["position_in_set"], 5);
    press("home", cx);
    assert_eq!(focused(cx)["position_in_set"], 0);

    // What came of it is told.
    press("enter", cx);
    let note = view.read_with(cx, |view, _| view.note.clone());
    assert!(note.is_some());
    assert_eq!(told(&nodes(cx)), note);
    assert!(with_role(&nodes(cx), "Menu").is_empty());
}

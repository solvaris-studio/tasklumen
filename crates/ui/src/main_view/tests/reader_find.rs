//! Find for a screen reader (`system-pages.md` 6): the field, the end of a search said once, and the
//! list with its values.

use super::{
    draw,
    find::{FILM, open_find},
    keyboard::press,
    reader::{focused, in_front, nodes, told, with_role},
    run_until,
};
use gpui_kit::{TestAppContext, VisualTestContext};

/// Looks for this, as somebody who types it.
fn look_for(what: &str, cx: &mut VisualTestContext) {
    cx.simulate_input(what);
    press("enter", cx);
}

#[gpui_kit::test]
fn the_end_of_a_search_is_told_once_and_the_hits_are_a_grid(cx: &mut TestAppContext) {
    let (_, view, cx) = open_find(cx);
    in_front(cx);
    draw(cx);
    let field = focused(cx);
    assert_eq!(field["role"], "SearchInput", "{field}");
    assert_eq!(field["label"], "A file, a folder or a port number");

    look_for(FILM, cx);
    let words = "Lanternfish Video has this file open.";
    for _ in 0..3 {
        assert_eq!(told(&nodes(cx)).as_deref(), Some(words));
        draw(cx);
    }
    let tree = nodes(cx);
    assert_eq!(with_role(&tree, "Heading")[0]["label"], words);
    let grids = with_role(&tree, "Grid");
    assert_eq!(grids.len(), 1);
    let rows = view.read_with(cx, |view, _| view.shown_find().table.unwrap().rows.len());
    assert_eq!(grids[0]["row_count"], rows + 1);
    let heads = with_role(&tree, "ColumnHeader").len();
    assert!(heads >= 3, "{heads}");
    assert_eq!(grids[0]["column_count"], heads);

    // The row says what its columns say, so that nobody has to walk through them.
    press("down", cx);
    let row = focused(cx);
    assert_eq!(row["role"], "Row", "{row}");
    assert_eq!(row["label"], "Lanternfish Video");
    // It is the active one. Marked as chosen, Windows would not offer to press it.
    assert_eq!(row.get("selected"), None, "{row}");
    assert!(row["on_action"].to_string().contains("Click"), "{row}");
    let values = row["description"].as_str().unwrap();
    assert!(values.contains("Uses harvest.mp4"), "{values}");
    assert!(values.contains("How sure Certain"), "{values}");
    // Its buttons have names, also those that are off.
    for button in with_role(&tree, "Button") {
        assert!(
            button["label"]
                .as_str()
                .is_some_and(|name| !name.is_empty())
        );
    }
}

/// Who starts the reader now finds the end on the page, as everything else that was there before.
#[gpui_kit::test]
fn a_search_that_ended_before_the_reader_came_is_no_news(cx: &mut TestAppContext) {
    let (_, _, cx) = open_find(cx);
    look_for(FILM, cx);
    draw(cx);
    in_front(cx);
    for _ in 0..2 {
        draw(cx);
        assert_eq!(told(&nodes(cx)), None);
    }
}

#[gpui_kit::test]
fn a_port_is_told_when_it_is_found_and_not_while_it_is_looked_for(cx: &mut TestAppContext) {
    let (source, _, cx) = open_find(cx);
    in_front(cx);
    draw(cx);
    let before = told(&nodes(cx));
    look_for("7432", cx);
    assert_eq!(told(&nodes(cx)), before);
    run_until(&source, 36);
    draw(cx);
    let words = "Bluethistle Database 18 is using port 7432.";
    assert_eq!(told(&nodes(cx)).as_deref(), Some(words));
}

#[gpui_kit::test]
fn what_is_no_path_and_no_port_is_told_each_time(cx: &mut TestAppContext) {
    let (_, _, cx) = open_find(cx);
    in_front(cx);
    draw(cx);
    let wrong = "This is not a path or a port number.";
    look_for("harvest", cx);
    let first = told(&nodes(cx)).expect("told");
    assert_eq!(first.trim_end(), wrong);
    // It stands on the page as well.
    let tree = nodes(cx);
    let labels = with_role(&tree, "Label");
    assert!(labels.iter().any(|one| one["value"] == wrong), "{labels:?}");
    look_for("s", cx);
    let second = told(&nodes(cx)).expect("told again");
    assert_eq!(second.trim_end(), wrong);
    assert_ne!(first, second, "other words, or the reader says nothing");
}

#[gpui_kit::test]
fn another_computer_is_a_question_with_its_reason(cx: &mut TestAppContext) {
    let (_, _, cx) = open_find(cx);
    in_front(cx);
    look_for(r"\\files-01\shared\Harvest.pdf", cx);
    let tree = nodes(cx);
    let asks = with_role(&tree, "AlertDialog");
    assert_eq!(asks.len(), 1);
    let title = asks[0]["label"].as_str().unwrap();
    assert!(title.contains("another computer, files-01"), "{title}");
    let why = asks[0]["description"].as_str().unwrap();
    assert!(why.contains("Windows signs in to files-01"), "{why}");
    // Tab goes from one answer to the other, and Enter gives the one it is on.
    let mut answers = Vec::new();
    for _ in 0..4 {
        press("tab", cx);
        answers.push(focused(cx)["label"].as_str().unwrap().to_owned());
    }
    for answer in ["Do not look", "Look on files-01"] {
        assert!(answers.iter().any(|one| one == answer), "{answers:?}");
    }
}

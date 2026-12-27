//! The page Find in its window: from a key or a click to what stands on the page.

use super::{draw, open, run_until, sim};
use crate::{
    Page,
    find::{Asked, Search, Shown, What},
    main_view::MainView,
};
use gpui_kit::{
    Entity, ExternalPaths, FileDropEvent, Focusable as _, Modifiers, TestAppContext,
    VisualTestContext, point, px,
};
use std::{path::PathBuf, sync::Arc};
use tasklumen_core::model::{ProbeSource as _, RequestId};
use tasklumen_core::sim::{SimProbe, Story};

pub(super) const FILM: &str = r"C:\Films\harvest.mp4";

/// A window with the page open, on a PC that runs for half a minute.
pub(super) fn open_find(
    cx: &mut TestAppContext,
) -> (Arc<SimProbe>, Entity<MainView>, &mut VisualTestContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::CpuHog);
    let (view, cx, _) = open(source.clone(), cx);
    run_until(&source, 30);
    draw(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.open_page(Page::Ports, window, cx));
    });
    draw(cx);
    (source, view, cx)
}

fn click(id: &'static str, cx: &mut VisualTestContext) {
    let bounds = cx
        .debug_bounds(id)
        .unwrap_or_else(|| panic!("no button {id}"));
    cx.simulate_click(bounds.center(), Modifiers::default());
    draw(cx);
}

fn shown(view: &Entity<MainView>, cx: &mut VisualTestContext) -> Shown {
    cx.update(|_, cx| view.read(cx).shown_find())
}

fn title(view: &Entity<MainView>, cx: &mut VisualTestContext) -> String {
    shown(view, cx).title.plain()
}

fn page(view: &Entity<MainView>, cx: &mut VisualTestContext) -> Page {
    cx.update(|_, cx| view.read(cx).page)
}

fn what(view: &Entity<MainView>, cx: &mut VisualTestContext) -> What {
    cx.update(|_, cx| view.read(cx).find.what.clone())
}

/// The text of the field, and whether it has the keyboard.
fn field(view: &Entity<MainView>, cx: &mut VisualTestContext) -> (String, bool) {
    cx.update(|window, cx| {
        let (field, _) = view.read(cx).find_field.as_ref().unwrap();
        let focused = field.focus_handle(cx).is_focused(window);
        (field.read(cx).value().to_string(), focused)
    })
}

#[gpui_kit::test]
fn a_port_is_looked_for_with_enter_and_not_while_it_is_typed(cx: &mut TestAppContext) {
    let (source, view, cx) = open_find(cx);
    assert_eq!(field(&view, cx), (String::new(), true));
    cx.simulate_input("7432");
    draw(cx);
    assert_eq!(what(&view, cx), What::Nothing);
    assert!(source.latest().unwrap().ports.is_none());
    cx.simulate_keystrokes("enter");
    draw(cx);
    assert_eq!(what(&view, cx), What::Port(7432));
    // The ports are read from now on, and the only row is selected once they are there.
    run_until(&source, 36);
    draw(cx);
    assert_eq!(
        title(&view, cx),
        "Bluethistle Database 18 is using port 7432."
    );
    assert!(shown(&view, cx).chosen().is_some());

    // Esc leads back to Processes, and nothing is kept of it.
    cx.simulate_keystrokes("escape");
    draw(cx);
    assert_eq!(page(&view, cx), Page::Processes);
    assert_eq!(what(&view, cx), What::Nothing);
    click("find", cx);
    assert_eq!(page(&view, cx), Page::Ports);
    assert_eq!(field(&view, cx), (String::new(), true));
    // The engine keeps the last list for a moment, but does not read it again.
    let read = |source: &SimProbe| source.latest().unwrap().ports.as_ref().map(|it| it.at);
    run_until(&source, 40);
    let last = read(&source);
    run_until(&source, 60);
    assert!(read(&source).is_none_or(|at| Some(at) == last));
}

#[gpui_kit::test]
fn what_is_no_path_and_no_port_says_so_until_it_is_changed(cx: &mut TestAppContext) {
    let (_, view, cx) = open_find(cx);
    cx.simulate_input("harvest");
    cx.simulate_keystrokes("enter");
    draw(cx);
    assert!(shown(&view, cx).wrong);
    assert_eq!(field(&view, cx), ("harvest".to_owned(), true));
    cx.simulate_input("s");
    draw(cx);
    assert!(!shown(&view, cx).wrong);
}

#[gpui_kit::test]
fn the_commands_act_on_the_selected_row(cx: &mut TestAppContext) {
    let (_, view, cx) = open_find(cx);
    cx.simulate_input(FILM);
    cx.simulate_keystrokes("enter");
    draw(cx);
    assert_eq!(title(&view, cx), "Lanternfish Video has this file open.");
    let chosen = shown(&view, cx).chosen().unwrap();

    cx.simulate_keystrokes("ctrl-c");
    let copied = cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
    let copied = copied.unwrap();
    assert!(
        copied.starts_with("Lanternfish Video\tharvest.mp4\tCertain\t"),
        "{copied}"
    );

    // "End task" and Delete only ask, about this process alone.
    for by_key in [true, false] {
        if by_key {
            cx.simulate_keystrokes("delete");
            draw(cx);
        } else {
            click("find-end", cx);
        }
        let asked = cx.update(|_, cx| view.read(cx).question.clone()).unwrap();
        assert_eq!(asked.ids, [chosen]);
        // Esc closes the question first, and the page stays.
        cx.simulate_keystrokes("escape");
        draw(cx);
        assert!(cx.update(|_, cx| view.read(cx).question.is_none()));
        assert_eq!(page(&view, cx), Page::Ports);
    }

    click("find-details", cx);
    assert_eq!(page(&view, cx), Page::Details);
    let selected = cx.update(|_, cx| view.read(cx).details.selected);
    assert_eq!(selected, Some(chosen));
}

#[gpui_kit::test]
fn another_computer_is_asked_only_after_a_yes_and_only_once(cx: &mut TestAppContext) {
    let (_, view, cx) = open_find(cx);
    let path = r"\\files-01\shared\Harvest.pdf";
    let agreed = |view: &Entity<MainView>, cx: &mut VisualTestContext| match what(view, cx) {
        What::Path(search) => Some(search.network_ok),
        _ => None,
    };
    cx.simulate_input(path);
    cx.simulate_keystrokes("enter");
    draw(cx);
    assert_eq!(shown(&view, cx).server.as_deref(), Some("files-01"));
    assert_eq!(agreed(&view, cx), Some(false));
    // Enter is "Do not look": the path stays in the field.
    cx.simulate_keystrokes("enter");
    draw(cx);
    assert_eq!(agreed(&view, cx), None);
    assert_eq!(field(&view, cx), (path.to_owned(), true));

    cx.simulate_keystrokes("enter");
    draw(cx);
    click("find-server-yes", cx);
    assert_eq!(agreed(&view, cx), Some(true));
    assert!(shown(&view, cx).server.is_none());
    // The yes was for that search. The next one asks again.
    click("find-again", cx);
    assert_eq!(agreed(&view, cx), Some(false));
    assert!(shown(&view, cx).server.is_some());
    // Esc is a no as well, and stays on the page.
    cx.simulate_keystrokes("escape");
    draw(cx);
    assert_eq!(agreed(&view, cx), None);
    assert_eq!(page(&view, cx), Page::Ports);
}

#[gpui_kit::test]
fn a_search_can_be_stopped_and_then_never_says_that_it_was_complete(cx: &mut TestAppContext) {
    let (_, view, cx) = open_find(cx);
    for by_key in [true, false] {
        // The simulated PC answers at once, so this one waits for an answer that never comes.
        view.update(cx, |view, cx| {
            let search = Search::new(r"D:\Posters".into(), false, RequestId(u64::MAX));
            view.find = Asked::new(What::Path(search));
            cx.notify();
        });
        draw(cx);
        assert!(shown(&view, cx).looking);
        if by_key {
            cx.update(|window, cx| {
                let focus = view.read(cx).table_focus.clone();
                window.focus(&focus, cx);
            });
            cx.simulate_keystrokes("escape");
            draw(cx);
        } else {
            click("find-stop", cx);
        }
        assert_eq!(page(&view, cx), Page::Ports);
        assert!(!shown(&view, cx).looking);
        assert_eq!(title(&view, cx), "No app was found.");
    }
}

#[gpui_kit::test]
fn a_file_can_be_chosen_or_dropped(cx: &mut TestAppContext) {
    let (_, view, cx) = open_find(cx);
    click("find-choose-file", cx);
    assert!(cx.did_prompt_for_paths());
    cx.simulate_path_prompt_response(|options| {
        assert!(options.files && !options.directories && !options.multiple);
        Some(vec![PathBuf::from(FILM)])
    });
    draw(cx);
    assert_eq!(title(&view, cx), "Lanternfish Video has this file open.");
    assert_eq!(field(&view, cx).0, FILM);

    click("find-choose-folder", cx);
    cx.simulate_path_prompt_response(|options| {
        assert!(options.directories && !options.files);
        None
    });
    draw(cx);
    // Nothing was chosen, so nothing changes.
    assert_eq!(field(&view, cx).0, FILM);

    // Dropped on Processes, it opens the page.
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.open_page(Page::Processes, window, cx));
    });
    draw(cx);
    let position = point(px(500.), px(300.));
    let paths = ExternalPaths([PathBuf::from(r"C:\Films\notes.txt")].into_iter().collect());
    cx.simulate_event(FileDropEvent::Entered { position, paths });
    draw(cx);
    cx.simulate_event(FileDropEvent::Submit { position });
    draw(cx);
    assert_eq!(page(&view, cx), Page::Ports);
    assert_eq!(field(&view, cx).0, r"C:\Films\notes.txt");
    assert_eq!(title(&view, cx), "No app has this file open.");
}

#[gpui_kit::test]
fn the_palette_looks_for_a_path_and_does_not_remember_it(cx: &mut TestAppContext) {
    let (_, view, cx) = open_find(cx);
    cx.simulate_keystrokes("escape");
    draw(cx);
    cx.simulate_keystrokes("ctrl-k");
    draw(cx);
    cx.simulate_input(FILM);
    draw(cx);
    cx.simulate_keystrokes("enter");
    draw(cx);
    assert_eq!(page(&view, cx), Page::Ports);
    assert_eq!(title(&view, cx), "Lanternfish Video has this file open.");
    assert!(cx.update(|_, cx| view.read(cx).palette_last.is_empty()));
}

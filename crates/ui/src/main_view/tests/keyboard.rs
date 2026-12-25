//! The Tab key and what it leads to (`system.md` 14).

use super::{
    draw, every_scenario,
    now::{now_after, state},
    open, run_until,
};
use crate::{
    Page,
    main_view::{MainView, stops::ALSO},
    now,
    settings::Ask,
};
use gpui_kit::{
    Bounds, Entity, FocusHandle, Focusable as _, KeyUpEvent, Keystroke, Pixels, TestAppContext,
    VisualTestContext, px,
};
use tasklumen_core::{
    history::{Deletion, Erasing},
    model::{PerfView, ProbeSource as _, RowRef},
    rules::VerdictState,
    sim::Story,
};

/// Each key goes down and up again: Enter and the space bar press a button when they come up.
pub(super) fn press(keys: &'static str, cx: &mut VisualTestContext) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        draw(cx);
        cx.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse(key).unwrap(),
        });
        draw(cx);
    }
}

fn page(view: &Entity<MainView>, cx: &mut VisualTestContext) -> Page {
    view.read_with(cx, |view, _| view.page)
}

fn go_to(view: &Entity<MainView>, page: Page, cx: &mut VisualTestContext) {
    cx.update(|window, cx| view.update(cx, |view, cx| view.open_page(page, window, cx)));
    draw(cx);
}

fn focused(cx: &mut VisualTestContext) -> Option<FocusHandle> {
    cx.update(|window, cx| window.focused(cx))
}

/// Where the stop with the keyboard is, as it says itself.
fn at(view: &Entity<MainView>, cx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
    view.read_with(cx, |view, _| view.reveal.at.get())
}

/// Presses Tab until the keyboard is on this control. The number of presses.
pub(super) fn tab_to(
    what: &'static str,
    view: &Entity<MainView>,
    cx: &mut VisualTestContext,
) -> usize {
    for presses in 1..60 {
        press("tab", cx);
        let control = cx.debug_bounds(what).unwrap();
        if at(view, cx).is_some_and(|at| at.center() == control.center()) {
            return presses;
        }
    }
    panic!("Tab does not lead to {what}");
}

/// The same for what is no control with a name.
fn tab_until(has_focus: &FocusHandle, cx: &mut VisualTestContext) {
    for _ in 1..60 {
        press("tab", cx);
        if focused(cx).as_ref() == Some(has_focus) {
            return;
        }
    }
    panic!("Tab does not lead there");
}

#[gpui_kit::test]
fn tab_goes_through_now_from_top_to_bottom(cx: &mut TestAppContext) {
    let (source, view, cx) = now_after(Story::MemoryPressure, 40, cx);
    assert!(matches!(state(&source), VerdictState::Finding));
    let (pages, words) = view.read_with(cx, |view, _| {
        (view.pages_focus.clone(), view.word_focus.clone())
    });
    // The list of pages has the keyboard at the start, so the first Tab leads into the content.
    assert_eq!(focused(cx), Some(pages.clone()));
    press("tab", cx);
    assert_eq!(focused(cx), Some(words[0].clone()));
    let mut last = at(&view, cx).unwrap().top();
    press("tab", cx);
    assert_eq!(focused(cx), Some(words[1].clone()));
    let mut order = Vec::new();
    for what in ["now-sure", "now-button"] {
        order.push(tab_to(what, &view, cx));
        let top = at(&view, cx).unwrap().top();
        assert!(top > last, "{what} at {top:?} after {last:?}");
        last = top;
    }
    assert_eq!(order, [1, 1]);

    // After the content the search field, then the list of pages again. And the same way back.
    let search = cx.update(|_, cx| view.read(cx).search.focus_handle(cx));
    for _ in 0..20 {
        press("tab", cx);
        if focused(cx) == Some(search.clone()) {
            break;
        }
    }
    assert_eq!(focused(cx), Some(search.clone()));
    press("tab", cx);
    assert_eq!(focused(cx), Some(pages));
    press("shift-tab", cx);
    assert_eq!(focused(cx), Some(search));
}

#[gpui_kit::test]
fn enter_and_the_space_bar_press_what_has_the_keyboard(cx: &mut TestAppContext) {
    let (_, view, cx) = now_after(Story::MemoryPressure, 40, cx);
    tab_to("now-sure", &view, cx);
    for (key, open) in [("enter", true), ("space", false), ("space", true)] {
        press(key, cx);
        assert_eq!(cx.debug_bounds("now-evidence").is_some(), open, "{key}");
    }
    // Escape closes the table, and the keyboard stays on the line.
    press("escape", cx);
    assert!(cx.debug_bounds("now-evidence").is_none());
    press("enter", cx);
    assert!(cx.debug_bounds("now-evidence").is_some());

    // The first words of the sentence lead to their app.
    go_to(&view, Page::Now, cx);
    press("tab enter", cx);
    assert_ne!(page(&view, cx), Page::Now);
}

#[gpui_kit::test]
fn the_arrows_turn_the_pages_in_their_list_and_the_list_keeps_the_keyboard(
    cx: &mut TestAppContext,
) {
    let (_, view, cx) = now_after(Story::Calm, 5, cx);
    let pages = view.read_with(cx, |view, _| view.pages_focus.clone());
    for (key, expected) in [
        ("up", Page::Now),
        ("down", Page::Processes),
        ("down", Page::Performance(PerfView::Cpu)),
        ("up", Page::Processes),
        ("end", Page::Settings),
        ("down", Page::Settings),
        ("home", Page::Now),
    ] {
        press(key, cx);
        assert_eq!(page(&view, cx), expected, "{key}");
        assert_eq!(focused(cx), Some(pages.clone()), "{key}");
    }
    // From the list one Tab leads to the rows, where the arrows choose one.
    press("down tab", cx);
    let table = view.read_with(cx, |view, _| view.table_focus.clone());
    assert_eq!(focused(cx), Some(table));
    assert!(view.read_with(cx, |view, _| view.no_row_chosen()));
    press("down", cx);
    assert!(!view.read_with(cx, |view, _| view.no_row_chosen()));
    assert_eq!(page(&view, cx), Page::Processes);
}

#[gpui_kit::test]
fn the_devices_on_performance_are_one_stop(cx: &mut TestAppContext) {
    let (_, view, cx) = now_after(Story::Calm, 5, cx);
    go_to(&view, Page::Performance(PerfView::Cpu), cx);
    press("tab", cx);
    let devices = view.read_with(cx, |view, _| view.devices_focus.clone());
    assert_eq!(focused(cx), Some(devices.clone()));
    press("down", cx);
    assert_eq!(page(&view, cx), Page::Performance(PerfView::Memory));
    assert_eq!(focused(cx), Some(devices.clone()));
    press("end", cx);
    let last = page(&view, cx);
    press("down", cx);
    assert_eq!(page(&view, cx), last);
    press("home", cx);
    assert_eq!(page(&view, cx), Page::Performance(PerfView::Cpu));
}

#[gpui_kit::test]
fn a_question_keeps_the_keyboard_and_enter_presses_the_button_it_is_on(cx: &mut TestAppContext) {
    let (_, view, cx) = now_after(Story::Calm, 5, cx);
    go_to(&view, Page::Settings, cx);
    let question = view.read_with(cx, |view, _| view.question_focus.clone());
    let ask = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.ask_about_history(Ask::Delete(Deletion::All), window, cx);
            });
        });
        draw(cx);
    };
    let deleted = |cx: &mut VisualTestContext| {
        view.read_with(cx, |view, _| view.history.state().erasing != Erasing::None)
    };
    let inside =
        |cx: &mut VisualTestContext| cx.update(|window, cx| question.contains_focused(window, cx));

    // Forwards and back, the keyboard never leaves the question.
    ask(cx);
    for key in ["tab", "tab", "tab", "shift-tab", "shift-tab", "shift-tab"] {
        press(key, cx);
        assert!(inside(cx), "{key}");
    }
    press("escape", cx);

    // Enter without Tab is the main button, "Cancel". On the other button it deletes.
    ask(cx);
    press("enter", cx);
    assert!(view.read_with(cx, |view, _| view.history_ask.is_none()));
    assert!(!deleted(cx));
    ask(cx);
    tab_to("h-go", &view, cx);
    press("enter", cx);
    assert!(view.read_with(cx, |view, _| view.history_ask.is_none()));
    assert!(deleted(cx));
}

#[gpui_kit::test]
fn the_keyboard_is_never_lost_with_what_had_it(cx: &mut TestAppContext) {
    let (source, view, cx) = now_after(Story::CpuHog, 40, cx);
    // The cross in the search field goes away with the text: the field has the keyboard again.
    press("ctrl-f", cx);
    cx.simulate_input("lantern");
    draw(cx);
    tab_to("search-clear", &view, cx);
    press("enter", cx);
    cx.update(|window, cx| {
        let view = view.read(cx);
        assert_eq!(view.table.filter, "");
        assert!(view.search.focus_handle(cx).is_focused(window));
    });

    // The button on Now goes away with its finding. The list of pages takes over.
    go_to(&view, Page::Now, cx);
    tab_to("now-button", &view, cx);
    let before = focused(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.show(Page::Processes);
            cx.notify();
            let _ = window;
        });
    });
    draw(cx);
    draw(cx);
    assert_ne!(focused(cx), before);
    let table = view.read_with(cx, |view, _| view.table_focus.clone());
    assert_eq!(focused(cx), Some(table));
    run_until(&source, 41);
    press("down", cx);
    assert!(matches!(
        view.read_with(cx, |view, _| view.table.selected),
        Some(RowRef::App(_) | RowRef::Process(_))
    ));
}

/// The keys of the rows work from the buttons above them, and then the frame is on the row.
#[gpui_kit::test]
fn the_arrows_bring_the_keyboard_to_the_rows_and_the_row_into_view(cx: &mut TestAppContext) {
    let (source, view, cx) = now_after(Story::CpuHog, 40, cx);
    cx.simulate_resize(gpui_kit::size(px(720.), px(480.)));
    let table = view.read_with(cx, |view, _| view.table_focus.clone());
    let pages = [
        Page::Processes,
        Page::Startup,
        Page::Users,
        Page::Details,
        Page::Services,
    ];
    for (page, second) in pages.into_iter().zip(42..) {
        go_to(&view, page, cx);
        // The page asks the PC for what it shows.
        run_until(&source, second);
        cx.update(|_, cx| view.update(cx, |view, _| view.take_answers()));
        draw(cx);
        // These two have buttons above their rows.
        if matches!(page, Page::Processes | Page::Details) {
            press("tab", cx);
            assert_ne!(focused(cx), Some(table.clone()), "{page:?}");
        }
        for key in ["down", "end", "home", "pagedown", "up"] {
            press(key, cx);
            assert_eq!(focused(cx), Some(table.clone()), "{page:?}, {key}");
            assert!(
                !view.read_with(cx, |view, _| view.no_row_chosen()),
                "{page:?}, {key}"
            );
            let row = at(&view, cx).unwrap_or_else(|| panic!("{page:?}, {key}"));
            assert!(
                row.top() >= px(48.) && row.bottom() <= px(480.),
                "{page:?}, {key}: {row:?}"
            );
        }
    }
}

#[gpui_kit::test]
fn page_up_and_page_down_scroll_a_page_without_rows(cx: &mut TestAppContext) {
    let (_, view, cx) = now_after(Story::CpuHog, 40, cx);
    cx.simulate_resize(gpui_kit::size(px(720.), px(480.)));
    let scrolled =
        |cx: &mut VisualTestContext| view.read_with(cx, |view, _| -view.page_scroll.offset().y);
    for page in [Page::Performance(PerfView::Cpu), Page::Settings] {
        go_to(&view, page, cx);
        assert_eq!(scrolled(cx), px(0.), "{page:?}");
        press("pagedown", cx);
        let once = scrolled(cx);
        let most = view.read_with(cx, |view, _| view.page_scroll.max_offset().y);
        assert!(
            once > px(0.) && once <= most,
            "{page:?}: {once:?} of {most:?}"
        );
        press("pagedown pagedown pagedown pagedown pagedown", cx);
        assert_eq!(scrolled(cx), most, "{page:?}");
        // The stops outside of the page leave it where it is.
        let search = cx.update(|_, cx| view.read(cx).search.focus_handle(cx));
        cx.update(|window, cx| window.focus(&search, cx));
        press("tab", cx);
        assert_eq!(scrolled(cx), most, "{page:?}");
        press("pageup", cx);
        assert!(scrolled(cx) < most, "{page:?}");
    }
}

/// The picture on Now is one stop: the arrows choose a column, and Enter opens its app.
#[gpui_kit::test]
fn the_arrows_choose_a_column_of_the_picture(cx: &mut TestAppContext) {
    let (_, view, cx) = now_after(Story::MemoryPressure, 40, cx);
    let picture = view.read_with(cx, |view, _| view.picture_focus.clone());
    tab_until(&picture, cx);
    let first = at(&view, cx).unwrap();
    press("right", cx);
    let second = at(&view, cx).unwrap();
    assert!(second.left() > first.left() && focused(cx) == Some(picture.clone()));
    // The columns end there: what follows is no app.
    press("right right right right", cx);
    let last = at(&view, cx).unwrap();
    press("home", cx);
    assert_eq!(at(&view, cx), Some(first));
    press("end", cx);
    assert_eq!(at(&view, cx), Some(last));
    press("home right enter", cx);
    let column = now::chart(
        view.read_with(cx, |view, _| view.source.latest())
            .as_deref(),
        &tasklumen_i18n::Texts::english(),
        2,
    );
    let Some(now::Chart::Columns(bars)) = column else {
        panic!("{column:?}");
    };
    view.read_with(cx, |view, _| {
        assert_eq!(view.page, Page::Processes);
        assert_eq!(view.table.selected, bars[1].app.map(RowRef::App));
    });
}

/// The words of the other findings are stops too, and Enter goes where they lead.
#[gpui_kit::test]
fn the_words_of_the_other_findings_are_stops(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let mut reached = 0;
    for (name, source) in every_scenario() {
        let texts = tasklumen_i18n::Texts::english();
        let also = now::block(source.latest().as_deref(), &texts).also;
        let mut words = also.iter().flat_map(|one| one.paragraphs.iter().flatten());
        if !words.any(|word| word.app || word.res) {
            continue;
        }
        let (view, cx, _) = open(source.clone(), cx);
        cx.simulate_resize(gpui_kit::size(px(1120.), px(760.)));
        draw(cx);
        let word = view.read_with(cx, |view, _| view.word_focus[ALSO].clone());
        tab_until(&word, cx);
        assert!(at(&view, cx).is_some(), "{name}");
        press("enter", cx);
        let page = view.read_with(cx, |view, _| view.page);
        assert!(
            matches!(page, Page::Processes | Page::Performance(_)),
            "{name}: {page:?}"
        );
        reached += 1;
    }
    assert!(reached > 5, "{reached}");
}

/// On every page and in the smallest window: Tab comes around, and each stop is in view.
#[gpui_kit::test]
fn tab_comes_around_on_every_page_and_shows_each_stop(cx: &mut TestAppContext) {
    let (_, view, cx) = now_after(Story::CpuHog, 40, cx);
    cx.simulate_resize(gpui_kit::size(px(720.), px(480.)));
    for page in [
        Page::Now,
        Page::Processes,
        Page::Performance(PerfView::Cpu),
        Page::AppHistory,
        Page::Startup,
        Page::Users,
        Page::Details,
        Page::Services,
        Page::Settings,
        Page::LookBack,
    ] {
        go_to(&view, page, cx);
        let start = focused(cx);
        let mut stops = 0;
        loop {
            press("tab", cx);
            stops += 1;
            assert!(stops < 60, "{page:?}");
            if let Some(stop) = at(&view, cx) {
                let window = cx.update(|window, _| window.viewport_size());
                assert!(
                    stop.top() >= px(0.) && stop.bottom() <= window.height,
                    "{page:?}, stop {stops}: {stop:?}"
                );
            }
            if focused(cx) == start {
                break;
            }
        }
        // At least the list of pages, the content and the search field.
        assert!(stops >= 3, "{page:?} has {stops} stops");
    }
}

//! The small window at the icon in the tray: its height, its button, its links and how it closes.

use super::{draw, every_scenario, run_until, sim};
use crate::{
    Goes, QUICK_WIDTH, QuickStarted, QuickView, main_view::MainView, now, processes::Measure,
};
use gpui_kit::{Entity, Modifiers, TestAppContext, VisualTestContext, point, px, size};
use std::{cell::RefCell, rc::Rc, sync::Arc};
use tasklumen_core::{
    history::{HistoryControl, MemStore, NoFile},
    model::{Page, ProbeSource as _},
    rules::{Unsure, VerdictState},
    sim::{SimProbe, Story},
};
use tasklumen_i18n::Texts;

/// Where the window led to, and the heights that it asked for.
#[derive(Default)]
pub(super) struct Seen {
    pub(super) went: RefCell<Vec<Goes>>,
    high: RefCell<Vec<f32>>,
}

fn open(
    source: Arc<SimProbe>,
    history: Arc<dyn HistoryControl>,
    cx: &mut TestAppContext,
) -> (Entity<QuickView>, &mut VisualTestContext, Rc<Seen>) {
    let seen = Rc::new(Seen::default());
    let (open, fit) = (seen.clone(), seen.clone());
    let started = QuickStarted {
        open: Rc::new(move |goes, _| open.went.borrow_mut().push(goes)),
        fit: Rc::new(move |high, window, _| {
            fit.high.borrow_mut().push(high);
            window.resize(size(px(QUICK_WIDTH), px(high)));
        }),
        utc_offset: || 0,
        is_round: true,
    };
    let texts = Arc::new(Texts::english());
    let (view, cx) = cx.add_window_view(|window, cx| {
        QuickView::new(source.clone(), source, history, texts, started, window, cx)
    });
    cx.update(|window, _| window.activate_window());
    for _ in 0..2 {
        draw(cx);
    }
    (view, cx, seen)
}

/// The window on a simulated PC after this many seconds.
pub(super) fn after(
    story: Story,
    seconds: u64,
    cx: &mut TestAppContext,
) -> (
    Arc<SimProbe>,
    Entity<QuickView>,
    &mut VisualTestContext,
    Rc<Seen>,
) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(story);
    run_until(&source, seconds);
    let (view, cx, seen) = open(source.clone(), Arc::new(NoFile::default()), cx);
    (source, view, cx, seen)
}

/// The main window was never open: the app started with Windows, in Hebrew or Arabic.
#[gpui_kit::test]
fn english_texts_read_from_left_to_right_on_any_windows(cx: &mut TestAppContext) {
    use gpui_kit::base::LayoutDirection;
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    cx.update(|cx| LayoutDirection::Rtl.set_global(cx));
    let (_, cx, _) = open(sim(Story::Calm), Arc::new(NoFile::default()), cx);
    assert!(!cx.update(|_, cx| LayoutDirection::global(cx).is_rtl()));
}

/// From right to left the small window is its own mirror too.
#[gpui_kit::test]
fn from_right_to_left_the_small_window_is_its_mirror(cx: &mut TestAppContext) {
    let (_, _, cx, _) = after(Story::CpuHog, 60, cx);
    super::direction::is_mirror(&["quick-words", "quick-button", "quick-readings"], cx);
}

fn click(what: &'static str, cx: &mut VisualTestContext) {
    let bounds = cx.debug_bounds(what).unwrap();
    cx.simulate_click(bounds.center(), Modifiers::default());
}

pub(super) fn is_open(cx: &VisualTestContext) -> bool {
    !cx.windows().is_empty()
}

/// What it says is also its name.
fn sentence(cx: &mut VisualTestContext) -> String {
    cx.window_title().unwrap()
}

/// What it draws ends where the window ends, whatever it has to say.
#[gpui_kit::test]
fn the_window_is_as_high_as_what_it_says(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let past = MemStore::with_past(sim(Story::Calm).past());
    let history = Arc::new(NoFile::with_past(past));
    let check = |name: &str, source: Arc<SimProbe>, cx: &mut TestAppContext| {
        let (_, cx, seen) = open(source, history.clone(), cx);
        let high = *seen.high.borrow().last().unwrap();
        let end = cx.debug_bounds("quick-end").unwrap();
        let ends = f32::from(end.bottom()) + 1.;
        assert!((ends - high).abs() < 1.5, "{name}: {ends} in {high}");
        assert!(high < 700., "{name}: {high}");
        cx.update(|window, _| window.remove_window());
    };
    check("no data", sim(Story::Calm), cx);
    for story in Story::ALL {
        for seconds in [2, 40] {
            let source = sim(*story);
            run_until(&source, seconds);
            check(&format!("{story:?} after {seconds} s"), source, cx);
        }
    }
    for (name, source) in every_scenario() {
        check(name, source, cx);
    }
}

#[gpui_kit::test]
fn it_asks_the_app_to_close_and_stays_to_say_so(cx: &mut TestAppContext) {
    let (source, view, cx, seen) = after(Story::MemoryPressure, 40, cx);
    let before = *seen.high.borrow().last().unwrap();
    click("quick-button", cx);
    draw(cx);
    let said = |cx: &mut VisualTestContext| {
        let said = view.read_with(cx, |view, _| view.said().cloned());
        said.and_then(|said| said.text(source.latest().as_deref(), &Texts::english()))
    };
    let asked = "Asked. Northwind Browser may be waiting for your answer.";
    assert_eq!(said(cx).as_deref(), Some(asked));
    // The words stand in the place of the button, so nobody asks twice.
    assert!(cx.debug_bounds("quick-button").is_none());
    assert!(cx.debug_bounds("quick-note").is_some());
    assert_ne!(*seen.high.borrow().last().unwrap(), before);
    run_until(&source, 42);
    draw(cx);
    let closed = "Northwind Browser has closed.";
    assert_eq!(said(cx).as_deref(), Some(closed));
    assert!(seen.went.borrow().is_empty() && is_open(cx));
}

#[gpui_kit::test]
fn a_button_that_shows_the_apps_leads_to_the_main_window(cx: &mut TestAppContext) {
    let (_, _, cx, seen) = after(Story::DiskStorm, 40, cx);
    click("quick-button", cx);
    assert!(!is_open(cx));
    let went = seen.went.borrow().clone();
    let [Goes::To(to)] = went[..] else {
        panic!("{went:?}");
    };
    // The main window opens the same list as its own button.
    let (view, cx, _) = super::open(sim(Story::DiskStorm), cx);
    cx.update(|window, cx| {
        view.update(cx, |view: &mut MainView, cx| {
            view.go(Goes::To(to), window, cx);
            assert_eq!(view.page, Page::Processes);
            assert_eq!(view.table.sort, Some(Measure::Disk));
        });
    });
}

#[gpui_kit::test]
fn the_link_leads_to_the_main_window(cx: &mut TestAppContext) {
    let (_, _, cx, seen) = after(Story::Calm, 5, cx);
    click("quick-open", cx);
    assert!(!is_open(cx));
    assert_eq!(*seen.went.borrow(), [Goes::Open]);
}

#[gpui_kit::test]
fn it_still_feels_slow_is_answered_in_place(cx: &mut TestAppContext) {
    let (source, _, cx, seen) = after(Story::Calm, 40, cx);
    let calm = sentence(cx);
    click("quick-button", cx);
    run_until(&source, 43);
    draw(cx);
    let verdict = now::verdict(source.latest().as_deref());
    assert_eq!(verdict.state, VerdictState::NotSure(Unsure::Normal));
    assert!(is_open(cx) && seen.went.borrow().is_empty());
    // The pointer is still over the button, and yet the answer is there.
    assert_ne!(sentence(cx), calm);
    // Its button records in the main window, because this one closes.
    click("quick-button", cx);
    assert!(!is_open(cx));
    assert_eq!(*seen.went.borrow(), [Goes::Record]);
}

#[gpui_kit::test]
fn the_sentence_waits_while_the_pointer_is_over_the_button(cx: &mut TestAppContext) {
    let (source, _, cx, _) = after(Story::MemoryPressure, 40, cx);
    let before = sentence(cx);
    let button = cx.debug_bounds("quick-button").unwrap();
    cx.simulate_mouse_move(button.center(), None, Modifiers::default());
    draw(cx);
    // The story ends, so the sentence would change.
    let hog = {
        let snapshot = source.latest().unwrap();
        let named = now::block(Some(&snapshot), &Texts::english()).button;
        let apps = snapshot.apps.data.value().unwrap();
        apps.group(named.unwrap().app.unwrap()).unwrap().lead
    };
    source.end_process(hog).unwrap();
    run_until(&source, 90);
    draw(cx);
    assert_eq!(sentence(cx), before);
    assert_eq!(cx.debug_bounds("quick-button").unwrap(), button);
    let away = point(px(4.), px(4.));
    cx.simulate_mouse_move(away, None, Modifiers::default());
    draw(cx);
    assert_ne!(sentence(cx), before);
}

#[gpui_kit::test]
fn a_calm_pc_speaks_of_the_last_finding(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::Calm);
    run_until(&source, 40);
    let history = Arc::new(NoFile::with_past(MemStore::with_past(source.past())));
    let (_, cx, seen) = open(source, history.clone(), cx);
    assert!(cx.debug_bounds("quick-event").is_some());
    click("quick-event", cx);
    assert!(!is_open(cx));
    let went = seen.went.borrow().clone();
    let [Goes::Event(at)] = went[..] else {
        panic!("{went:?}");
    };
    let (view, cx, _) = super::open_with(sim(Story::Calm), history, cx);
    cx.update(|window, cx| {
        view.update(cx, |view: &mut MainView, cx| {
            view.go(Goes::Event(at), window, cx);
            assert_eq!(view.page, Page::LookBack);
            assert_eq!(view.look_back.chosen, Some(at));
        });
    });
}

#[gpui_kit::test]
fn escape_and_another_window_close_it(cx: &mut TestAppContext) {
    let (source, _, cx, _) = after(Story::Calm, 5, cx);
    cx.simulate_keystrokes("escape");
    assert!(!is_open(cx));
    let (_, cx, seen) = open(source, Arc::new(NoFile::default()), cx);
    assert!(is_open(cx));
    cx.deactivate_window();
    assert!(!is_open(cx) && seen.went.borrow().is_empty());
}

#[gpui_kit::test]
fn enter_is_the_button(cx: &mut TestAppContext) {
    let (_, _, cx, seen) = after(Story::DiskStorm, 40, cx);
    cx.simulate_keystrokes("enter");
    assert!(!is_open(cx));
    assert!(matches!(seen.went.borrow()[..], [Goes::To(_)]));
}

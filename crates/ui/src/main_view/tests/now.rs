//! The buttons, the link and the words of the page Now do what they say.

use super::{draw, open, run_until, sim};
use crate::{Page, main_view::MainView, now, processes::Measure};
use gpui_kit::{Entity, Modifiers, TestAppContext, VisualTestContext, point, px};
use std::sync::Arc;
use tasklumen_core::{
    model::{PerfView, ProbeSource as _, ProcId, RowRef, Section, Sig},
    rules::{Unsure, VerdictState},
    sim::{SimProbe, Story},
};
use tasklumen_i18n::Texts;

/// The page Now of a simulated PC after this many seconds.
fn now_after(
    story: Story,
    seconds: u64,
    cx: &mut TestAppContext,
) -> (Arc<SimProbe>, Entity<MainView>, &mut VisualTestContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(story);
    run_until(&source, seconds);
    let (view, cx, _) = open(source.clone(), cx);
    cx.simulate_resize(gpui_kit::size(px(1120.), px(760.)));
    draw(cx);
    (source, view, cx)
}

fn click(what: &'static str, cx: &mut VisualTestContext) {
    let bounds = cx.debug_bounds(what).unwrap();
    cx.simulate_click(bounds.center(), Modifiers::default());
    draw(cx);
}

fn state(source: &SimProbe) -> VerdictState {
    now::verdict(source.latest().as_deref()).state
}

/// The line under the button.
fn note(source: &SimProbe, view: &Entity<MainView>, cx: &mut VisualTestContext) -> Option<String> {
    let said = view.read_with(cx, |view, _| view.said.clone());
    said.and_then(|said| said.text(source.latest().as_deref(), &Texts::english()))
}

#[gpui_kit::test]
fn the_main_button_asks_the_app_to_close_and_says_so(cx: &mut TestAppContext) {
    let (source, view, cx) = now_after(Story::MemoryPressure, 40, cx);
    let is_open = |source: &SimProbe| {
        let snapshot = source.latest().unwrap();
        let apps = snapshot.apps.data.value().unwrap();
        let name = |title| Texts::english().title(title);
        apps.iter()
            .any(|app| name(&app.title) == "Northwind Browser")
    };
    assert!(is_open(&source));
    assert_eq!(note(&source, &view, cx), None);
    click("now-button", cx);
    // The page stays, and the reading of that moment still has the app.
    view.read_with(cx, |view, _| assert_eq!(view.page, Page::Now));
    let asked = "Asked. Northwind Browser may be waiting for your answer.";
    assert_eq!(note(&source, &view, cx).as_deref(), Some(asked));
    run_until(&source, 42);
    draw(cx);
    assert!(!is_open(&source));
    let closed = "Northwind Browser has closed.";
    assert_eq!(note(&source, &view, cx).as_deref(), Some(closed));
    // What is closed cannot be asked again. The link takes the place of the button.
    let mut block = now::block(source.latest().as_deref(), &Texts::english());
    let said = view.read_with(cx, |view, _| view.said.clone()).unwrap();
    said.put_into(&mut block, source.latest().as_deref(), &Texts::english());
    let button = block.button.unwrap();
    assert!(button.outlined && block.second.is_none());
    assert_eq!(button.label, "Show what is using memory");
    // Once the PC is calm again, nothing speaks of it any more.
    run_until(&source, 90);
    draw(cx);
    assert_eq!(state(&source), VerdictState::Calm);
    assert_eq!(note(&source, &view, cx), None);
}

#[gpui_kit::test]
fn the_button_asks_the_app_that_it_named(cx: &mut TestAppContext) {
    let (source, view, cx) = now_after(Story::MemoryPressure, 40, cx);
    // The sentence is about another app by the time the click comes.
    let other = {
        let snapshot = source.latest().unwrap();
        let apps = snapshot.apps.data.value().unwrap();
        let named = now::block(Some(&snapshot), &Texts::english())
            .button
            .unwrap()
            .app;
        let mut groups = apps.iter().filter(|app| Some(app.id) != named);
        groups
            .find(|app| app.closable == Sig::Value(true))
            .unwrap()
            .id
    };
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            let action = tasklumen_core::rules::ActionId::AskToClose;
            view.carry_out_now(action, Some(other), window, cx);
            let Some(now::Said::Asked { app, .. }) = view.said else {
                panic!("not asked: {:?}", view.said);
            };
            assert_eq!(app, other);
        });
    });
    // It is not said under a sentence about somebody else.
    assert_eq!(note(&source, &view, cx), None);
}

#[gpui_kit::test]
fn an_app_that_started_itself_again_has_not_closed(cx: &mut TestAppContext) {
    let (source, _, _) = now_after(Story::MemoryPressure, 40, cx);
    let snapshot = source.latest().unwrap();
    let button = now::block(Some(&snapshot), &Texts::english()).button;
    let said = now::Said::Asked {
        app: button.unwrap().app.unwrap(),
        name: "Northwind Browser".to_owned(),
        // None of those that were asked runs any more.
        ids: vec![ProcId { pid: 1, start: 1 }],
    };
    let text = said.text(Some(&snapshot), &Texts::english()).unwrap();
    assert!(text.starts_with("Asked."), "{text}");
}

#[gpui_kit::test]
fn a_part_of_windows_is_never_asked(cx: &mut TestAppContext) {
    let (source, view, cx) = now_after(Story::MemoryPressure, 40, cx);
    let snapshot = source.latest().unwrap();
    let apps = snapshot.apps.data.value().unwrap();
    let windows = apps.iter().find(|app| app.section == Section::Windows);
    let (id, lead) = windows.map(|app| (app.id, app.lead)).unwrap();
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            let action = tasklumen_core::rules::ActionId::AskToClose;
            view.carry_out_now(action, Some(id), window, cx);
            assert_eq!(view.said, Some(now::Said::NotAsked(id)));
        });
    });
    run_until(&source, 42);
    let snapshot = source.latest().unwrap();
    let procs = snapshot.procs.data.value().unwrap();
    assert!(procs.rows.iter().any(|row| row.id == lead));
}

#[gpui_kit::test]
fn the_quiet_link_and_the_button_open_the_list_sorted_by_what_is_busy(cx: &mut TestAppContext) {
    let (_, view, cx) = now_after(Story::CpuHog, 40, cx);
    click("now-link", cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.page, Page::Processes);
        assert_eq!(view.table.sort, Some(Measure::Processor));
    });
}

#[gpui_kit::test]
fn a_button_that_shows_the_apps_opens_them(cx: &mut TestAppContext) {
    let (_, view, cx) = now_after(Story::DiskStorm, 40, cx);
    click("now-button", cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.page, Page::Processes);
        assert_eq!(view.table.sort, Some(Measure::Disk));
    });
}

#[gpui_kit::test]
fn it_still_feels_slow_is_heard(cx: &mut TestAppContext) {
    let (source, view, cx) = now_after(Story::Calm, 40, cx);
    assert_eq!(state(&source), VerdictState::Calm);
    click("now-button", cx);
    run_until(&source, 43);
    draw(cx);
    assert_eq!(state(&source), VerdictState::NotSure(Unsure::Normal));
    // A minute cannot be recorded yet. So the page offers the list, and no text speaks of it.
    let block = now::block(source.latest().as_deref(), &Texts::english());
    let button = block.button.unwrap();
    assert_eq!(button.label, "Show apps by use");
    assert!(block.second.is_none() && block.note.is_none());
    assert!(!block.reason.unwrap().plain().contains("record"));
    click("now-button", cx);
    view.read_with(cx, |view, _| assert_eq!(view.page, Page::Processes));
}

#[gpui_kit::test]
fn the_name_in_the_sentence_opens_the_app(cx: &mut TestAppContext) {
    let (source, view, cx) = now_after(Story::CpuHog, 40, cx);
    let named = now::block(source.latest().as_deref(), &Texts::english())
        .button
        .and_then(|button| button.app)
        .unwrap();
    // The second paragraph begins with the name. With the letters of a test it can take two lines.
    let line = cx.debug_bounds("now-sentence-1").unwrap();
    let name = point(line.left() + px(40.), line.top() + px(20.));
    cx.simulate_click(name, Modifiers::default());
    draw(cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.page, Page::Processes);
        assert_eq!(view.table.selected, Some(RowRef::App(named)));
    });
}

#[gpui_kit::test]
fn the_word_for_the_resource_opens_its_page(cx: &mut TestAppContext) {
    let (_, view, cx) = now_after(Story::CpuHog, 40, cx);
    // "The processor is …": the word begins after about 90 px.
    let line = cx.debug_bounds("now-sentence-0").unwrap();
    let word = point(line.left() + px(160.), line.top() + px(20.));
    cx.simulate_click(word, Modifiers::default());
    draw(cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.page, Page::Performance(PerfView::Cpu));
    });
}

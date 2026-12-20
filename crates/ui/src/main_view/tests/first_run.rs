//! The first start says once that a history is kept.

use super::{draw, open_with, run_until, sim};
use crate::Page;
use gpui_kit::{Modifiers, TestAppContext, VisualTestContext, px, size};
use std::sync::Arc;
use tasklumen_core::{
    history::{HistoryControl as _, NoFile},
    sim::Story,
};

fn click(what: &'static str, cx: &mut VisualTestContext) {
    let bounds = cx.debug_bounds(what).unwrap();
    cx.simulate_click(bounds.center(), Modifiers::default());
    draw(cx);
}

#[gpui_kit::test]
fn it_is_said_until_the_page_is_left_and_never_again(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let history = Arc::new(NoFile::first_start());
    let source = sim(Story::Calm);
    {
        let (view, cx, _) = open_with(source.clone(), history.clone(), cx);
        cx.simulate_resize(size(px(1120.), px(760.)));
        run_until(&source, 5);
        draw(cx);
        assert!(!history.state().is_news);
        let block = cx.debug_bounds("first-run").unwrap();
        let strip = cx.debug_bounds("now-strip").unwrap();
        assert!(block.bottom() < strip.top() && strip.bottom() < px(760.));
        // It stays with the next readings, and its link opens Settings.
        run_until(&source, 8);
        draw(cx);
        click("first-settings", cx);
        view.read_with(cx, |view, _| assert_eq!(view.page, Page::Settings));
        cx.update(|window, cx| {
            view.update(cx, |view, cx| view.open_page(Page::Now, window, cx));
        });
        draw(cx);
        assert!(cx.debug_bounds("first-run").is_none());
    }
    // The next window does not say it again.
    let source = sim(Story::Calm);
    let (_, cx, _) = open_with(source.clone(), history, cx);
    run_until(&source, 5);
    draw(cx);
    assert!(cx.debug_bounds("now-strip").is_some());
    assert!(cx.debug_bounds("first-run").is_none());
}

#[gpui_kit::test]
fn the_history_is_turned_off_from_there_after_a_question(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let history = Arc::new(NoFile::first_start());
    let source = sim(Story::MemoryPressure);
    let (view, cx, _) = open_with(source.clone(), history.clone(), cx);
    cx.simulate_resize(size(px(1120.), px(760.)));
    run_until(&source, 40);
    draw(cx);
    click("first-off", cx);
    view.read_with(cx, |view, _| assert!(view.asks() && view.page == Page::Now));
    assert!(history.state().keep);
    click("h-cancel", cx);
    assert!(history.state().keep && cx.debug_bounds("first-run").is_some());
    click("first-off", cx);
    click("h-go", cx);
    assert!(!history.state().keep && cx.debug_bounds("first-run").is_none());
}

/// It may make the page longer than a small window, but nothing lies over something else.
#[gpui_kit::test]
fn it_has_its_place_in_every_window(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    for story in [Story::Calm, Story::MemoryPressure] {
        for (width, height) in [(1120., 760.), (900., 600.), (720., 480.)] {
            let source = sim(story);
            let history = Arc::new(NoFile::first_start());
            let (_, cx, _) = open_with(source.clone(), history, cx);
            cx.simulate_resize(size(px(width), px(height)));
            run_until(&source, 40);
            draw(cx);
            let block = cx.debug_bounds("first-run").unwrap();
            let strip = cx.debug_bounds("now-strip").unwrap();
            let sentence = cx.debug_bounds("now-sentence-0").unwrap();
            assert!(sentence.bottom() < block.top(), "{story:?} {width}");
            assert!(block.bottom() <= strip.top(), "{story:?} {width}");
            assert!(block.right() <= px(width), "{story:?} {width}");
            let off = cx.debug_bounds("first-off").unwrap();
            assert!(off.right() <= block.right() + px(1.), "{story:?} {width}");
        }
    }
}

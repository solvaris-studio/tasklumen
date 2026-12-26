//! The first start says once that a history is kept.

use super::{draw, open_in, open_with, run_until, sim};
use crate::Page;
use gpui_kit::{
    Modifiers, TestAppContext, VisualTestContext, WindowVisibility, base::LayoutDirection, px, size,
};
use std::sync::Arc;
use tasklumen_core::{
    history::{Choices, HistoryControl as _, NoFile},
    sim::Story,
};
use tasklumen_i18n::Texts;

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
fn a_minimized_window_does_not_count_as_having_said_it(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let history = Arc::new(NoFile::first_start());
    let source = sim(Story::Calm);
    let (_, cx, _) = open_with(source.clone(), history.clone(), cx);
    cx.simulate_resize(size(px(1120.), px(760.)));
    cx.simulate_visibility_change(WindowVisibility::Hidden);
    run_until(&source, 5);
    draw(cx);
    assert!(history.state().is_news);
    // It is said as soon as the user can see it, without waiting for the next numbers.
    cx.simulate_visibility_change(WindowVisibility::Visible);
    draw(cx);
    assert!(!history.state().is_news);
    assert!(cx.debug_bounds("first-run").is_some());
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

/// The user hears of the history again, and why. That sentence is longer than the usual title.
#[gpui_kit::test]
fn after_damaged_settings_it_is_said_again_with_the_reason(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    for language in ["en", "de", "es", "fr", "he", "ja", "pt", "ru", "zh-CN"] {
        let texts = Arc::new(Texts::for_languages(&[language]));
        let reason = texts.text("settings-damaged", &[]).unwrap();
        for (width, height) in [(1120., 760.), (720., 480.)] {
            let source = sim(Story::Calm);
            let history = Arc::new(NoFile::with_choices(Choices::Lost));
            let (admin, replacement) = (Arc::new(crate::NoAdmin), Arc::new(crate::NoReplacement));
            let (view, cx, _) = open_in(
                texts.clone(),
                source.clone(),
                history.clone(),
                admin,
                replacement,
                Arc::new(crate::NoUpdates),
                cx,
            );
            cx.simulate_resize(size(px(width), px(height)));
            run_until(&source, 5);
            draw(cx);
            assert!(!history.state().is_news);
            let said = view.read_with(cx, |view, _| view.first_run().unwrap().title);
            assert_eq!(said, reason);
            let block = cx.debug_bounds("first-run").unwrap();
            let strip = cx.debug_bounds("now-strip").unwrap();
            assert!(block.bottom() <= strip.top(), "{language} {width}");
            assert!(block.right() <= px(width), "{language} {width}");
        }
    }
    cx.update(|cx| crate::direction::set(LayoutDirection::Ltr, cx));
}

/// What nobody has read is not shown as if the user had chosen it, and does not count as told.
#[gpui_kit::test]
fn settings_that_cannot_be_read_are_not_shown(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    for (choices, says, shows) in [
        (Choices::Known, false, true),
        (Choices::Unknown, true, false),
        (Choices::Lost, true, true),
    ] {
        let source = sim(Story::Calm);
        let history = Arc::new(NoFile::with_choices(choices));
        let (view, cx, _) = open_with(source.clone(), history, cx);
        cx.simulate_resize(size(px(1120.), px(760.)));
        run_until(&source, 5);
        draw(cx);
        let noted = cx.debug_bounds("first-run").is_some();
        assert_eq!(noted, choices == Choices::Lost, "{choices:?}");
        cx.update(|window, cx| {
            view.update(cx, |view, cx| view.open_page(Page::Settings, window, cx));
        });
        draw(cx);
        // The palette offers nothing about a history that nobody knows of.
        let offers = view.update(cx, |view, _| {
            let mut open = crate::palette::Open::default();
            open.typed("history", None, &view.texts);
            view.palette = Some(open);
            let list = view.palette_entries();
            view.palette = None;
            list.iter()
                .any(|entry| entry.heading == crate::palette::Heading::History)
        });
        assert_eq!(offers, shows, "{choices:?}");
        let mut has = |what| cx.debug_bounds(what).is_some();
        assert_eq!(has("settings-file"), says, "{choices:?}");
        for part in ["settings-speed-0", "settings-start", "settings-stay"] {
            assert_eq!(has(part), shows, "{choices:?} {part}");
        }
    }
}

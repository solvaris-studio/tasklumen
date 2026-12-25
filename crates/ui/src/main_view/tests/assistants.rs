//! The switches for AI assistants in Settings.

use super::{draw, open, sim};
use crate::{Assistants, Page, main_view::MainView};
use gpui_kit::{Entity, Modifiers, TestAppContext, VisualTestContext, px, size};
use tasklumen_core::sim::Story;

fn press(what: &'static str, cx: &mut VisualTestContext) {
    let bounds = cx.debug_bounds(what).unwrap_or_else(|| panic!("no {what}"));
    cx.simulate_click(bounds.center(), Modifiers::default());
    draw(cx);
}

#[gpui_kit::test]
fn nothing_is_allowed_until_the_user_turns_it_on(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (view, cx, _) = open(sim(Story::Calm), cx);
    // The group is the last one of the page.
    cx.simulate_resize(size(px(1120.), px(2100.)));
    cx.update(|window, cx| view.update(cx, |view, cx| view.go_to(Page::Settings, window, cx)));
    draw(cx);
    let allowed = |view: &Entity<MainView>, cx: &mut VisualTestContext| {
        view.read_with(cx, |view, _| view.assistants.allowed())
    };
    const FIRST: &str = "settings-assistants";
    const SECOND: &str = "settings-assistants-history";
    assert_eq!(allowed(&view, cx), Assistants::default());
    assert!(cx.debug_bounds(SECOND).is_none());

    press(FIRST, cx);
    let now = Assistants {
        now: true,
        history: false,
    };
    assert_eq!(allowed(&view, cx), now);
    press(SECOND, cx);
    let both = Assistants {
        now: true,
        history: true,
    };
    assert_eq!(allowed(&view, cx), both);
    press(SECOND, cx);
    assert_eq!(allowed(&view, cx), now);

    // Off takes back everything, also for the next time.
    press(SECOND, cx);
    press(FIRST, cx);
    assert_eq!(allowed(&view, cx), Assistants::default());
    assert!(cx.debug_bounds(SECOND).is_none());
    press(FIRST, cx);
    assert_eq!(allowed(&view, cx), now);
}

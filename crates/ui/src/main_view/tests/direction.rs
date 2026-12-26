//! From right to left (`system.md` 13) a window is its own mirror. Time in a chart still runs to the
//! right and the cores still count from the left, but nothing measured here lies inside them.

use super::{draw, open, open_in, run_until, sentence_of, sim};
use gpui_kit::{Bounds, Pixels, TestAppContext, VisualTestContext, base::LayoutDirection};
use std::sync::Arc;
use tasklumen_core::{history::NoFile, sim::Story};
use tasklumen_i18n::{Texts, unmarked};

fn turn(direction: LayoutDirection, cx: &mut VisualTestContext) {
    cx.update(|_, cx| crate::direction::set(direction, cx));
    draw(cx);
}

fn places(
    parts: &[&'static str],
    cx: &mut VisualTestContext,
) -> Vec<(&'static str, Bounds<Pixels>)> {
    let found = parts.iter().map(|part| (*part, cx.debug_bounds(part)));
    found
        .map(|(part, at)| (part, at.unwrap_or_else(|| panic!("no {part}"))))
        .collect()
}

/// Each part stands as far from the right edge as it stood from the left one, at the same height
/// and in the same size. Back from left to right, everything is where it was.
pub(super) fn is_mirror(parts: &[&'static str], cx: &mut VisualTestContext) {
    let width = cx.update(|window, _| f32::from(window.viewport_size().width));
    let ltr = places(parts, cx);
    turn(LayoutDirection::Rtl, cx);
    let rtl = places(parts, cx);
    turn(LayoutDirection::Ltr, cx);
    for ((part, ltr), (_, rtl)) in ltr.iter().zip(&rtl) {
        let mirror = width - f32::from(ltr.right());
        assert!(
            (f32::from(rtl.left()) - mirror).abs() <= 1.,
            "{part}: {ltr:?} from left to right, {rtl:?} from right to left, in {width}"
        );
        assert_eq!((rtl.top(), rtl.size), (ltr.top(), ltr.size), "{part}");
    }
    assert_eq!(places(parts, cx), ltr);
}

#[gpui_kit::test]
fn from_right_to_left_the_main_window_is_its_mirror(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let source = sim(Story::CpuHog);
    let (_, cx, _) = open(source.clone(), cx);
    run_until(&source, 60);
    draw(cx);
    is_mirror(
        &[
            "nav-now",
            "nav-processes",
            "nav-settings",
            "page",
            "minimise",
            "maximise",
            "close",
            "now-picture",
            "now-button",
            "now-sure",
        ],
        cx,
    );
}

/// A column at the other side of its place would stand over the words of its neighbour.
#[gpui_kit::test]
fn from_right_to_left_every_column_on_now_stands_over_its_own_words(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let source = sim(Story::CpuHog);
    let (_, cx, _) = open(source.clone(), cx);
    run_until(&source, 60);
    draw(cx);
    is_mirror(&["now-column-0", "now-bar-0", "now-bar-1"], cx);
}

#[gpui_kit::test]
fn in_hebrew_the_window_opens_from_right_to_left_and_says_it_in_hebrew(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let source = sim(Story::CpuHog);
    let texts = Arc::new(Texts::hebrew());
    let (none, admin) = (Arc::new(NoFile::default()), Arc::new(crate::NoAdmin));
    let (replacement, updates) = (Arc::new(crate::NoReplacement), Arc::new(crate::NoUpdates));
    let (view, cx, _) = open_in(texts, source.clone(), none, admin, replacement, updates, cx);
    run_until(&source, 60);
    draw(cx);
    assert!(crate::direction::is_rtl());
    // The buttons of the window stand at the left, the close button outermost.
    let mut at = |part| cx.debug_bounds(part).unwrap_or_else(|| panic!("no {part}"));
    let (close, minimise) = (at("close"), at("minimise"));
    assert!(close.right() <= minimise.left(), "{close:?} {minimise:?}");
    let sentence = cx.update(|_, cx| sentence_of(view.read(cx)));
    let plain = sentence.plain();
    assert!(plain.starts_with('\u{200F}'), "{plain}");
    assert!(unmarked(&plain).contains("המעבד"), "{plain}");
    turn(LayoutDirection::Ltr, cx);
}

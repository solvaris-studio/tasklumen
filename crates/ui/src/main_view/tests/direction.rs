//! From right to left (`system.md` 13) a window is its own mirror. Time in a chart still runs to the
//! right and the cores still count from the left, but nothing measured here lies inside them.

use super::{draw, open, run_until, sim};
use gpui_kit::{Bounds, Pixels, TestAppContext, VisualTestContext, base::LayoutDirection};
use tasklumen_core::sim::Story;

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

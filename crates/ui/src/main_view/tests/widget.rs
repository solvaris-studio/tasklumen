//! The floating widget: its size, what it says, and the difference between a click and a drag.

use super::{draw, every_scenario, run_until, sim};
use crate::{Widget, WidgetSize, WidgetStarted};
use gpui_kit::{
    Bounds, Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px, size,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
    time::Duration,
};
use tasklumen_core::{
    model::ProbeSource as _,
    sim::{SimProbe, Story},
};
use tasklumen_i18n::Texts;

/// What the widget asked the app for.
#[derive(Default)]
pub(super) struct Seen {
    asked: RefCell<Vec<&'static str>>,
    fits: Cell<(f32, f32)>,
}

pub(super) fn open(
    source: Arc<SimProbe>,
    chosen: WidgetSize,
    cx: &mut TestAppContext,
) -> (Entity<Widget>, &mut VisualTestContext, Rc<Seen>) {
    let seen = Rc::new(Seen::default());
    let asks = |what: &'static str| {
        let seen = seen.clone();
        Rc::new(move |_: &mut gpui_kit::Window, _: &mut gpui_kit::App| {
            seen.asked.borrow_mut().push(what);
        })
    };
    let fits = seen.clone();
    let started = WidgetStarted {
        size: chosen,
        open: asks("open"),
        drag: asks("drag"),
        menu: asks("menu"),
        fit: Rc::new(move |wide, high, _, _| fits.fits.set((wide, high))),
        is_round: true,
    };
    let texts = Arc::new(Texts::english());
    let (view, cx) =
        cx.add_window_view(|window, cx| Widget::new(source, texts, started, window, cx));
    // The first frame finds out the size, and the next one has it.
    draw(cx);
    let (wide, high) = seen.fits.get();
    cx.simulate_resize(size(px(wide), px(high)));
    draw(cx);
    (view, cx, seen)
}

pub(super) fn start(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
}

/// The main window was never open: the app started with Windows, in Hebrew or Arabic.
#[gpui_kit::test]
fn english_texts_read_from_left_to_right_on_any_windows(cx: &mut TestAppContext) {
    use gpui_kit::base::LayoutDirection;
    start(cx);
    cx.update(|cx| LayoutDirection::Rtl.set_global(cx));
    let (_, cx, _) = open(sim(Story::Calm), WidgetSize::Medium, cx);
    assert!(!cx.update(|_, cx| LayoutDirection::global(cx).is_rtl()));
}

/// The readings end 14 above the edge, whatever the sentence says, and the few words of the small one
/// have room.
#[gpui_kit::test]
fn the_window_is_as_large_as_what_it_shows(cx: &mut TestAppContext) {
    start(cx);
    let check = |name: &str, source: Arc<SimProbe>, cx: &mut TestAppContext| {
        for chosen in WidgetSize::ALL {
            let (_, cx, seen) = open(source.clone(), chosen, cx);
            let (wide, high) = seen.fits.get();
            let tubes = cx.debug_bounds("widget-tubes").unwrap();
            let name = format!("{name}, {chosen:?}: {wide} x {high}");
            if chosen == WidgetSize::Small {
                assert_eq!(high, 40., "{name}");
                assert!((130. ..420.).contains(&wide), "{name}");
            } else {
                let below = high - f32::from(tubes.bottom());
                assert!((below - 15.).abs() < 1.5, "{name}: {below} below");
                assert!(high < 300., "{name}");
                assert!(f32::from(tubes.right()) <= wide - 16., "{name}");
            }
            cx.update(|window, _| window.remove_window());
        }
    };
    check("no data", sim(Story::Calm), cx);
    for story in Story::ALL {
        let source = sim(*story);
        run_until(&source, 40);
        check(&format!("{story:?}"), source, cx);
    }
    for (name, source) in every_scenario() {
        check(name, source, cx);
    }
}

#[gpui_kit::test]
fn a_click_opens_tasklumen_and_a_drag_does_not(cx: &mut TestAppContext) {
    start(cx);
    let source = sim(Story::MemoryPressure);
    run_until(&source, 40);
    let (_, cx, seen) = open(source, WidgetSize::Medium, cx);
    let at = cx.debug_bounds("widget").unwrap().center();
    let asked = || std::mem::take(&mut *seen.asked.borrow_mut());
    let none = Modifiers::default();
    cx.simulate_click(at, none);
    assert_eq!(asked(), ["open"]);

    // A hand that is not quite still.
    let near = at + point(px(2.), px(-3.));
    cx.simulate_mouse_down(at, MouseButton::Left, none);
    cx.simulate_mouse_move(near, MouseButton::Left, none);
    cx.simulate_mouse_up(near, MouseButton::Left, none);
    assert_eq!(asked(), ["open"]);

    let far = at + point(px(20.), px(0.));
    cx.simulate_mouse_down(at, MouseButton::Left, none);
    cx.simulate_mouse_move(far, MouseButton::Left, none);
    cx.simulate_mouse_move(at, MouseButton::Left, none);
    cx.simulate_mouse_up(at, MouseButton::Left, none);
    assert_eq!(asked(), ["drag"], "once, and no click at its end");

    // The pointer only passes by.
    cx.simulate_mouse_move(far, None, none);
    cx.simulate_mouse_up(far, MouseButton::Left, none);
    assert!(asked().is_empty());

    cx.simulate_mouse_down(at, MouseButton::Right, none);
    cx.simulate_mouse_up(at, MouseButton::Right, none);
    assert_eq!(asked(), ["menu"]);
}

#[gpui_kit::test]
fn it_says_what_the_page_now_says(cx: &mut TestAppContext) {
    start(cx);
    let source = sim(Story::MemoryPressure);
    run_until(&source, 40);
    let (view, cx, seen) = open(source.clone(), WidgetSize::Small, cx);
    let (words, lit) = view.read_with(cx, |view, _| view.small().unwrap());
    assert_eq!(words, "Memory low", "without the name of the app");
    assert_eq!(lit, Some(1), "the tube of the memory");
    let title = cx.window_title().unwrap();
    assert!(title.contains("Northwind Browser"), "{title}");
    assert!(
        title.contains("Processor") && title.contains("Graphics"),
        "{title}"
    );

    let small = seen.fits.get();
    cx.update(|_, cx| view.update(cx, |view, cx| view.set_size(WidgetSize::Large, cx)));
    for _ in 0..2 {
        draw(cx);
    }
    let large = seen.fits.get();
    assert!(large.0 == 400. && large.1 > small.1, "{large:?}");

    let calm = sim(Story::Calm);
    run_until(&calm, 40);
    let (view, cx, _) = open(calm, WidgetSize::Small, &mut cx.cx);
    let (words, lit) = view.read_with(cx, |view, _| view.small().unwrap());
    assert_eq!((words.as_str(), lit), ("Running normally", None));
}

/// Nothing is drawn again while nothing on it looks different.
#[gpui_kit::test]
fn it_is_drawn_again_only_if_it_looks_different(cx: &mut TestAppContext) {
    start(cx);
    let source = sim(Story::Calm);
    run_until(&source, 40);
    let (view, cx, _) = open(source.clone(), WidgetSize::Small, cx);
    let drawn = Rc::new(Cell::new(0));
    let count = drawn.clone();
    let _told = cx.update(|_, cx| cx.observe(&view, move |_, _| count.set(count.get() + 1)));
    // The same reading once more.
    for _ in 0..5 {
        cx.update(|_, cx| view.update(cx, |view, cx| view.look(cx)));
    }
    cx.run_until_parked();
    assert_eq!(drawn.get(), 0);
    cx.update(|_, cx| view.update(cx, |view, cx| view.set_size(WidgetSize::Medium, cx)));
    cx.run_until_parked();
    assert_eq!(drawn.get(), 1);
    assert!(source.latest().is_some());
}

/// The tubes of the small and the medium one have no names. The large one has them.
#[gpui_kit::test]
fn a_tube_without_a_name_has_a_hint(cx: &mut TestAppContext) {
    const WAITS: Duration = Duration::from_millis(600);
    start(cx);
    let source = sim(Story::CpuHog);
    run_until(&source, 40);
    let hint = |cx: &mut VisualTestContext| {
        draw(cx);
        cx.executor().advance_clock(WAITS);
        draw(cx);
        cx.debug_bounds("widget-hint").is_some()
    };
    for chosen in [WidgetSize::Small, WidgetSize::Medium] {
        let (view, cx, _) = open(source.clone(), chosen, cx);
        let at = |tube: &'static str, cx: &mut VisualTestContext| {
            let tube = cx.debug_bounds(tube).unwrap();
            // The thin tube has room around it.
            point(tube.left() + px(1.), tube.center().y)
        };
        let told = |cx: &mut VisualTestContext| {
            view.read_with(cx, |view, _| view.told().map(str::to_owned))
        };
        assert!(!hint(cx));
        let first = at("widget-tube-0", cx);
        cx.simulate_mouse_move(first, None, Modifiers::default());
        draw(cx);
        assert!(cx.debug_bounds("widget-hint").is_none(), "not at once");
        assert!(hint(cx), "{chosen:?}");
        let words = told(cx).unwrap();
        assert!(
            words.starts_with("Processor ") && words.ends_with('%'),
            "{words}"
        );

        // To the next one at once, and the numbers stay those of now.
        let second = at("widget-tube-1", cx);
        cx.simulate_mouse_move(second, None, Modifiers::default());
        draw(cx);
        assert!(cx.debug_bounds("widget-hint").is_some());
        assert!(told(cx).unwrap().starts_with("Memory "), "{chosen:?}");

        // Beside the tubes there is none. It keeps its words until it is gone.
        cx.simulate_mouse_move(point(px(2.), px(2.)), None, Modifiers::default());
        view.update(cx, |view, cx| view.look(cx));
        assert!(told(cx).unwrap().starts_with("Memory "));
        assert!(!hint(cx));

        // A press takes it away at once.
        cx.simulate_mouse_move(first, None, Modifiers::default());
        assert!(hint(cx));
        cx.simulate_mouse_down(first, MouseButton::Left, Modifiers::default());
        draw(cx);
        assert!(cx.debug_bounds("widget-hint").is_none());
        cx.update(|window, _| window.remove_window());
    }
    let (view, cx, _) = open(source, WidgetSize::Large, cx);
    let tubes = cx.debug_bounds("widget-tubes").unwrap();
    let first = point(tubes.left() + px(3.), tubes.center().y);
    cx.simulate_mouse_move(first, None, Modifiers::default());
    assert!(!hint(cx));
    assert!(view.read_with(cx, |view, _| view.told().is_none()));
}

/// Beside the widget, never on it: the medium one has a sentence above its tubes.
#[gpui_kit::test]
fn a_hint_leaves_the_widget_readable(cx: &mut TestAppContext) {
    start(cx);
    let source = sim(Story::CpuHog);
    run_until(&source, 40);
    for chosen in [WidgetSize::Small, WidgetSize::Medium] {
        // In the lower corner of the screen, where it starts, and in the upper one.
        for is_low in [true, false] {
            let (_, cx, _) = open(source.clone(), chosen, cx);
            let widget = cx.update(|window, _| window.viewport_size());
            let above = if is_low { px(900.) } else { px(8.) };
            let screen = size(px(1600.), px(908.) + widget.height);
            let corner = point(widget.width - px(1592.), -above);
            cx.update(|window, _| {
                window.simulate_popup_room(Some(Bounds::new(corner, screen)));
            });
            draw(cx);
            let tube = cx.debug_bounds("widget-tube-1").unwrap().center();
            cx.simulate_mouse_move(tube, None, Modifiers::default());
            cx.executor().advance_clock(Duration::from_millis(600));
            draw(cx);
            cx.executor().advance_clock(Duration::from_millis(600));
            draw(cx);
            let hint = cx.debug_bounds("widget-hint").unwrap();
            if is_low {
                assert!(hint.bottom() <= px(0.), "{chosen:?}: {hint:?}");
            } else {
                assert!(hint.top() >= widget.height, "{chosen:?}: {hint:?}");
            }
            cx.update(|window, _| window.remove_window());
        }
    }
}

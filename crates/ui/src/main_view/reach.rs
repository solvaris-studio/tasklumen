//! What the screen reader wants to see and to press (`system.md` 15). It goes where no key and no
//! mouse was, so that can be scrolled out of view, and the library sends a press only to what is
//! seen. Here the page scrolls there with the next frame, and then the press comes.

use gpui_kit::{
    App, Bounds, Div, ElementId, Global, Hitbox, HitboxBehavior, MouseButton, MouseDownEvent,
    MouseUpEvent, ParentElement as _, Pixels, PlatformInput, Point, ScrollHandle, Stateful,
    StatefulInteractiveElement as _, Styled as _, Window,
    accesskit::{Action, ActionData},
    canvas, point, px,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

/// One frame for a list that scrolls by itself, one for the page around it, one for the press, and
/// one more for a page that changed meanwhile. After that the press is dropped: a late one would be
/// a surprise.
const FRAMES: u8 = 4;
/// Where the press tries to reach the control, as parts of what is seen of it: the middle first.
const PLACES: [f32; 3] = [1. / 2., 1. / 6., 5. / 6.];

/// Where the page scrolls once.
struct Wanted(Bounds<Pixels>);

impl Global for Wanted {}

/// Asks the page to scroll there.
pub(super) fn show(bounds: Bounds<Pixels>, cx: &mut App) {
    cx.set_global(Wanted(bounds));
}

/// What was asked for since the last time.
pub(super) fn take_wanted(cx: &mut App) -> Option<Bounds<Pixels>> {
    cx.has_global::<Wanted>()
        .then(|| cx.remove_global::<Wanted>().0)
}

/// What a control keeps from one frame to the next. Only while it is drawn.
pub(super) fn kept<T: Default + 'static>(name: &'static str, window: &mut Window) -> Rc<T> {
    window.with_global_id(ElementId::from(name), |id, window| {
        window.with_element_state(id, |state: Option<Rc<T>>, _| {
            let state = state.unwrap_or_default();
            (state.clone(), state)
        })
    })
}

/// What the reader asked of one control.
#[derive(Default)]
struct Asked {
    press: Cell<bool>,
    /// For so many frames more.
    frames: Cell<u8>,
}

impl Asked {
    fn ask(&self, press: bool, window: &mut Window) {
        self.press.set(press || self.press.get());
        self.frames.set(FRAMES);
        window.refresh();
    }

    /// The control has been drawn here: the press goes to the part of it that is seen. `moved`: the
    /// list around it has just been scrolled, so it stands elsewhere in the next frame.
    fn answer(&self, control: Hitbox, moved: bool, window: &mut Window, cx: &mut App) {
        let left = self.frames.get();
        if left == 0 {
            return;
        }
        let seen = control.bounds.intersect(&window.content_mask().bounds);
        if (moved || (self.press.get() && seen.is_empty())) && left > 1 {
            self.frames.set(left - 1);
            window.on_next_frame(|window, _| window.refresh());
            return;
        }
        self.frames.set(0);
        if self.press.replace(false) && !seen.is_empty() {
            window.defer(cx, move |window, cx| {
                if let Some(at) = reached(&control, seen, window) {
                    click(at, window, cx);
                }
            });
        }
    }
}

/// Where a click reaches the control now. Nowhere if a question, the palette or a menu lies over it:
/// the click would press that instead, even "Delete all".
fn reached(control: &Hitbox, seen: Bounds<Pixels>, window: &Window) -> Option<Point<Pixels>> {
    let places = PLACES
        .iter()
        .flat_map(|down| PLACES.iter().map(move |across| (*across, *down)));
    places
        .map(|(across, down)| {
            seen.origin + point(seen.size.width * across, seen.size.height * down)
        })
        .find(|at| control.is_hovered_at(*at, window))
}

/// Scrolls the list so that this entry of it is seen. `false`: it is, or the list cannot.
fn scroll_to(entry: Bounds<Pixels>, list: &ScrollHandle) -> bool {
    let (seen, before) = (list.bounds(), list.offset());
    let (above, below) = (seen.top() - entry.top(), entry.bottom() - seen.bottom());
    let mut offset = before;
    if above > px(0.) {
        offset.y += above;
    } else if below > px(0.) {
        offset.y -= below;
    }
    offset.y = offset.y.min(px(0.)).max(-list.max_offset().y);
    list.set_offset(offset);
    offset != before
}

/// A click of the left button, as the library makes it for a reader.
fn click(position: Point<Pixels>, window: &mut Window, cx: &mut App) {
    let down = MouseDownEvent {
        button: MouseButton::Left,
        position,
        click_count: 1,
        ..MouseDownEvent::default()
    };
    let up = MouseUpEvent {
        button: MouseButton::Left,
        position,
        click_count: 1,
        ..MouseUpEvent::default()
    };
    window.dispatch_event(PlatformInput::MouseDown(down), cx);
    window.dispatch_event(PlatformInput::MouseUp(up), cx);
}

pub(super) trait Reach {
    /// A screen reader can bring it into view and press it there, wherever the page is scrolled.
    /// For what has a click: every stop has it already.
    fn in_reach(self) -> Self;
    /// The same for an entry of a list that scrolls by itself: the list goes there, then the page.
    fn in_reach_of(self, list: &ScrollHandle) -> Self;
    /// The same without the press, for what only holds entries. A click on its middle would choose
    /// the entry that stands there.
    fn in_view(self) -> Self;
}

impl Reach for Stateful<Div> {
    fn in_reach(self) -> Self {
        answering(self, &[Action::ScrollIntoView, Action::Click], None)
    }

    fn in_reach_of(self, list: &ScrollHandle) -> Self {
        let list = Some(list.clone());
        answering(self, &[Action::ScrollIntoView, Action::Click], list)
    }

    fn in_view(self) -> Self {
        answering(self, &[Action::ScrollIntoView], None)
    }
}

fn answering(
    control: Stateful<Div>,
    actions: &[Action],
    list: Option<ScrollHandle>,
) -> Stateful<Div> {
    let asked: Rc<RefCell<Rc<Asked>>> = Rc::default();
    actions
        .iter()
        .fold(control, |control, action| {
            let (asked, press) = (asked.clone(), *action == Action::Click);
            control.on_a11y_action(*action, move |_: Option<&ActionData>, window, _| {
                asked.borrow().ask(press, window);
            })
        })
        .child(
            canvas(
                move |bounds, window, cx| {
                    let kept = kept::<Asked>("asked", window);
                    *asked.borrow_mut() = kept.clone();
                    let page = window.content_mask().bounds;
                    let asked = kept.frames.get() > 0;
                    let moved = asked && list.is_some_and(|list| scroll_to(bounds, &list));
                    if asked && !moved && !bounds.is_contained_within(&page) {
                        show(bounds, cx);
                    }
                    #[cfg(test)]
                    for_tests::remember(bounds, &kept);
                    let place = window.insert_hitbox(bounds, HitboxBehavior::Normal);
                    (kept, place, moved)
                },
                |_, (asked, place, moved), window, cx| asked.answer(place, moved, window, cx),
            )
            .absolute()
            .inset_0(),
        )
}

/// The library has no way for a test to ask as a screen reader does.
#[cfg(test)]
pub(super) mod for_tests {
    use super::*;

    thread_local! {
        static DRAWN: RefCell<Vec<(Bounds<Pixels>, Rc<Asked>)>> = RefCell::default();
    }

    pub(super) fn remember(bounds: Bounds<Pixels>, asked: &Rc<Asked>) {
        DRAWN.with_borrow_mut(|drawn| {
            drawn.retain(|(_, one)| !Rc::ptr_eq(one, asked));
            drawn.push((bounds, asked.clone()));
        });
    }

    /// A control as a reader keeps it, which finds it also after something came to lie over it.
    pub(in crate::main_view) struct Control(Rc<Asked>);

    impl Control {
        pub(in crate::main_view) fn press(&self, window: &mut Window) {
            self.0.ask(true, window);
        }
    }

    /// The control with these bounds, or else the last one that was drawn here.
    pub(in crate::main_view) fn control(at: Bounds<Pixels>) -> Control {
        let asked = DRAWN.with_borrow(|drawn| {
            let here = drawn.iter().rfind(|(it, _)| *it == at);
            let found = here.or_else(|| drawn.iter().rfind(|(it, _)| at.contains(&it.center())));
            found.map(|(_, asked)| asked.clone())
        });
        Control(asked.expect("a control here"))
    }

    /// Asks the control that was last drawn here.
    pub(in crate::main_view) fn ask(at: Bounds<Pixels>, press: bool, window: &mut Window) {
        control(at).0.ask(press, window);
    }
}

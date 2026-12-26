//! The stops of the Tab key, and the frame around the one that has the keyboard (`system.md` 5
//! and 14).

use super::{
    MainView,
    marked::{has_rtl, stretches},
    pages::{PAGES, same},
    reach::{Reach as _, kept, show, take_wanted},
};
use crate::{NextStop, PreviousStop, performance, theme::Palette};
use gpui_kit::{
    AnyElement, App, BorderStyle, Bounds, BoxShadow, ClickEvent, Context, Div, FocusHandle, Hsla,
    InteractiveElement as _, IntoElement as _, PaintQuad, ParentElement as _, Pixels, Role,
    ScrollHandle, Stateful, StatefulInteractiveElement as _, StyleRefinement, Styled as _,
    TextAlign, TextLayout, Window, accesskit::Action, canvas, div, point, px, quad, size,
    transparent_black,
};
use std::{cell::Cell, ops::Range, rc::Rc};
use tasklumen_core::model::Page;

/// The frame stands this far from the control, and is this thick.
const AWAY: f32 = 1.;
const THICK: f32 = 2.;
/// What comes into view with the keyboard keeps this distance from the edge of the page.
const EDGE: f32 = 16.;
/// The colours of [`mark`].
const KEYS: f32 = 0.5;
const NO_KEY: f32 = 0.25;
/// The words on Now that lead somewhere: at most so many in the sentence, and as many in the less
/// important findings, which begin here.
pub(super) const ALSO: usize = 4;
pub(super) const WORDS: usize = 2 * ALSO;

/// What can be pressed, as a stop of the Tab key. Enter and the space bar press it. The frame is
/// there only while the keyboard is in use.
pub(super) trait Stop {
    fn stop(self, palette: &Palette) -> Self;
    /// For rows and entries that touch each other: the frame lies inside.
    fn stop_inside(self, palette: &Palette) -> Self;
    /// For what holds entries and has no click of its own: a screen reader presses an entry, not it.
    fn stop_around(self, palette: &Palette) -> Self;
}

impl Stop for Stateful<Div> {
    fn stop(self, palette: &Palette) -> Self {
        framed(self.in_reach(), around(palette))
    }

    fn stop_inside(self, palette: &Palette) -> Self {
        let frame = vec![ring(palette.ink, THICK, true)];
        framed(self.in_reach(), |style| style.shadow(frame))
    }

    fn stop_around(self, palette: &Palette) -> Self {
        framed(self.in_view(), around(palette))
    }
}

/// The frame outside of a control.
fn around(palette: &Palette) -> impl FnOnce(StyleRefinement) -> StyleRefinement + use<> {
    // The gap lies over the frame, and fills what has no ground of its own.
    let frames = vec![
        ring(palette.ink, AWAY + THICK, false),
        ring(palette.layer, AWAY, false),
    ];
    // Round corners also where the control has none.
    |style| style.shadow(frames).rounded(px(4.))
}

fn framed(
    control: Stateful<Div>,
    frame: impl FnOnce(StyleRefinement) -> StyleRefinement,
) -> Stateful<Div> {
    control
        .tab_index(0)
        .focus(|style| style.text_bg(mark(NO_KEY)))
        .focus_visible(|style| frame(style).text_bg(mark(KEYS)))
        .child(
            canvas(
                |bounds, window, cx| {
                    let ground = window.text_style().background_color;
                    if ground == Some(mark(KEYS)) {
                        window.request_autoscroll(bounds);
                    }
                    // The screen reader brought the focus here without a key. Once, so that the
                    // mouse can scroll away from it.
                    let here = ground == Some(mark(NO_KEY)) && window.is_a11y_active();
                    let was_here = kept::<Cell<bool>>("reader", window).replace(here);
                    if here && !was_here && !bounds.intersects(&window.content_mask().bounds) {
                        show(bounds, cx);
                    }
                },
                |_, (), _, _| {},
            )
            .absolute()
            .inset_0(),
        )
}

/// An element does not tell what it contains that it has the keyboard. Its text style does reach
/// them, so the style of the focus carries this ground, which nobody sees. It has another colour
/// while the last input was no key.
fn mark(hue: f32) -> Hsla {
    Hsla {
        h: hue,
        ..transparent_black()
    }
}

/// A line of this width around a control, or inside its edge. It takes no room.
pub(super) fn ring(color: Hsla, spread: f32, inset: bool) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(spread),
        inset,
    }
}

/// The frame of the chosen entry in a list that is one stop, there while the list has the
/// keyboard. It lies inside the edge of what contains it.
pub(super) fn frame(list: &FocusHandle, palette: &Palette) -> impl gpui_kit::IntoElement + use<> {
    let (list, ink) = (list.clone(), palette.ink);
    // On a frame or a ground of highlight it needs a gap (`system.md` 3.4).
    let gap = if palette.contrast.is_some() { AWAY } else { 0. };
    canvas(
        move |entry, window, _| {
            let shows = list.is_focused(window) && window.last_input_was_keyboard();
            if shows {
                window.request_autoscroll(entry);
            }
            shows
        },
        move |entry, shows, window, _| {
            if shows {
                window.paint_quad(outline(entry, ink));
            }
        },
    )
    .absolute()
    .inset(px(gap))
}

fn outline(around: Bounds<Pixels>, ink: Hsla) -> PaintQuad {
    quad(
        around,
        px(4.),
        transparent_black(),
        px(THICK),
        ink,
        BorderStyle::Solid,
    )
}

/// Words inside a sentence that lead somewhere, as a stop. A text has no place for it of its own.
pub(super) fn word(
    at: usize,
    focus: &FocusHandle,
    layout: TextLayout,
    range: Range<usize>,
    heard: String,
    palette: &Palette,
    press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let (has_focus, ink) = (focus.clone(), palette.ink);
    let press = Rc::new(press);
    let press_heard = press.clone();
    div()
        .id(("word", at))
        // "Northwind Browser, show in Processes" (`system.md` 15).
        .role(Role::Link)
        .aria_label(heard)
        .track_focus(focus)
        .absolute()
        .size_0()
        .on_click(move |event, window, cx| press(event, window, cx))
        // It has no size, so the library finds no place for the click of a screen reader.
        .on_a11y_action(Action::Click, move |_, window, cx| {
            press_heard(&ClickEvent::default(), window, cx);
        })
        .child(
            canvas(
                move |_, window, _| {
                    if !has_focus.is_focused(window) || !window.last_input_was_keyboard() {
                        return Vec::new();
                    }
                    let parts = parts(&layout, window.text_style().text_align, &range);
                    if let Some(whole) = parts.iter().copied().reduce(|a, b| a.union(&b)) {
                        window.request_autoscroll(whole);
                    }
                    parts
                },
                move |_, parts, window, _| {
                    for part in parts {
                        window.paint_quad(outline(part, ink));
                    }
                },
            )
            .size_0(),
        )
        .into_any_element()
}

/// Where these letters stand, one frame for each line. Among letters from right to left the words can
/// stand apart also in one line, and then each part has its frame.
fn parts(layout: &TextLayout, align: TextAlign, range: &Range<usize>) -> Vec<Bounds<Pixels>> {
    let around = px(AWAY + THICK);
    // Below the line, so that the frame does not cross the foot of a "y".
    let frame = |left: Pixels, right: Pixels, top: Pixels, height: Pixels| Bounds {
        origin: point(left - around, top),
        size: size(right - left + around * 2., height + around),
    };
    if has_rtl(&layout.text()) {
        let parts = stretches(layout, align, range).into_iter();
        return parts
            .map(|part| part.place)
            .map(|at| frame(at.left(), at.right(), at.top(), at.size.height))
            .collect();
    }
    let (Some(from), Some(to)) = (
        layout.position_for_index(range.start),
        layout.position_for_index(range.end),
    ) else {
        return Vec::new();
    };
    let (text, line) = (layout.bounds(), layout.line_height());
    let mut found = Vec::new();
    let mut top = from.y;
    while top <= to.y {
        let left = if top == from.y { from.x } else { text.left() };
        let right = if top == to.y { to.x } else { text.right() };
        if right > left {
            found.push(frame(left, right, top, line));
        }
        top += line;
    }
    found
}

/// Whether the next frame brings the stop with the keyboard into view.
#[derive(Default)]
pub(super) struct Reveal {
    asked: Cell<bool>,
    /// Where the stop was in the last frame, on the page or outside of it.
    pub(super) at: Cell<Option<Bounds<Pixels>>>,
}

/// Stands before the page: what was said about stops outside of it does not scroll it.
pub(super) fn outside(reveal: &Rc<Reveal>) -> impl gpui_kit::IntoElement + use<> {
    let reveal = reveal.clone();
    canvas(
        move |_, window, cx| {
            reveal.at.set(window.take_autoscroll());
            take_wanted(cx);
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_0()
}

/// After a key, or when the screen reader wants it: scrolls the page so that the stop is in view. It
/// stands after the page, which has said by then where the stop is.
pub(super) fn reveal(reveal: &Rc<Reveal>, scroll: &ScrollHandle) -> impl gpui_kit::IntoElement {
    let (reveal, scroll) = (reveal.clone(), scroll.clone());
    canvas(
        move |_, window, cx| {
            let stop = window.take_autoscroll();
            reveal.at.set(stop.or(reveal.at.get()));
            let asked = reveal.asked.replace(false);
            let Some(stop) = take_wanted(cx).or(stop.filter(|_| asked)) else {
                return;
            };
            let (page, mut offset) = (scroll.bounds(), scroll.offset());
            let (above, below) = (
                page.top() + px(EDGE) - stop.top(),
                stop.bottom() + px(EDGE) - page.bottom(),
            );
            if above > px(0.) {
                offset.y += above;
            } else if below > px(0.) {
                offset.y -= below;
            } else {
                return;
            }
            offset.y = offset.y.min(px(0.)).max(-scroll.max_offset().y);
            scroll.set_offset(offset);
            window.request_animation_frame();
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_0()
}

/// Where the arrows go in a list that is one stop, from the entry at `now` of `0..=last`.
pub(super) type Way = fn(now: usize, last: usize) -> usize;
pub(super) const PREVIOUS: Way = |now, _| now.saturating_sub(1);
pub(super) const NEXT: Way = |now, last| (now + 1).min(last);
pub(super) const FIRST: Way = |_, _| 0;
pub(super) const LAST: Way = |_, last| last;

impl MainView {
    /// What has the keyboard while nothing else does: the rows of the page, or the list of pages.
    pub(super) fn rest(&self) -> &FocusHandle {
        if has_rows(self.page) {
            &self.table_focus
        } else {
            &self.pages_focus
        }
    }

    /// What gets the keyboard after a question: the one that lay under it, or else the page.
    pub(super) fn after_question(&self) -> &FocusHandle {
        if self.asks() {
            &self.question_focus
        } else {
            self.rest()
        }
    }

    /// What had the keyboard is gone, such as a button that was there only until it was pressed.
    pub(super) fn focus_lost(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.palette.is_some() {
            return;
        }
        window.focus(self.after_question(), cx);
    }

    /// While no row is chosen, the frame of the table lies around the page.
    pub(super) fn no_row_chosen(&self) -> bool {
        match self.page {
            Page::Processes => self.table.selected.is_none(),
            Page::Startup => self.startup.selected.is_none(),
            Page::Users => self.users.selected.is_none(),
            Page::Details => self.details.selected.is_none(),
            Page::Services => self.service.is_none(),
            Page::Ports => self.find.selected.is_none(),
            Page::LookBack => self
                .shown_look_back()
                .is_none_or(|shown| shown.chosen.is_none()),
            _ => false,
        }
    }

    pub(super) fn next_stop(&mut self, _: &NextStop, window: &mut Window, cx: &mut Context<Self>) {
        self.move_stop(Window::focus_next, window, cx);
    }

    pub(super) fn previous_stop(
        &mut self,
        _: &PreviousStop,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_stop(Window::focus_prev, window, cx);
    }

    fn move_stop(
        &mut self,
        step: fn(&mut Window, &mut App),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // These have arrows, and nothing behind them can be reached.
        if self.menu.is_some() || self.palette.is_some() {
            return;
        }
        step(window, cx);
        if self.asks() {
            // A question keeps the keyboard until it has an answer.
            let first = window.focused(cx);
            while !self.question_focus.contains_focused(window, cx) {
                step(window, cx);
                if window.focused(cx) == first {
                    window.focus(&self.question_focus, cx);
                }
            }
        }
        self.reveal.asked.set(true);
        cx.notify();
    }

    /// The arrows move the row also while one of the buttons above it has the keyboard, which then
    /// goes to the rows.
    pub(super) fn focus_rows(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if (has_rows(self.page) || self.page == Page::Ports) && !self.asks() {
            self.reveal.asked.set(true);
            window.focus(&self.table_focus, cx);
        }
    }

    /// The next frame brings what the arrows chose into view.
    pub(super) fn show_the_stop(&self) {
        self.reveal.asked.set(true);
    }

    /// Page up and Page down, by this part of what is in view. A table moves its row instead.
    pub(super) fn scroll_page(&mut self, part: f32, cx: &mut Context<Self>) {
        if self.asks() || self.palette.is_some() {
            return;
        }
        let scroll = &self.page_scroll;
        let mut offset = scroll.offset();
        offset.y -= scroll.bounds().size.height * part;
        offset.y = offset.y.min(px(0.)).max(-scroll.max_offset().y);
        scroll.set_offset(offset);
        cx.notify();
    }

    /// The arrows in the list of pages open another page. The list keeps the keyboard.
    pub(super) fn page_by(&mut self, way: Way, window: &mut Window, cx: &mut Context<Self>) {
        let pages = PAGES.into_iter().map(|(page, _)| page);
        let pages: Vec<_> = pages.chain([Page::Settings]).collect();
        let now = pages.iter().position(|page| same(*page, self.page));
        let next = way(now.unwrap_or(0), pages.len() - 1);
        if !self.asks() && Some(next) != now {
            self.open_page(self.entry_page(pages[next]), window, cx);
            window.focus(&self.pages_focus, cx);
        }
    }

    /// The same in the picture on Now, whose columns end at `last`.
    pub(super) fn column_by(&mut self, way: Way, last: usize, cx: &mut Context<Self>) {
        self.picture_at = way(self.picture_at.min(last), last);
        cx.notify();
    }

    /// The same in the list of devices on Performance.
    pub(super) fn device_by(&mut self, way: Way, window: &mut Window, cx: &mut Context<Self>) {
        let Page::Performance(view) = self.page else {
            return;
        };
        let snapshot = self.latest();
        let entries =
            performance::entries(snapshot.as_deref(), &self.source.statics(), &self.texts);
        let now = entries.iter().position(|entry| entry.view == view);
        let next = way(now.unwrap_or(0), entries.len().saturating_sub(1));
        if let Some(entry) = entries.get(next).filter(|_| Some(next) != now) {
            self.open_device(entry.view, window, cx);
        }
    }

    pub(super) fn open_device(
        &mut self,
        view: tasklumen_core::model::PerfView,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_page(Page::Performance(view), window, cx);
        window.focus(&self.devices_focus, cx);
    }
}

/// The pages whose content is one table with rows to choose from.
pub(super) fn has_rows(page: Page) -> bool {
    matches!(
        page,
        Page::Processes
            | Page::Startup
            | Page::Users
            | Page::Details
            | Page::Services
            | Page::LookBack
    )
}

//! How a state looks (`system.md` 3.4 and 6.1). Our own themes show it with a shade of the ground. A
//! contrast theme of Windows has no shades: there a state is a frame, an outline, or the colour of
//! highlight.

use super::stops::ring;
use crate::theme::Palette;
use gpui_kit::{
    AnyView, App, Div, Hsla, InteractiveElement, IntoElement, ParentElement, Pixels, SharedString,
    Stateful, StatefulInteractiveElement, Styled, Window, canvas,
    component::{ActiveTheme as _, tooltip::Tooltip},
    div, px, transparent_black,
};

use crate::direction::Sides as _;

/// The radius of a corner that clips what lies in it. The library draws what is inside such a clip as a
/// group of its own, and `Window::painted_quads` leaves that out: for the tests the corner is square.
pub(super) fn clip_radius(radius: f32) -> Pixels {
    px(if cfg!(test) { 0. } else { radius })
}

/// What the pointer is over, for the frame inside it. The nearest one around the frame counts.
const POINTED: &str = "pointed";

pub(super) trait Shapes: Sized {
    /// Under the pointer: a row, a page, a head, a range. In a contrast theme a frame of 1 px in
    /// highlight, which is a child, so that it leaves the frame of the keyboard alone. It comes after
    /// what lies inside. Without a ground, our own themes show nothing.
    fn pointed(self, ground: Option<Hsla>, palette: &Palette) -> Self;
    /// Under the pointer: an entry of a menu, a button of the title bar. In a contrast theme it is
    /// filled with highlight, and its words take the text of highlight. Without an id the library
    /// would not know the pointer when it lays out the words.
    fn pointed_face(self, ground: Option<Hsla>, palette: &Palette) -> Self
    where
        Self: StatefulInteractiveElement;
    /// The same for a button of a page. The main one is filled at rest too, so in a contrast theme
    /// a line inside the edge says where the pointer is.
    fn pointed_button(self, ground: Option<Hsla>, palette: &Palette) -> Self
    where
        Self: StatefulInteractiveElement;
    /// The open page or device.
    fn open_page(self, is_open: bool, palette: &Palette) -> Self;
    /// The ground and the words of the chosen row, with the colours of `Palette::chosen`.
    fn chosen_row(self, is_chosen: bool, palette: &Palette) -> Self;
    /// The band of the sorted column: a line at each of its sides in a contrast theme.
    fn band(self, palette: &Palette) -> Self;
    /// A text field, in use or not (`system.md` 5.2). Without an id its line would not follow the
    /// pointer.
    fn field(self, is_in_use: bool, palette: &Palette) -> Self
    where
        Self: StatefulInteractiveElement;
}

impl<E: InteractiveElement + ParentElement + Styled> Shapes for E {
    fn pointed(self, ground: Option<Hsla>, palette: &Palette) -> Self {
        match (palette.contrast, ground) {
            (Some(colors), _) => self.group(POINTED).child(
                framed(1., transparent_black())
                    .group_hover(POINTED, |style| style.border_color(colors.highlight)),
            ),
            (None, Some(ground)) => self.hover(|style| style.bg(ground)),
            (None, None) => self,
        }
    }

    fn pointed_face(self, ground: Option<Hsla>, palette: &Palette) -> Self
    where
        Self: StatefulInteractiveElement,
    {
        match (palette.contrast, ground) {
            (Some(colors), _) => self
                .hover(|style| {
                    style
                        .bg(colors.highlight)
                        .border_color(colors.highlight)
                        .text_color(colors.highlight_text)
                })
                .child(words_with_their_ground()),
            (None, Some(ground)) => self.hover(|style| style.bg(ground)),
            (None, None) => self,
        }
    }

    fn pointed_button(self, ground: Option<Hsla>, palette: &Palette) -> Self
    where
        Self: StatefulInteractiveElement,
    {
        let face = self.pointed_face(ground, palette);
        match palette.contrast {
            Some(colors) => face.group(POINTED).child(
                framed(1., transparent_black())
                    .inset(px(2.))
                    .rounded(px(2.))
                    .group_hover(POINTED, |style| style.border_color(colors.highlight_text)),
            ),
            None => face,
        }
    }

    fn open_page(self, is_open: bool, palette: &Palette) -> Self {
        match (is_open, palette.contrast) {
            (false, _) => self,
            (true, Some(colors)) => self.child(framed(2., colors.highlight)),
            (true, None) => self.bg(palette.well),
        }
    }

    fn chosen_row(self, is_chosen: bool, palette: &Palette) -> Self {
        if !is_chosen {
            return self;
        }
        let row = self.bg(palette.raise).text_color(palette.ink);
        if palette.contrast.is_none() {
            return row;
        }
        row.child(
            div()
                .absolute()
                .inset_s(px(0.))
                .top(px(8.))
                .bottom(px(8.))
                .w(px(3.))
                .rounded(px(2.))
                .bg(palette.ink),
        )
    }

    fn band(self, palette: &Palette) -> Self {
        if palette.contrast.is_none() {
            return self.bg(palette.well);
        }
        let side = || {
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .w(px(1.))
                .bg(palette.rule)
        };
        // Numbers end at the right edge of their column in every language, so the lines stand a little
        // to the right of the edges, and no number touches one.
        self.relative()
            .child(side().left(px(6.)))
            .child(side().right(px(-6.)))
    }

    fn field(self, is_in_use: bool, palette: &Palette) -> Self
    where
        Self: StatefulInteractiveElement,
    {
        let field = self.bg(palette.layer).border_1();
        if is_in_use {
            // The border and 1 px around it.
            return field.border_color(palette.accent).shadow(vec![ring(
                palette.accent,
                1.,
                false,
            )]);
        }
        let field = field.border_color(palette.control_edge);
        match palette.contrast {
            Some(colors) => field.hover(|style| style.border_color(colors.highlight)),
            None => field,
        }
    }
}

/// What is only drawn, and may have no children.
pub(super) trait Drawn: Styled + Sized {
    /// A quiet column or bar: filled, and in a contrast theme an outline of 1 px.
    fn quiet(self, colour: Hsla, palette: &Palette) -> Self {
        if palette.contrast.is_some() {
            self.border_1().border_color(palette.cap())
        } else {
            self.bg(colour)
        }
    }

    /// The fill of a tube, or a column over time: in a contrast theme only its cap.
    fn capped(self, colour: Hsla, palette: &Palette) -> Self {
        if palette.contrast.is_some() {
            self.border_t(px(2.)).border_color(palette.cap())
        } else {
            self.bg(colour)
        }
    }

    /// The colour of an icon or of a word in something that can be pressed. In a contrast theme they
    /// have the colour of what is around them, which changes under the pointer.
    fn ink_inside(self, colour: Hsla, palette: &Palette) -> Self {
        if palette.contrast.is_some() {
            self
        } else {
            self.text_color(colour)
        }
    }

    /// What lies over the page, such as a menu. A contrast theme has no shadows.
    fn above_page(self, palette: &Palette) -> Self {
        if palette.contrast.is_some() {
            self
        } else {
            self.shadow_lg()
        }
    }

    /// The face of a button: the main one is filled, every other one has a border.
    fn face(self, is_main: bool, palette: &Palette) -> Self {
        if is_main {
            return self.bg(palette.accent_face).text_color(palette.on_accent);
        }
        let face = self.border_1();
        match palette.contrast {
            Some(colors) => face
                .bg(colors.button_face)
                .border_color(colors.button_text)
                .text_color(colors.button_text),
            None => face
                .border_color(palette.control_edge)
                .text_color(palette.ink),
        }
    }
}

impl<E: Styled> Drawn for E {}

/// An entry of a menu or of a list on `raise`: under the pointer, and pressed.
pub(super) fn entry(entry: Stateful<Div>, palette: &Palette) -> Stateful<Div> {
    let entry = entry.pointed_face(Some(palette.hover_raise), palette);
    if palette.contrast.is_some() {
        return entry;
    }
    let press = palette.press_raise;
    entry.active(move |style| style.bg(press))
}

/// The bar at the start of what is open, at half its height.
pub(super) fn bar(top: f32, colour: Hsla) -> Div {
    div()
        .absolute()
        .inset_s(px(0.))
        .top(px(top))
        .w(px(3.))
        .h(px(16.))
        .rounded(px(2.))
        .bg(colour)
}

/// The library takes the ground under the pointer when it paints, and the colour of the words from
/// the frame before. A pointer that moves changes both. What comes to a pointer that stands still,
/// such as a menu that opens there or a list that scrolls, would have its words in the colour for
/// another ground until something else draws. So if the two differ, one more frame is asked for, and
/// in that one they agree.
///
/// Inside a `deferred` element, what uses this must set a text colour of its own. The library restores
/// the inherited style there for `prepaint` only, so an inherited colour would never agree when it
/// paints, and in a contrast theme the window would ask for frames for ever.
fn words_with_their_ground() -> impl IntoElement {
    canvas(
        |_, window, _| window.text_style().color,
        |_, laid_out, window, _| {
            if window.text_style().color != laid_out {
                window.request_animation_frame();
            }
        },
    )
    .absolute()
    .inset_0()
}

/// A frame inside the edge of what contains it, that takes no room.
pub(super) fn framed(thick: f32, colour: Hsla) -> Div {
    div()
        .absolute()
        .inset_0()
        .rounded(px(4.))
        .border(px(thick))
        .border_color(colour)
}

/// What lies over a page while something in front of it waits for an answer. In a contrast theme it
/// is the colour of the window (`tokens.json`, `scrim`).
pub(super) fn scrim(shade: Hsla, palette: &Palette) -> Hsla {
    match palette.contrast {
        Some(colors) => colors.window.opacity(0.72),
        None => shade,
    }
}

/// The words that appear beside the pointer.
pub(super) fn tip(words: impl Into<SharedString>, window: &mut Window, cx: &mut App) -> AnyView {
    flat(Tooltip::new(words.into()), cx).build(window, cx)
}

/// Without its shadow in a contrast theme.
pub(super) fn flat(tip: Tooltip, cx: &App) -> Tooltip {
    if cx.theme().shadow {
        tip
    } else {
        tip.shadow(Vec::new())
    }
}

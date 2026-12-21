//! Left to right or right to left, as the texts read (`system.md` 13).
//!
//! The library follows [`LayoutDirection::global`]. Our own views ask [`is_rtl`], which every window
//! sets together with it in [`set`]: they are drawn on the thread of the window, and many of them have
//! no `App` at hand. Each test of a view runs on a thread of its own, so a test from right to left
//! changes no other.
//!
//! What mirrors: rows, padding and margins, places from the side, the corners and edges of a box, the
//! memory map. What does not: time in a chart (the newest second is at the right), the cores 1 to 8,
//! numbers with their unit, and numbers in a column, which stand at the right everywhere so that the
//! decimal points stand under each other.

use gpui_kit::{
    AbsoluteLength, AlignItems, App, DefiniteLength, Div, JustifyContent, Length, Styled,
    base::LayoutDirection, component,
};
use std::cell::Cell;

thread_local! {
    static RTL: Cell<bool> = const { Cell::new(false) };
}

/// Sets the direction for the library and for our views, and redraws the windows.
pub(crate) fn set(direction: LayoutDirection, cx: &mut App) {
    RTL.set(direction.is_rtl());
    direction.set_global(cx);
}

/// Whether the views run from right to left now.
pub(crate) fn is_rtl() -> bool {
    RTL.get()
}

/// A row whose first child stands at the start: at the left, or at the right from right to left.
/// Every row of our views is one, but in a time chart and the cores.
pub(crate) fn h_flex() -> Div {
    component::h_flex().reading()
}

/// The arrow that goes back: it points to the start.
pub(crate) fn back() -> component::IconName {
    if is_rtl() {
        component::IconName::ArrowRight
    } else {
        component::IconName::ArrowLeft
    }
}

/// Where a menu or a popup hangs from the point it opens at: its corner at the start.
pub(crate) fn anchor() -> gpui_kit::Anchor {
    if is_rtl() {
        gpui_kit::Anchor::TopRight
    } else {
        gpui_kit::Anchor::TopLeft
    }
}

macro_rules! side {
    ($(#[$doc:meta])* $name:ident, $start:ident, $end:ident, $length:ty) => {
        $(#[$doc])*
        fn $name(self, length: impl Into<$length> + Clone) -> Self {
            if is_rtl() {
                self.$end(length)
            } else {
                self.$start(length)
            }
        }
    };
}

/// Sides that follow the direction: `s` is the start, `e` the end.
pub(crate) trait Sides: Styled + Sized {
    side!(
        /// Padding at the start.
        ps,
        pl,
        pr,
        DefiniteLength
    );
    side!(
        /// Padding at the end.
        pe,
        pr,
        pl,
        DefiniteLength
    );
    side!(
        /// Margin at the start.
        ms,
        ml,
        mr,
        Length
    );
    side!(
        /// Place from the start of the positioned box around it.
        inset_s,
        left,
        right,
        Length
    );
    side!(
        /// Place from the end of the positioned box around it.
        inset_e,
        right,
        left,
        Length
    );
    side!(
        /// The corner at the top of the start.
        rounded_ts,
        rounded_tl,
        rounded_tr,
        AbsoluteLength
    );

    /// The edge at the start.
    fn border_s(mut self, width: impl Into<AbsoluteLength>) -> Self {
        let width = Some(width.into());
        let widths = &mut self.style().border_widths;
        if is_rtl() {
            widths.right = width;
        } else {
            widths.left = width;
        }
        self
    }

    /// The edge at the end.
    fn border_e(mut self, width: impl Into<AbsoluteLength>) -> Self {
        let width = Some(width.into());
        let widths = &mut self.style().border_widths;
        if is_rtl() {
            widths.left = width;
        } else {
            widths.right = width;
        }
        self
    }

    /// Text that begins at the start.
    fn text_start(self) -> Self {
        if is_rtl() {
            self.text_right()
        } else {
            self.text_left()
        }
    }

    /// The children of a row in the order of reading. After it, `justify_flex_end` packs them at the
    /// end; `justify_end` would stay at the right.
    fn reading(self) -> Self {
        if is_rtl() {
            self.flex_row_reverse()
        } else {
            self
        }
    }

    /// Packs the children of a row at its start, in either direction.
    fn justify_flex_start(mut self) -> Self {
        self.style().justify_content = Some(JustifyContent::FlexStart);
        self
    }

    /// Packs the children of a row at its end, in either direction.
    fn justify_flex_end(mut self) -> Self {
        self.style().justify_content = Some(JustifyContent::FlexEnd);
        self
    }

    /// The children of a column stand at its start. In a row, `items_start` is the top.
    fn items_s(mut self) -> Self {
        self.style().align_items = Some(if is_rtl() {
            AlignItems::FlexEnd
        } else {
            AlignItems::FlexStart
        });
        self
    }

    /// The children of a column stand at its end.
    fn items_e(mut self) -> Self {
        self.style().align_items = Some(if is_rtl() {
            AlignItems::FlexStart
        } else {
            AlignItems::FlexEnd
        });
        self
    }
}

impl<T: Styled> Sides for T {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_way_back_and_menus_follow_the_direction() {
        RTL.set(false);
        assert!(matches!(back(), component::IconName::ArrowLeft));
        assert_eq!(anchor(), gpui_kit::Anchor::TopLeft);
        RTL.set(true);
        assert!(matches!(back(), component::IconName::ArrowRight));
        assert_eq!(anchor(), gpui_kit::Anchor::TopRight);
        RTL.set(false);
    }
}

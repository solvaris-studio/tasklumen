//! The one thing to know at the first start (`system-surfaces.md` 2.6): a history is kept. It stands on
//! the page Now above the five readings, and goes once the user leaves that page. The question about new
//! versions joins it when Tasklumen can look for them.

use super::{
    MainView,
    heard::Heard as _,
    now_page::{height, plain, text},
    pages::button,
    settings::{COLUMN, row},
    stops::Stop as _,
    title_bar,
};
use crate::direction::Sides as _;
use crate::{
    settings::{self, Ask, FirstRun},
    theme::{Palette, Tokens, TypeRole},
};
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _, Role,
    StatefulInteractiveElement as _, Styled as _, Window, component::v_flex, px,
};
use tasklumen_core::model::Page;

/// Under the heading, and of the link at the end.
const HEADING: f32 = 2.;
const LINK: f32 = 36.;

/// Whether this window says it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Told {
    /// The settings were not read yet, or the user could not see the page Now.
    #[default]
    NotYet,
    Now,
    /// The page was left.
    Before,
}

impl MainView {
    /// Says it once the settings are read, if no start before this one did. Not in a window that
    /// nobody can see, such as a minimized one: that does not count as told.
    pub(super) fn look_for_first_run(&mut self) -> bool {
        let tells = self.told == Told::NotYet
            && self.page == Page::Now
            && self.is_visible
            && self.history.state().is_news;
        if tells {
            self.told = Told::Now;
            self.history.told();
        }
        tells
    }

    /// Nothing once the history is off: then there is nothing to know.
    pub(super) fn first_run(&self) -> Option<FirstRun> {
        let state = (self.told == Told::Now).then(|| self.history.state())?;
        state.keep.then(|| settings::first_run(&state, &self.texts))
    }

    /// How high the block is in a page of this width, without the distance above it.
    pub(super) fn first_run_height(block: &FirstRun, width: f32, window: &Window) -> f32 {
        let tokens = Tokens::get();
        let (body, small) = (tokens.role("body"), tokens.role("small"));
        let strong = TypeRole {
            weight: body.strong,
            ..body
        };
        let title = height(window, &plain(&block.title), strong, width.min(COLUMN));
        let button = title_bar::measure(window, &block.off, body).ceil() + 26.;
        let words = width.min(COLUMN) - 24. - button;
        let name = height(window, &plain(&block.history.name), body, words);
        let why = height(window, &plain(&block.history.text), small, words);
        let row = (20. + name + 2. + why).max(48.) + 1.;
        title + HEADING + row + LINK
    }

    pub(super) fn first_run_block(
        block: FirstRun,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let body = Tokens::get().role("body");
        let off = button("first-off", block.off, true, false, palette).on_click(cx.listener(
            |this, _, window, cx| {
                this.ask_about_history(Ask::TurnOff, window, cx);
            },
        ));
        v_flex()
            .id("first-run")
            .debug_selector(|| "first-run".to_owned())
            .role(Role::Group)
            .aria_label(block.title.clone())
            .flex_none()
            .w_full()
            .max_w(px(COLUMN))
            .items_s()
            .child(
                text(body)
                    .id("first-title")
                    .heads(block.title.clone())
                    .w_full()
                    .font_weight(body.strong)
                    .mb(px(HEADING))
                    .child(block.title),
            )
            .child(
                row(&block.history, true, off.into_any_element(), palette)
                    .border_b_1()
                    .border_color(palette.rule),
            )
            .child(
                text(body)
                    .id("first-settings")
                    .debug_selector(|| "first-settings".to_owned())
                    .role(Role::Link)
                    .aria_label(block.more.clone())
                    .h(px(LINK))
                    .pt(px(8.))
                    .cursor_pointer()
                    .text_color(palette.ink_2)
                    .hover(|style| style.text_color(palette.pointed_ink()).underline())
                    .stop(palette)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_page(Page::Settings, window, cx);
                    }))
                    .child(block.more),
            )
            .into_any_element()
    }
}

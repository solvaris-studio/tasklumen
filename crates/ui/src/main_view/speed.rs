//! The update speed of the window: what it shows at a slow one, F5, and the words in the title bar
//! while the numbers stand still. What a picture is and when the next one is taken stands in
//! [`crate::speed`].

use super::{
    MainView,
    look_back::Look,
    shapes::{Drawn as _, Shapes as _},
    stops::Stop as _,
};
use crate::direction::Sides as _;
use crate::{
    find::What,
    performance::Recent,
    speed::Held,
    theme::{Palette, Tokens},
};
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _, Role,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use std::sync::Arc;
use tasklumen_core::model::{Page, Snapshot, Speed};

impl MainView {
    /// What the window shows: the newest snapshot, or the picture that it keeps. Whoever needs the
    /// time of now asks the source.
    pub(super) fn latest(&self) -> Option<Arc<Snapshot>> {
        match &self.held {
            Some(held) => held.picture(),
            None => self.source.latest(),
        }
    }

    pub(super) fn recent(&self) -> &Recent {
        self.held.as_ref().map_or(&self.recent, Held::recent)
    }

    pub(super) fn speed(&self) -> Speed {
        if self.paused {
            Speed::Paused
        } else {
            self.speeds.speed()
        }
    }

    /// Follows the setting, which can also be read from its file after the window opened.
    pub(super) fn keep_speed(&mut self) {
        let speed = self.speed();
        // A recording needs every reading, also behind a picture that stands still.
        let told = match speed {
            Speed::Low | Speed::Paused if self.minute.runs() => Speed::Normal,
            speed => speed,
        };
        if self.told_speed != Some(told) {
            self.told_speed = Some(told);
            self.source.set_update_speed(told);
        }
        match speed {
            Speed::High | Speed::Normal => self.held = None,
            Speed::Low | Speed::Paused => {
                if self.held.is_none() {
                    self.held = Some(Held::new(self.source.latest(), self.recent.clone()));
                }
            }
        }
    }

    /// The source has news. Returns whether the window shows something else now.
    pub(super) fn take_news(&mut self) -> bool {
        let newest = self.source.latest();
        let mut records = false;
        if let Some(newest) = &newest {
            self.recent.push(newest);
            records = self.minute.news(newest);
        }
        if records && !self.minute.runs() {
            // The minute is over.
            self.follow_minute();
        }
        self.keep_speed();
        let speed = self.speed();
        let changed = match (&mut self.held, &newest) {
            (Some(held), Some(newest)) => held.news(speed, newest, &self.recent),
            _ => true,
        };
        self.follow_asked();
        // The title bar counts its seconds also while the rest stands still.
        changed || records
    }

    /// These pages show nothing but the snapshot. The others also have answers and settings, which
    /// come without a new picture.
    pub(super) fn shows_only_numbers(&self) -> bool {
        matches!(
            self.page,
            Page::Now
                | Page::Processes
                | Page::Performance(_)
                | Page::Users
                | Page::Details
                | Page::Services
        )
    }

    /// A page opened. If the picture lacks something that it needs, the next one is taken.
    pub(super) fn held_needs_a_page(&mut self) {
        let now = self.source.latest().map(|newest| newest.at);
        if let Some(held) = &mut self.held {
            held.page_opened(now);
        }
    }

    /// Measures now, and shows it also while the numbers stand still.
    pub(super) fn ask_for_numbers(&mut self) {
        let now = self.source.latest().map(|newest| newest.at);
        if let Some(held) = &mut self.held {
            held.ask(now);
        }
        self.source.measure_now();
    }

    /// The user did something that the next numbers show, such as ending a task. A window that keeps
    /// its picture takes them now.
    pub(super) fn show_what_follows(&mut self) {
        if self.held.is_some() {
            self.ask_for_numbers();
        }
    }

    /// F5. Pages that show an answer instead of a measurement ask again.
    pub(super) fn measure_now(
        &mut self,
        _: &crate::Measure,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.ask_for_numbers();
        match self.page {
            Page::Startup => self.ask_startup(),
            Page::AppHistory => {
                self.app_history.wanted = true;
                self.ask_app_history(cx);
            }
            Page::LookBack => {
                self.look_back.wanted = true;
                self.ask_look(Look::Back, cx);
            }
            Page::Now => {
                self.now_hour.wanted = true;
                self.ask_look(Look::Hour, cx);
            }
            Page::Ports => {
                // A search that goes on is left alone. Another computer is asked only after a new
                // yes.
                if let What::Path(search) = &self.find.what
                    && search.id.is_none()
                {
                    let path = search.path.clone();
                    self.find(&path, false, window, cx);
                }
            }
            _ => {}
        }
        cx.notify();
    }

    /// A choice in Settings or in the palette. "Paused" is not kept: the next window goes on.
    pub(super) fn choose_speed(&mut self, speed: Speed, cx: &mut Context<Self>) {
        self.paused = speed == Speed::Paused;
        if !self.paused {
            self.speeds.set_speed(speed);
        }
        self.keep_speed();
        if !self.paused {
            self.ask_for_numbers();
        }
        cx.notify();
    }

    /// "Go on": the speed from before the pause.
    pub(super) fn go_on(&mut self, cx: &mut Context<Self>) {
        self.choose_speed(self.speeds.speed(), cx);
    }

    /// Since when the numbers stand still, and "Go on", in the title bar. With its width.
    pub(super) fn paused_chip(
        &self,
        room: f32,
        palette: &Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<(AnyElement, f32)> {
        const PADDING: f32 = 10.;
        const GAP: f32 = 8.;
        if !self.paused {
            return None;
        }
        let body = Tokens::get().role("body");
        let go_on = self.texts.text("speed-go-on", &[])?;
        let strong = crate::theme::TypeRole {
            weight: body.strong,
            ..body
        };
        let rest =
            super::title_bar::measure(window, &go_on, strong).ceil() + GAP + 2. * PADDING + 2.;
        let picture = self.latest();
        let words = crate::speed::paused(picture.as_deref(), (self.utc_offset)(), &self.texts);
        let width = |words: &String| super::title_bar::measure(window, words, body).ceil() + rest;
        let short = words.last()?.clone();
        // The short words are shown also where there is hardly room: without them a window that
        // stands still would say nothing.
        let words = words.into_iter().find(|words| width(words) <= room);
        let words = words.unwrap_or(short);
        let width = width(&words);
        let chip = div()
            .id("speed-go-on")
            .debug_selector(|| "speed-go-on".into())
            .role(Role::Button)
            .aria_label(go_on.clone())
            .aria_description(words.clone())
            .flex()
            .reading()
            .items_center()
            .flex_none()
            .h(px(32.))
            .px(px(PADDING))
            .gap(px(GAP))
            .rounded(px(4.))
            .border_1()
            .border_color(palette.control_edge)
            .cursor_pointer()
            .font_family(body.family)
            .text_size(body.size)
            .text_color(palette.ink_2)
            .pointed_face(Some(palette.well), palette)
            .child(words)
            .child(
                div()
                    .font_weight(body.strong)
                    .ink_inside(palette.ink, palette)
                    .child(go_on),
            )
            .stop(palette)
            .tab_index(1)
            .on_click(cx.listener(|this, _, _, cx| this.go_on(cx)));
        Some((chip.into_any_element(), width))
    }
}

//! "Record one minute" in the window: how it begins and ends, and its words in the title bar, where
//! every page shows them. What is recorded stands in [`crate::minute`].

use super::{
    MainView,
    grid::Reads as _,
    no_dialog,
    shapes::{self, Shapes as _},
    stops::Stop as _,
};
use crate::direction::Sides as _;
use crate::{
    minute::{self, Stage},
    theme::{Palette, Tokens, TypeRole},
};
use gpui_kit::{
    AnyElement, AppContext as _, Context, InteractiveElement as _, IntoElement as _,
    ParentElement as _, Role, StatefulInteractiveElement as _, Styled as _, Window,
    component::{Icon, IconName, Sizable as _},
    div, px,
};
use std::path::Path;

impl MainView {
    /// The button on Now, in the small window at the tray or in the palette. After the minute, the
    /// same button saves it.
    pub(super) fn record_minute(&mut self, cx: &mut Context<Self>) {
        if self.minute.can_begin() {
            self.minute.begin();
            self.follow_minute();
            cx.notify();
        } else {
            self.save_minute(cx);
        }
    }

    fn stop_minute(&mut self, cx: &mut Context<Self>) {
        self.minute.stop();
        self.follow_minute();
        cx.notify();
    }

    /// While it runs, everything is read that a rule looks at, and at the usual speed.
    pub(super) fn follow_minute(&mut self) {
        self.keep_speed();
        self.demand();
    }

    /// Windows asks where, then the file is made and written on another thread.
    fn save_minute(&mut self, cx: &mut Context<Self>) {
        let Some(taken) = self.minute.save() else {
            return;
        };
        cx.notify();
        let chosen = cx.prompt_for_new_path(Path::new(""), Some(minute::FILE));
        let (statics, save) = (self.source.statics(), self.save_file);
        let texts = self.texts.clone();
        cx.spawn(async move |this, cx| {
            let stage = match chosen.await {
                Ok(Ok(Some(path))) => {
                    cx.background_spawn(async move { minute::write(&path, &statics, &taken, save) })
                        .await
                }
                Ok(Err(error)) => Stage::Failed(no_dialog(&error, &texts)),
                _ => Stage::Ready,
            };
            let _ = this.update(cx, |this, cx| {
                this.minute.saved(stage);
                cx.notify();
            });
        })
        .detach();
    }

    /// How the recording goes, with what can be done about it, in the title bar. With its width.
    pub(super) fn minute_chip(
        &self,
        room: f32,
        palette: &Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<(AnyElement, f32)> {
        const PADDING: f32 = 10.;
        const GAP: f32 = 8.;
        const CLOSE: f32 = 24.;
        let body = Tokens::get().role("body");
        let strong = TypeRole {
            weight: body.strong,
            ..body
        };
        let text = |id: &str| self.texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
        let stage = self.minute.stage();
        let press = match stage {
            Stage::Runs => Some(text("minute-stop")),
            Stage::Ready | Stage::Failed(_) => Some(text("minute-save")),
            Stage::Idle | Stage::Saving | Stage::Saved(_) => None,
        };
        let close = match stage {
            Stage::Ready | Stage::Failed(_) => Some(text("minute-discard")),
            Stage::Saved(_) => Some(text("minute-close")),
            Stage::Idle | Stage::Runs | Stage::Saving => None,
        };
        let wide = |words: &str, role| super::title_bar::measure(window, words, role).ceil();
        let rest = 2. * PADDING
            + 2.
            + press.as_ref().map_or(0., |word| GAP + wide(word, strong))
            + close.as_ref().map_or(0., |_| GAP + CLOSE);
        let words = self.minute.words(&self.texts);
        let short = words.last()?.clone();
        let words = words.into_iter().find(|one| wide(one, body) + rest <= room);
        let words = words.unwrap_or(short);
        let width = wide(&words, body) + rest;

        let runs = self.minute.runs();
        let press = press.map(|word| {
            div()
                .id("minute-press")
                .debug_selector(|| "minute-press".into())
                .role(Role::Button)
                .aria_label(word.clone())
                .aria_description(words.clone())
                .cursor_pointer()
                .rounded(px(4.))
                .font_weight(body.strong)
                .text_color(palette.ink)
                .pointed_face(Some(palette.well), palette)
                .child(word)
                .stop(palette)
                .tab_index(1)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if runs {
                        this.stop_minute(cx);
                    } else {
                        this.save_minute(cx);
                    }
                }))
        });
        let close = close.map(|word| {
            div()
                .id("minute-close")
                .debug_selector(|| "minute-close".into())
                .role(Role::Button)
                .aria_label(word.clone())
                .flex()
                .reading()
                .items_center()
                .justify_center()
                .size(px(CLOSE))
                .rounded(px(4.))
                .cursor_pointer()
                .pointed_face(Some(palette.well), palette)
                .tooltip(move |window, cx| shapes::tip(word.clone(), window, cx))
                .child(Icon::new(IconName::Close).small())
                .stop(palette)
                .tab_index(1)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.minute.close();
                    cx.notify();
                }))
        });
        let chip = div()
            .id("minute")
            .debug_selector(|| "minute".into())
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
            .font_family(body.family)
            .text_size(body.size)
            .text_color(palette.ink_2)
            .child(
                div()
                    .id("minute-words")
                    .a11y_words(words.clone())
                    .child(words),
            )
            .children(press)
            .children(close);
        Some((chip.into_any_element(), width))
    }
}

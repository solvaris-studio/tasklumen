//! What the service of Tasklumen does for an administrator (`service.md` 6, 7): Start, Stop and
//! Restart on Services and the switches of apps of every user on Startup apps. Here are the questions
//! before, and the shield in the title bar while an administrator has approved.

use super::{
    MainView,
    pages::button,
    shapes::{self, Drawn as _, Shapes as _},
    stops::Stop as _,
};
use crate::direction::{Sides as _, h_flex};
use crate::{
    admin::{self, Ask, Outcome, Work},
    theme::{Palette, Tokens, TypeRole},
};
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _, Role,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

/// The shield of the font that draws the caption buttons.
const SHIELD: &str = "\u{EA18}";

impl MainView {
    /// Something that needs an administrator: a command for a service, or the switch of an app of
    /// every user. The first time in a run, a question says what the question of Windows is for.
    pub(super) fn press_admin(&mut self, ask: Ask, window: &mut Window, cx: &mut Context<Self>) {
        if !admin::is_free(&self.admin_now) {
            return;
        }
        if self.admin_now.grant.is_live() {
            self.admin.ask(ask);
            self.admin_now = self.admin.now();
        } else {
            self.drop_questions();
            self.admin_explain = Some(ask);
            window.focus(&self.question_focus, cx);
        }
        cx.notify();
    }

    /// The answer to the question before the question of Windows.
    pub(super) fn explained(&mut self, go: bool, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(ask) = self.admin_explain.take()
            && go
        {
            self.admin.ask(ask);
            self.admin_now = self.admin.now();
        }
        window.focus(self.after_question(), cx);
        cx.notify();
    }

    /// The answer to the plan.
    pub(super) fn answer_plan(&mut self, go: bool, window: &mut Window, cx: &mut Context<Self>) {
        if go {
            self.admin.commit();
        } else {
            self.admin.cancel();
        }
        self.admin_now = self.admin.now();
        window.focus(self.after_question(), cx);
        cx.notify();
    }

    /// The control has news.
    pub(super) fn take_admin(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = self.admin.now();
        if now == self.admin_now {
            return;
        }
        let is_plan = |work: &Work| matches!(work, Work::Plan { .. });
        let (came, went) = (is_plan(&now.work), is_plan(&self.admin_now.work));
        // An app of every user that the service has switched: its switch follows.
        if now.work != self.admin_now.work
            && let Work::Done {
                ask: Ask::Startup { key, on, .. },
                results,
            } = &now.work
            && results
                .iter()
                .all(|(_, outcome)| matches!(outcome, Outcome::Done | Outcome::AlreadyGone))
        {
            self.startup.has_switched(key.clone(), *on);
        }
        self.startup.admin = now.missing;
        self.admin_now = now;
        if came && !went {
            // Enter and Esc answer it, and nothing that waits under it.
            self.drop_questions();
            window.focus(&self.question_focus, cx);
        } else if went && !came && self.question_focus.is_focused(window) {
            window.focus(self.after_question(), cx);
        }
        cx.notify();
    }

    /// A page that needs the service asks once, after its first frame, whether this copy can use it.
    pub(super) fn look_for_admin(&self, window: &mut Window) {
        if !self.admin_looked.replace(true) {
            let admin = self.admin.clone();
            window.on_next_frame(move |_, _| admin.look());
        }
    }

    pub(super) fn give_up_admin(&mut self, cx: &mut Context<Self>) {
        self.admin.give_up();
        self.admin_now = self.admin.now();
        cx.notify();
    }

    /// One of the two questions is open.
    pub(super) fn admin_asks(&self) -> bool {
        self.admin_explain.is_some() || matches!(self.admin_now.work, Work::Plan { .. })
    }

    /// Enter in one of the two questions: its main button. Before the question of Windows that
    /// goes on, before the service acts it is "Cancel".
    pub(super) fn confirm_admin(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.admin_explain.is_some() {
            self.explained(true, window, cx);
        } else if matches!(self.admin_now.work, Work::Plan { .. }) {
            self.answer_plan(false, window, cx);
        } else {
            return false;
        }
        true
    }

    /// Esc in one of the two questions.
    pub(super) fn cancel_admin(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.admin_explain.is_some() {
            self.explained(false, window, cx);
        } else if matches!(self.admin_now.work, Work::Plan { .. }) {
            self.answer_plan(false, window, cx);
        } else {
            return false;
        }
        true
    }

    pub(super) fn admin_question(
        &self,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let word = |id: &str| self.texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
        // The buttons of a question are 36 high (`system-pages.md` 2.9).
        if self.admin_explain.is_some() {
            let question = admin::explain(self.admin_explain.as_ref()?, &self.texts);
            let go = button("admin-explain-go", question.go, true, true, palette)
                .h(px(36.))
                .on_click(cx.listener(|this, _, window, cx| this.explained(true, window, cx)));
            let cancel = button(
                "admin-explain-cancel",
                word("end-cancel"),
                true,
                false,
                palette,
            )
            .h(px(36.))
            .on_click(cx.listener(|this, _, window, cx| this.explained(false, window, cx)));
            let buttons = h_flex().gap(px(8.)).pt(px(24.)).child(go).child(cancel);
            return Some(self.question_card(question.title, question.text, buttons, palette, cx));
        }
        let question = admin::question(&self.admin_now.work, &self.texts)?;
        // "Cancel" comes first and is the main button, so that Enter changes nothing.
        let cancel = button("admin-cancel", word("end-cancel"), true, true, palette)
            .h(px(36.))
            .on_click(cx.listener(|this, _, window, cx| this.answer_plan(false, window, cx)));
        let go = button("admin-go", question.go, true, false, palette)
            .h(px(36.))
            .on_click(cx.listener(|this, _, window, cx| this.answer_plan(true, window, cx)));
        let buttons = h_flex().gap(px(8.)).pt(px(24.)).child(cancel).child(go);
        Some(self.question_card(question.title, question.text, buttons, palette, cx))
    }

    /// The shield in the title bar while an administrator has approved, with "Give up". It cannot be
    /// turned off (`service.md` 6.3), so where there is little room only the word "Administrator"
    /// goes.
    pub(super) fn admin_chip(
        &self,
        room: f32,
        palette: &Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<(AnyElement, f32)> {
        const PADDING: f32 = 10.;
        const GAP: f32 = 8.;
        const GLYPH: f32 = 16.;
        if !self.admin_now.grant.is_live() {
            return None;
        }
        let word = |id: &str| self.texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
        let body = Tokens::get().role("body");
        let strong = TypeRole {
            weight: body.strong,
            ..body
        };
        let (shield, give_up) = (word("admin-shield"), word("admin-give-up"));
        let measure = super::title_bar::measure;
        let short = GLYPH + GAP + measure(window, &give_up, strong).ceil() + 2. * PADDING + 2.;
        let long = short + measure(window, &shield, body).ceil() + GAP;
        let (shield, width) = if long <= room {
            (Some(shield), long)
        } else {
            (None, short)
        };
        let tip = word("admin-shield-tip");
        let chip = div()
            .id("admin-give-up")
            .debug_selector(|| "admin-give-up".into())
            .role(Role::Button)
            .aria_label(give_up.clone())
            .aria_description(tip.clone())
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
            .child(
                div()
                    .w(px(GLYPH))
                    .flex_none()
                    .font_family(super::title_bar::GLYPHS)
                    .ink_inside(palette.ink, palette)
                    .child(SHIELD),
            )
            .children(shield)
            .child(
                div()
                    .font_weight(body.strong)
                    .ink_inside(palette.ink, palette)
                    .child(give_up),
            )
            .tooltip(move |window, cx| shapes::tip(tip.clone(), window, cx))
            .stop(palette)
            .tab_index(1)
            .on_click(cx.listener(|this, _, _, cx| this.give_up_admin(cx)));
        Some((chip.into_any_element(), width))
    }
}

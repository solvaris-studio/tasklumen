//! The group Crash reports on Settings, and the question after a crash. The question lies over every
//! page, because it comes at the start.

use super::{
    MainView,
    grid::Reads as _,
    pages::button,
    settings::{group, row_as, segment, segments, words},
};
use crate::{
    crash_reports,
    direction::h_flex,
    theme::{Palette, Tokens},
};
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _, Role,
    StatefulInteractiveElement as _, Styled as _, Window, component::v_flex, px,
};

impl MainView {
    /// Its name, and what happens after a crash. In grey while this version knows no server.
    pub(super) fn crash_reports_group(
        &self,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let shown = crash_reports::group(&self.crash_reports.now(), &self.texts);
        let usable = shown.usable;
        // "Always" sends without a question, so each is pressed and the arrows do not choose here.
        let choices = segments(palette)
            .id("settings-crashes")
            .role(Role::RadioGroup)
            .aria_label(shown.row.name.clone())
            .aria_description(shown.row.text.clone())
            .aria_size_of_set(shown.choices.len());
        let faces = shown.choices.into_iter().enumerate();
        let choices = choices.children(faces.map(|(at, (choice, name, chosen))| {
            let face = segment(("settings-crashes", at), name, chosen, usable, palette);
            if usable && !chosen {
                face.on_click(cx.listener(move |this, _, _, cx| {
                    this.crash_reports.choose(choice);
                    cx.notify();
                }))
            } else {
                face
            }
        }));
        let choices = choices.into_any_element();
        let row = row_as("settings-crashes-row", &shown.row, true, choices, palette);
        let rows = [row.into_any_element()];
        group("settings-crash-reports", shown.title, false, rows)
    }

    /// Opens the question once real data is on the screen and nothing else is open, and closes it
    /// when there is nothing to ask any more.
    pub(super) fn keep_crash_question(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wanted = self.crash_reports.now().question.is_some();
        if self.crash_ask && !wanted {
            self.crash_ask = false;
            // A question on top of it keeps the keyboard, also if that is on one of its buttons.
            if !self.asks() {
                window.focus(self.rest(), cx);
            }
        } else if wanted
            && self.settled.is_none()
            && !self.asks()
            && self.menu.is_none()
            && self.palette.is_none()
        {
            self.crash_ask = true;
            window.focus(&self.question_focus, cx);
        }
    }

    /// Closes it. `send`: the report goes to the server; otherwise it is deleted.
    pub(super) fn answer_crash(&mut self, send: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.crash_ask) {
            return;
        }
        self.crash_reports.answer(send);
        window.focus(self.rest(), cx);
        cx.notify();
    }

    /// With the whole report in it. "Do not send" comes first and is the main button, so that Enter
    /// and Esc send nothing.
    pub(super) fn crash_question(
        &self,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let question = crash_reports::question(&self.crash_reports.now(), &self.texts)
            .filter(|_| self.crash_ask)?;
        let small = Tokens::get().role("small");
        let report = words(small)
            .id("crash-report")
            .debug_selector(|| "crash-report".into())
            .mt(px(16.))
            .p(px(12.))
            .w_full()
            .rounded(px(4.))
            .border_1()
            .border_color(palette.rule)
            .bg(palette.well)
            .a11y_words(question.report.clone())
            .child(question.report);
        let delete = button("crash-delete", question.delete, true, true, palette)
            .h(px(36.))
            .on_click(cx.listener(|this, _, window, cx| this.answer_crash(false, window, cx)));
        let send = button("crash-send", question.send, true, false, palette)
            .h(px(36.))
            .on_click(cx.listener(|this, _, window, cx| this.answer_crash(true, window, cx)));
        let buttons = h_flex().gap(px(8.)).pt(px(24.)).child(delete).child(send);
        let below = v_flex().w_full().child(report).child(buttons);
        Some(self.question_card(question.title, question.text, below, palette, cx))
    }
}

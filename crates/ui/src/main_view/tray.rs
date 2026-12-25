//! The question at the first close: "Keep Tasklumen in the tray?" (`contracts.md` 12.6).

use super::{MainView, pages::button};
use crate::direction::h_flex;
use crate::theme::Palette;
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, px,
};

impl MainView {
    /// The user closes the window and was never asked. The app calls it instead of closing.
    pub fn ask_to_stay(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Whatever else was asked is not answered, so nothing of it happens.
        self.question = None;
        self.history_ask = None;
        self.stay_ask = true;
        window.focus(&self.question_focus, cx);
        cx.notify();
    }

    /// `None`: the window stays open, and the next close asks again.
    pub(super) fn answer_stay(
        &mut self,
        stay: Option<bool>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.stay_ask = false;
        if let Some(stay) = stay {
            self.tray.set_stay(stay);
            window.remove_window();
        } else {
            // The question about a crash can still be open under this one.
            window.focus(self.after_question(), cx);
            cx.notify();
        }
    }

    pub(super) fn stay_question(
        &self,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.stay_ask {
            return None;
        }
        let question = crate::tray::question(self.tray.state(), &self.texts);
        let answer = |id: &'static str, name: String, stay: bool, cx: &mut Context<Self>| {
            button(id, name, true, stay, palette)
                .debug_selector(move || id.into())
                .h(px(36.))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.answer_stay(Some(stay), window, cx);
                }))
        };
        let stay = answer("stay-keep", question.stay, true, cx);
        let quit = answer("stay-quit", question.quit, false, cx);
        let buttons = h_flex().gap(px(8.)).pt(px(24.)).child(stay).child(quit);
        Some(self.question_card(question.title, question.text, buttons, palette, cx))
    }
}

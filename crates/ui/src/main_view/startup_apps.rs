//! The page Startup apps (`system-pages.md` 2.2): a title, the head, then the apps that start with
//! Windows and those that do not, each with its switch. The switch of an entry of the user works at
//! once, without a question: it can be turned back. An app of every user needs an administrator, so
//! the service of Tasklumen switches it (`service.md` 7.1).

use super::{
    MainView,
    pages::M,
    settings::{locked_switch, switch},
    shapes::{self, Shapes as _},
    stops::frame,
};
use crate::direction::{Sides as _, h_flex};
use crate::{
    admin::{self, Ask},
    details::Cell,
    startup_apps::{self, Page as Shown, Row},
    theme::{Palette, Tokens, TypeRole},
};
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, component::v_flex, div,
    prelude::FluentBuilder as _, px,
};
use std::sync::Arc;
use tasklumen_core::model::{Consumer, Query, Refused};
use tasklumen_i18n::Value;

const R: f32 = 40.;
const ROW: f32 = 32.;
/// The columns after the name at 1120 (`system-pages.md` 2.2).
const IMPACT: f32 = 116.;
const PUBLISHER: f32 = 180.;
const STARTS: f32 = 116.;
/// The name keeps at least this much.
const NAME: f32 = 246.;

fn words(role: TypeRole) -> gpui_kit::Div {
    div()
        .font_family(role.family)
        .font_weight(role.weight)
        .text_size(role.size)
        .line_height(role.line)
}

/// A cell of words, cut with "…"; a dash has its reason as tooltip.
pub(super) fn cell(
    id: (&'static str, usize),
    cell: &Cell,
    width: f32,
    body: TypeRole,
    palette: &Palette,
) -> AnyElement {
    let face = words(body)
        .id(id)
        .w(px(width))
        .flex_none()
        .ps(px(16.))
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_color(if cell.why.is_some() {
            palette.ink_2
        } else {
            palette.ink
        })
        .child(cell.text.clone());
    match &cell.why {
        Some(why) => {
            let why = why.clone();
            face.tooltip(move |window, cx| shapes::tip(why.clone(), window, cx))
                .into_any_element()
        }
        None => face.into_any_element(),
    }
}

impl MainView {
    /// Asks for the list again. What was there stays until the answer comes.
    pub(super) fn ask_startup(&mut self) {
        if let Some(id) = self.startup.id.take() {
            self.source.cancel(id);
        }
        self.startup.settle();
        self.startup.id = Some(self.source.request(Consumer::Window, Query::StartupItems));
    }

    /// Keeps the answers that came. Called whenever the source has news.
    pub(super) fn take_answers(&mut self) {
        if let Some(id) = self.startup.id
            && let Some(answer) = self.source.take(id)
        {
            self.startup.take(answer);
        }
    }

    /// Switches whether Windows starts this entry, if it can be switched here. An app of every user
    /// goes to the service of Tasklumen.
    fn turn_startup(&mut self, key: Arc<str>, window: &mut Window, cx: &mut Context<Self>) {
        let Some((item, on)) = self.startup.turn(&key) else {
            // The keyboard does not see the tooltip of the switch.
            self.startup.note = self.startup.why_locked(&key, &self.texts);
            cx.notify();
            return;
        };
        if admin::by_service(item.source) {
            let ask = Ask::Startup {
                key: key.clone(),
                name: item.name.to_string(),
                source: item.source,
                entry: item.entry.clone(),
                on,
            };
            self.startup.note = None;
            self.press_admin(ask, window, cx);
            return;
        }
        match self.actions.switch_startup(item.source, &item.entry, on) {
            Ok(()) => self.startup.has_switched(key, on),
            Err(why) => {
                let app = Value::Text(self.texts.name(&item.name).into_owned());
                let text = match why {
                    Refused::NotFound => "startup-gone",
                    _ => "startup-refused",
                };
                self.startup.note = self.texts.text(text, &[("app", app)]);
            }
        }
        cx.notify();
    }

    pub(super) fn startup_page(
        &self,
        palette: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tokens = Tokens::get();
        let (title, small, body, value) = (
            tokens.role("title"),
            tokens.role("small"),
            tokens.role("body"),
            tokens.role("value"),
        );
        let word = |id: &str| self.texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
        // The apps of every user need the service of Tasklumen: can this copy ask it?
        self.look_for_admin(window);
        let page = v_flex()
            .relative()
            .size_full()
            .items_s()
            .key_context(super::SWITCHES)
            .track_focus(&self.table_focus)
            .on_action(cx.listener(|this, _: &crate::Switch, window, cx| {
                if let Some(key) = this.startup.selected.clone() {
                    this.turn_startup(key, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &crate::Up, _, cx| this.step_startup(-1, cx)))
            .on_action(cx.listener(|this, _: &crate::Down, _, cx| this.step_startup(1, cx)))
            .on_action(cx.listener(|this, _: &crate::First, _, cx| {
                this.step_startup(isize::MIN / 2, cx);
            }))
            .on_action(cx.listener(|this, _: &crate::Last, _, cx| {
                this.step_startup(isize::MAX / 2, cx);
            }));
        let heading = |text: String| {
            words(title)
                .w_full()
                .ps(px(M))
                .pe(px(R))
                .pt(px(24.))
                .pb(px(24.))
                .child(text)
        };
        let (heading_text, count, groups) = match startup_apps::page(&self.startup, &self.texts) {
            Shown::Reading(text) | Shown::Failed(text) | Shown::Nothing(text) => {
                return page.child(heading(text)).into_any_element();
            }
            Shown::Table {
                title,
                count,
                groups,
            } => (title, count, groups),
        };

        let room = f32::from(window.viewport_size().width)
            - super::pages::list_width(window)
            - M
            - R
            - NAME
            - STARTS;
        // Slows the start goes first, then the publisher.
        let publisher = room >= PUBLISHER;
        let impact = room >= PUBLISHER + IMPACT;
        let head = |label: String, width: f32| {
            words(small)
                .w(px(width))
                .flex_none()
                .ps(px(16.))
                .text_color(palette.ink_2)
                .child(label)
        };
        let heads = h_flex()
            .w_full()
            .h(px(56.))
            .ps(px(M))
            .pe(px(R))
            .items_start()
            .pt(px(8.))
            .border_b_1()
            .border_color(palette.rule_strong)
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(
                        words(small)
                            .text_color(palette.ink_2)
                            .child(word("startup-name")),
                    )
                    .child(words(value).text_color(palette.ink_2).child(count)),
            )
            .when(impact, |row| {
                row.child(head(word("startup-impact"), IMPACT))
            })
            .when(publisher, |row| {
                row.child(head(word("startup-publisher"), PUBLISHER))
            })
            .child(head(word("startup-starts"), STARTS));

        let mut rows: Vec<AnyElement> = Vec::new();
        let mut at = 0;
        for group in &groups {
            rows.push(
                h_flex()
                    .w_full()
                    .flex_none()
                    .h(px(48.))
                    .pt(px(12.))
                    .ps(px(M))
                    .pe(px(R))
                    .gap(px(8.))
                    .child(
                        words(body)
                            .font_weight(body.strong)
                            .child(group.title.clone()),
                    )
                    .child(
                        words(small)
                            .text_color(palette.ink_2)
                            .child(group.rows.len().to_string()),
                    )
                    .into_any_element(),
            );
            for row in &group.rows {
                rows.push(self.startup_row(at, row, impact, publisher, palette, cx));
                at += 1;
            }
        }

        // In the room below the title: the rows stay where they are, also under a second click.
        let note = admin::note(&self.admin_now, admin::Kind::Startup, &self.texts);
        let note = self.startup.note.clone().or(note).map(|note| {
            words(small)
                .absolute()
                .inset_s(px(M))
                .inset_e(px(R))
                .bottom(px(2.))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_color(palette.ink_2)
                .child(note)
        });
        page.child(heading(heading_text).relative().children(note))
            .child(heads)
            .child(
                v_flex()
                    .id("startup")
                    .w_full()
                    .flex_1()
                    .overflow_y_scroll()
                    .track_scroll(&self.page_scroll)
                    .children(rows),
            )
            .into_any_element()
    }

    fn startup_row(
        &self,
        at: usize,
        row: &Row,
        impact: bool,
        publisher: bool,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colours = palette.chosen(row.selected);
        let palette = &*colours;
        let tokens = Tokens::get();
        let (body, small) = (tokens.role("body"), tokens.role("small"));
        let word = |id: &str| self.texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
        let key = row.key.clone();
        let off = row.on == Some(false);
        let on = row.on == Some(true);
        let track = if row.locked.is_none() {
            switch(on, palette)
        } else if palette.contrast.is_some() {
            locked_switch(on, palette)
        } else {
            // It shows the state, and the tooltip says why it cannot be used.
            h_flex()
                .w(px(40.))
                .h(px(20.))
                .flex_none()
                .rounded(px(10.))
                .px(px(4.))
                .when(on, |track| track.justify_flex_end().bg(palette.ink_off))
                .when(!on, |track| {
                    track
                        .justify_flex_start()
                        .border_1()
                        .border_color(palette.ink_off)
                })
                .child(div().size(px(12.)).rounded(px(6.)).bg(if on {
                    palette.layer
                } else {
                    palette.ink_off
                }))
        };
        let face = h_flex()
            .id(("startup-switch", at))
            .debug_selector(|| format!("startup-switch-{}", row.name))
            .w(px(STARTS))
            .flex_none()
            .ps(px(16.))
            .gap(px(10.))
            .child(track)
            .child(words(body).text_color(palette.ink_2).child(match row.on {
                Some(true) => word("startup-is-on"),
                Some(false) => word("startup-is-off"),
                None => crate::now::MISSING.to_owned(),
            }));
        let switch = match row.locked.clone() {
            Some(why) => face.tooltip(move |window, cx| shapes::tip(why.clone(), window, cx)),
            None => {
                let key = key.clone();
                // The click also reaches the row, which becomes the selected one.
                face.on_click(cx.listener(move |this, _, window, cx| {
                    this.turn_startup(key.clone(), window, cx);
                }))
            }
        };
        h_flex()
            .id(("startup-row", at))
            .w_full()
            .flex_none()
            .h(px(ROW))
            .ps(px(M))
            .pe(px(R))
            .cursor_pointer()
            .relative()
            .chosen_row(row.selected, palette)
            .pointed(Some(palette.hover), palette)
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(10.))
                    .child(
                        words(body)
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_color(if off { palette.ink_2 } else { palette.ink })
                            .child(row.name.clone()),
                    )
                    .children(row.kind.clone().map(|kind| {
                        words(small)
                            .flex_none()
                            .text_color(palette.ink_2)
                            .child(kind)
                    })),
            )
            .when(impact, |line| {
                line.child(cell(("impact", at), &row.impact, IMPACT, body, palette))
            })
            .when(publisher, |line| {
                line.child(cell(
                    ("publisher", at),
                    &row.publisher,
                    PUBLISHER,
                    body,
                    palette,
                ))
            })
            .child(switch)
            .on_click(cx.listener(move |this, _, window, cx| {
                window.focus(&this.table_focus, cx);
                this.startup.selected = Some(key.clone());
                cx.notify();
            }))
            .children(row.selected.then(|| frame(&self.table_focus, palette)))
            .into_any_element()
    }

    fn step_startup(&mut self, by: isize, cx: &mut Context<Self>) {
        let keys = startup_apps::keys(&self.startup, &self.texts);
        if keys.is_empty() {
            return;
        }
        let now = self
            .startup
            .selected
            .as_ref()
            .and_then(|selected| keys.iter().position(|key| key == selected));
        let last = keys.len() as isize - 1;
        let next = match now {
            Some(at) => (at as isize).saturating_add(by),
            None if by < 0 => last,
            None => 0,
        }
        .clamp(0, last) as usize;
        self.startup.selected = Some(keys[next].clone());
        cx.notify();
    }
}

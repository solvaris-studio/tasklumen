//! The page Services (`system-pages.md` 2.5): a title about the selection, the commands, the head and
//! one row for each service.

use super::{
    MainView,
    grid::{self, Reads as _},
    pages::{M, button},
    shapes::{self, Shapes as _},
    stops::frame,
};
use crate::direction::{Sides as _, h_flex};
use crate::{
    admin::{self, Ask, ServiceOp},
    details::Cell,
    services::{self, Columns, List, Row},
    spoken,
    theme::{Palette, Tokens, TypeRole},
};
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _, ScrollStrategy,
    StatefulInteractiveElement as _, Styled as _, Window, component::v_flex, div,
    prelude::FluentBuilder as _, px, uniform_list,
};
use std::rc::Rc;
use tasklumen_core::model::Snapshot;

/// The end margin and a row (`system.md` 5.4, 10.5).
const R: f32 = 40.;
const ROW: f32 = 32.;
/// Between two columns of words.
const GAP: f32 = 20.;

fn words(role: TypeRole) -> gpui_kit::Div {
    div()
        .font_family(role.family)
        .font_weight(role.weight)
        .text_size(role.size)
        .line_height(role.line)
}

/// A cell of words, cut with "…" if it is too long; a dash has its reason as tooltip. `said` is for
/// the screen reader.
fn cell(
    id: &'static str,
    cell: &Cell,
    said: String,
    role: TypeRole,
    explains: bool,
    palette: &Palette,
) -> AnyElement {
    let face = words(role)
        .id(id)
        .a11y_cell(said)
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_color(if explains || cell.why.is_some() {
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
    pub(super) fn services_page(
        &self,
        snapshot: Option<&Snapshot>,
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
        let list = services::list(snapshot, self.service.as_deref(), &self.texts);
        let (heading, count, rows) = match list {
            List::Reading(heading) => (heading, None, Vec::new()),
            List::Failed { title, text } => {
                return v_flex()
                    .size_full()
                    .ps(px(M))
                    .pe(px(R))
                    .pt(px(24.))
                    .child(
                        words(title_role())
                            .id("title")
                            .a11y_title(title.clone())
                            .child(title),
                    )
                    .child(
                        words(body)
                            .id("why")
                            .a11y_words(text.clone())
                            .mt(px(12.))
                            .max_w(px(480.))
                            .text_color(palette.ink_2)
                            .child(text),
                    )
                    .into_any_element();
            }
            List::Rows { title, count, rows } => (title, Some(count), rows),
        };
        let width =
            f32::from(window.viewport_size().width) - super::pages::list_width(window) - M - R;
        let columns = Columns::fit(width);
        let word = |id: &str| self.texts.text(id, &[]).unwrap_or_else(|| id.to_owned());

        // Start, Stop and Restart: the service of Tasklumen does them for an administrator. Whether
        // this copy has one is found out on a thread of the app, after this frame.
        self.look_for_admin(window);
        let chosen = rows
            .iter()
            .find(|row| row.selected)
            .map(|row| (row.key.clone(), row.name.clone(), row.now, row.disabled));
        let can = chosen.as_ref().map_or([false; 3], |(_, _, now, disabled)| {
            admin::can(*now, *disabled, &self.admin_now)
        });
        let mut buttons = Vec::with_capacity(3);
        for ((id, label, op), enabled) in [
            ("service-start", "services-start", ServiceOp::Start),
            ("service-stop", "services-stop", ServiceOp::Stop),
            ("service-restart", "services-restart", ServiceOp::Restart),
        ]
        .into_iter()
        .zip(can)
        {
            let chosen = chosen.clone();
            // "Stop, Print Spooler": the name of the service is not on the button.
            let said = match &chosen {
                Some((_, name, _, _)) => spoken::both(&self.texts, &word(label), name),
                None => word(label),
            };
            buttons.push(
                button(id, word(label), enabled, false, palette)
                    .aria_label(said)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if let Some((key, name, _, _)) = chosen.clone()
                            && enabled
                        {
                            this.press_admin(Ask::Service { key, name, op }, window, cx);
                        }
                    })),
            );
        }
        let commands = h_flex()
            .w_full()
            .ps(px(M))
            .pe(px(R))
            .pt(px(12.))
            .pb(px(16.))
            .gap(px(8.))
            .children(buttons)
            .children(
                admin::note(&self.admin_now, admin::Kind::Service, &self.texts).map(|note| {
                    words(small)
                        .id("note")
                        .a11y_words(note.clone())
                        .flex_1()
                        .min_w_0()
                        .ps(px(8.))
                        .text_color(palette.ink_2)
                        .child(note)
                }),
            );

        let ear = self.ear(window);
        let head = |label: String, w: Option<f32>, end: bool| {
            let face = words(small)
                .id(label.clone())
                .a11y_head(label.clone(), None)
                .text_color(palette.ink_2)
                .child(label);
            let face = if end { face.text_right() } else { face };
            match w {
                Some(w) => face.w(px(w)).flex_none(),
                None => face.flex_1().min_w_0(),
            }
        };
        let name = word("services-name");
        let sorted = self.head_words(&ear, &name, count.as_deref(), Some("a11y-sorted-a"));
        let heads = h_flex()
            .id("heads")
            .a11y_heads()
            .w_full()
            .h(px(56.))
            .ps(px(M))
            .pe(px(R))
            .items_start()
            .border_b_1()
            .border_color(palette.rule_strong)
            .child(
                v_flex()
                    .id("head-name")
                    .a11y_head(name.clone(), sorted)
                    .pt(px(8.))
                    .w(px(services::NAME))
                    .flex_none()
                    .when_what(!columns.what)
                    .child(
                        words(small)
                            .text_color(palette.ink_2)
                            .font_weight(small.strong)
                            .child(format!("{name} ↑")),
                    )
                    .child(words(value).child(count.unwrap_or_default())),
            )
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .pt(px(8.))
                    .when(columns.what, |row| {
                        row.child(head(word("services-what"), None, false).ps(px(GAP)))
                    })
                    .child(head(word("services-state"), Some(services::STATE), false).ps(px(GAP)))
                    .when(columns.starts, |row| {
                        row.child(
                            head(word("services-starts"), Some(services::STARTS), false)
                                .ps(px(GAP)),
                        )
                    })
                    .when(columns.pid, |row| {
                        row.child(head(word("services-pid"), Some(services::PID), true))
                    }),
            );

        // The names of the columns, for the cells that cannot be read.
        let names = Rc::new(["services-what", "services-starts", "services-pid"].map(word));
        // The selected row, which the reader follows, says all its values.
        let chosen_words = rows.iter().find(|row| row.selected).and_then(|row| {
            let cells = [&row.what, &row.starts, &row.pid].into_iter().zip(&*names);
            let mut parts = vec![row.state.clone()];
            parts.extend(cells.map(|(cell, name)| {
                let words = ear.say(|texts| cell.said(name, texts, str::to_owned));
                grid::named(name, words, cell.why.is_some())
            }));
            self.row_words(&ear, format!("{} {}", row.key, row.state), parts)
        });
        let page = word("nav-services");
        let shown_columns = [true, columns.what, true, columns.starts, columns.pid];
        let shown_columns = shown_columns.iter().filter(|shown| **shown).count();
        let rows = Rc::new(rows);
        let shown = rows.clone();
        let view = cx.entity().downgrade();
        let colours = palette.clone();
        let focus = self.table_focus.clone();
        let list = uniform_list("services", rows.len(), move |range, _, _| {
            let palette = &colours;
            range
                .map(|at| {
                    let row: &Row = &shown[at];
                    let colours = palette.chosen(row.selected);
                    let palette = &*colours;
                    let key = row.key.clone();
                    let view = view.clone();
                    let mark = div()
                        .w(px(6.))
                        .h(px(12.))
                        .flex_none()
                        .rounded(px(1.))
                        .when_running(row.running, palette);
                    let line = grid::Line {
                        at,
                        place: grid::flat(at, shown.len()),
                        selected: Some(row.selected),
                        open: None,
                        more: chosen_words.clone().filter(|_| row.selected),
                    };
                    let [what, starts, pid] = &*names;
                    let said = |cell: &Cell, name: &str| {
                        ear.say(|texts| cell.said(name, texts, str::to_owned))
                    };
                    h_flex()
                        .id(grid::row_id(&row.key))
                        .a11y_line(row.name.clone(), line)
                        .w_full()
                        .h(px(ROW))
                        .ps(px(M))
                        .pe(px(R))
                        .relative()
                        .chosen_row(row.selected, palette)
                        .pointed(Some(palette.hover), palette)
                        .child(
                            words(body)
                                .id("name")
                                .a11y_name(row.name.clone())
                                .w(px(services::NAME))
                                .flex_none()
                                .when_what(!columns.what)
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .font_weight(if row.selected {
                                    body.strong
                                } else {
                                    body.weight
                                })
                                .child(row.name.clone()),
                        )
                        .child(
                            h_flex()
                                .flex_1()
                                .min_w_0()
                                .when(columns.what, |line| {
                                    line.child(div().flex_1().min_w_0().ps(px(GAP)).child(cell(
                                        "what",
                                        &row.what,
                                        said(&row.what, what),
                                        body,
                                        true,
                                        palette,
                                    )))
                                })
                                .child(
                                    // The mark has no text of its own.
                                    h_flex()
                                        .id("state")
                                        .a11y_cell(row.state.clone())
                                        .w(px(services::STATE))
                                        .flex_none()
                                        .ps(px(GAP))
                                        .gap(px(8.))
                                        .child(mark)
                                        .child(words(body).child(row.state.clone())),
                                )
                                .when(columns.starts, |line| {
                                    line.child(
                                        div()
                                            .w(px(services::STARTS))
                                            .flex_none()
                                            .ps(px(GAP))
                                            .child(cell(
                                                "starts",
                                                &row.starts,
                                                said(&row.starts, starts),
                                                body,
                                                false,
                                                palette,
                                            )),
                                    )
                                })
                                .when(columns.pid, |line| {
                                    line.child(
                                        h_flex()
                                            .w(px(services::PID))
                                            .flex_none()
                                            .justify_flex_end()
                                            .child(cell(
                                                "pid",
                                                &row.pid,
                                                said(&row.pid, pid),
                                                body,
                                                false,
                                                palette,
                                            )),
                                    )
                                }),
                        )
                        .on_click(move |_, window, cx| {
                            let _ = view.update(cx, |this, cx| {
                                window.focus(&this.table_focus, cx);
                                this.service = Some(key.clone());
                                cx.notify();
                            });
                        })
                        .children(row.selected.then(|| frame(&focus, palette)))
                })
                .collect()
        })
        .track_scroll(&self.service_scroll)
        .w_full()
        .flex_1();

        // The head stands only over rows.
        let grid = (!rows.is_empty()).then(|| {
            v_flex()
                .id("table")
                .a11y_grid(page.clone(), rows.len(), shown_columns)
                .w_full()
                .flex_1()
                .min_h_0()
                .child(heads)
                .child(list)
        });

        v_flex()
            .id("rows")
            .a11y_rows(page)
            .size_full()
            .items_s()
            .key_context(super::TABLE)
            .track_focus(&self.table_focus)
            .on_action(cx.listener(|this, _: &crate::Up, _, cx| this.step_service(-1, cx)))
            .on_action(cx.listener(|this, _: &crate::Down, _, cx| this.step_service(1, cx)))
            .on_action(cx.listener(|this, _: &crate::PageUp, _, cx| this.step_service(-10, cx)))
            .on_action(cx.listener(|this, _: &crate::PageDown, _, cx| this.step_service(10, cx)))
            .on_action(cx.listener(|this, _: &crate::First, _, cx| {
                this.step_service(isize::MIN / 2, cx);
            }))
            .on_action(cx.listener(|this, _: &crate::Last, _, cx| {
                this.step_service(isize::MAX / 2, cx);
            }))
            .child(
                words(title)
                    .id("title")
                    .a11y_title(heading.clone())
                    .w_full()
                    .ps(px(M))
                    .pe(px(R))
                    .pt(px(24.))
                    .child(heading),
            )
            .child(commands)
            .children(grid)
            .into_any_element()
    }

    /// Moves the selection by this many rows, and keeps it in view.
    fn step_service(&mut self, by: isize, cx: &mut Context<Self>) {
        let list = services::list(
            self.latest().as_deref(),
            self.service.as_deref(),
            &self.texts,
        );
        let List::Rows { rows, .. } = list else {
            return;
        };
        if rows.is_empty() {
            return;
        }
        let now = rows.iter().position(|row| row.selected);
        let next = match now {
            Some(at) => (at as isize).saturating_add(by),
            None if by < 0 => rows.len() as isize - 1,
            None => 0,
        }
        .clamp(0, rows.len() as isize - 1) as usize;
        self.service = Some(rows[next].key.clone());
        self.service_scroll
            .scroll_to_item(next, ScrollStrategy::Nearest);
        cx.notify();
    }
}

fn title_role() -> TypeRole {
    Tokens::get().role("title")
}

trait Marks: Sized {
    fn when_running(self, running: bool, palette: &Palette) -> Self;
    /// Without the column "What it does", the name takes its place.
    fn when_what(self, grows: bool) -> Self;
}

impl<E: gpui_kit::Styled> Marks for E {
    fn when_running(self, running: bool, palette: &Palette) -> Self {
        if running {
            self.bg(palette.cap())
        } else {
            self.border_1().border_color(palette.control_edge)
        }
    }

    fn when_what(self, grows: bool) -> Self {
        if grows { self.flex_1().min_w_0() } else { self }
    }
}

//! The page Details (`system-pages.md` 2.4): a title about the selection, "End task", the head with
//! the totals, and one row for each process.

use super::{
    MainView,
    heard::Heard as _,
    pages::{M, button},
    stops::{Stop as _, frame},
};
use crate::direction::{Sides as _, h_flex};
use crate::{
    details::{self, Cell, Sort, Table},
    processes,
    theme::{Palette, Tokens, TypeRole},
};
use gpui_kit::{
    AnyElement, ClipboardItem, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    ScrollStrategy, StatefulInteractiveElement as _, Styled as _, Window,
    component::{tooltip::Tooltip, v_flex},
    div,
    prelude::FluentBuilder as _,
    px, uniform_list,
};
use std::rc::Rc;
use tasklumen_core::model::{RowRef, Snapshot};

const R: f32 = 40.;
const ROW: f32 = 32.;

fn words(role: TypeRole) -> gpui_kit::Div {
    div()
        .font_family(role.family)
        .font_weight(role.weight)
        .text_size(role.size)
        .line_height(role.line)
}

fn width(sort: Sort) -> f32 {
    Sort::COLUMNS
        .iter()
        .find(|(column, _)| *column == sort)
        .map_or(80., |(_, w)| *w)
}

/// A cell: numbers at the end, words at the start; a dash has its reason as tooltip.
fn cell(cell: &Cell, sort: Sort, top: bool, body: TypeRole, palette: &Palette) -> AnyElement {
    let face = words(body)
        .id(match sort {
            Sort::Name => "name",
            Sort::Pid => "pid",
            Sort::Status => "status",
            Sort::User => "user",
            Sort::Cpu => "cpu",
            Sort::Memory => "memory",
            Sort::CpuTime => "cpu-time",
        })
        .w(px(width(sort)))
        .flex_none()
        .ps(px(16.))
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .when(sort.number(), |face| face.text_right())
        .when(top, |face| face.font_weight(gpui_kit::FontWeight(700.)))
        .text_color(if cell.why.is_some() {
            palette.ink_2
        } else if cell.zero {
            palette.ink_3
        } else {
            palette.ink
        })
        .child(cell.text.clone());
    match &cell.why {
        Some(why) => {
            let why = why.clone();
            face.tooltip(move |window, cx| Tooltip::new(why.clone()).build(window, cx))
                .into_any_element()
        }
        None => face.into_any_element(),
    }
}

impl MainView {
    pub(super) fn details_table(&self, snapshot: Option<&Snapshot>) -> Option<Table> {
        details::table(snapshot, &self.details, &self.table.filter, &self.texts)
    }

    pub(super) fn details_page(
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
        let Some(table) = self.details_table(snapshot) else {
            // The table has the keyboard also while the processes are read.
            return v_flex()
                .size_full()
                .key_context(super::TABLE)
                .track_focus(&self.table_focus)
                .p(px(M))
                .child(
                    words(body)
                        .text_color(palette.ink_2)
                        .child(self.texts.text("short-checking", &[]).unwrap_or_default()),
                )
                .into_any_element();
        };
        let room =
            f32::from(window.viewport_size().width) - super::pages::list_width(window) - M - R;
        let shown = Rc::new(details::fit(room, self.details.sort));
        let word = |id: &str| self.texts.text(id, &[]).unwrap_or_else(|| id.to_owned());

        let target = self
            .details
            .selected
            .and_then(|id| processes::target(snapshot, RowRef::Process(id), &self.texts));
        let commands = h_flex()
            .w_full()
            .ps(px(M))
            .pe(px(R))
            .pt(px(12.))
            .pb(px(16.))
            .gap(px(8.))
            .child(
                button(
                    "details-end",
                    word("processes-end"),
                    target.is_some(),
                    false,
                    palette,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    if let Some(target) = &target {
                        this.ask_before_end(target.clone(), window, cx);
                    }
                })),
            )
            .children(self.note.clone().map(|note| {
                words(small)
                    .id("details-note")
                    .reads(note.clone())
                    .text_color(palette.ink_2)
                    .child(note)
            }));

        let sort = self.details.sort;
        let head = |column: Sort, label: String, total: Option<String>| {
            let sorted = column == sort;
            let face = v_flex()
                .id(label.clone())
                .h_full()
                .pt(px(8.))
                .cursor_pointer()
                .when(sorted, |face| face.bg(palette.well))
                .hover(|style| style.bg(palette.well))
                .child(
                    words(small)
                        .text_color(palette.ink_2)
                        .when(sorted, |face| face.font_weight(small.strong))
                        .child(if sorted {
                            format!("{label} ↓")
                        } else {
                            label
                        }),
                )
                .child(
                    words(value)
                        .font_weight(value.strong)
                        .child(total.unwrap_or_default()),
                )
                .stop_inside(palette)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.details.sort = column;
                    this.demand();
                    cx.notify();
                }));
            if column == Sort::Name {
                face.flex_1().min_w_0().items_s()
            } else {
                face.w(px(width(column)))
                    .flex_none()
                    .ps(px(16.))
                    .when(column.number(), |face| face.items_end())
            }
        };
        let heads = h_flex()
            .w_full()
            .h(px(56.))
            .ps(px(M))
            .pe(px(R))
            .border_b_1()
            .border_color(palette.rule_strong)
            .child(head(
                Sort::Name,
                table.name.clone(),
                Some(table.count.clone()),
            ))
            .children(
                table
                    .heads
                    .iter()
                    .filter(|head| shown.contains(&head.sort))
                    .map(|column| head(column.sort, column.label.clone(), column.total.clone())),
            );

        let none = table.none.clone();
        let rows = Rc::new(table.rows);
        let drawn = rows.clone();
        let columns = shown.clone();
        let view = cx.entity().downgrade();
        let colours = palette.clone();
        let focus = self.table_focus.clone();
        let list = uniform_list("details", rows.len(), move |range, _, _| {
            let palette = &colours;
            range
                .map(|at| {
                    let row = &drawn[at];
                    let id = row.id;
                    let view = view.clone();
                    let cells = Sort::COLUMNS
                        .iter()
                        .zip(&row.cells)
                        .filter(|((column, _), _)| columns.contains(column))
                        .map(|((column, _), value)| {
                            cell(value, *column, row.top && *column == sort, body, palette)
                        });
                    h_flex()
                        .id(at)
                        .w_full()
                        .h(px(ROW))
                        .ps(px(M))
                        .pe(px(R))
                        .relative()
                        .when(row.selected, |line| line.bg(palette.raise))
                        .hover(|style| style.bg(palette.hover))
                        .child(
                            words(body)
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .when(row.selected, |name| name.font_weight(body.strong))
                                .child(row.name.clone()),
                        )
                        .children(cells)
                        .on_click(move |_, window, cx| {
                            let _ = view.update(cx, |this, cx| {
                                window.focus(&this.table_focus, cx);
                                this.details.selected = Some(id);
                                this.demand();
                                cx.notify();
                            });
                        })
                        .children(row.selected.then(|| frame(&focus, palette)))
                })
                .collect()
        })
        .track_scroll(&self.details_scroll)
        .w_full()
        .flex_1();

        v_flex()
            .relative()
            .size_full()
            .items_s()
            .key_context(super::TABLE)
            .track_focus(&self.table_focus)
            .on_action(cx.listener(|this, _: &crate::Up, _, cx| this.step_details(-1, cx)))
            .on_action(cx.listener(|this, _: &crate::Down, _, cx| this.step_details(1, cx)))
            .on_action(cx.listener(|this, _: &crate::PageUp, _, cx| this.step_details(-10, cx)))
            .on_action(cx.listener(|this, _: &crate::PageDown, _, cx| this.step_details(10, cx)))
            .on_action(cx.listener(|this, _: &crate::First, _, cx| {
                this.step_details(isize::MIN / 2, cx);
            }))
            .on_action(cx.listener(|this, _: &crate::Last, _, cx| {
                this.step_details(isize::MAX / 2, cx);
            }))
            .on_action(cx.listener(|this, _: &crate::EndTask, window, cx| {
                let snapshot = this.latest();
                let target = this.details.selected.and_then(|id| {
                    processes::target(snapshot.as_deref(), RowRef::Process(id), &this.texts)
                });
                if let Some(target) = target {
                    this.ask_before_end(target, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &crate::Copy, _, cx| {
                let snapshot = this.latest();
                let row = this.details.selected.and_then(|id| {
                    let procs = snapshot.as_ref()?.procs.data.value()?;
                    let row = procs.get(id)?;
                    Some(format!("{}\t{}", this.texts.name(&row.name), id.pid))
                });
                if let Some(row) = row {
                    let row = tasklumen_i18n::unmarked(&row);
                    cx.write_to_clipboard(ClipboardItem::new_string(row));
                }
            }))
            .child(
                words(title)
                    .w_full()
                    .ps(px(M))
                    .pe(px(R))
                    .pt(px(24.))
                    .child(table.title.clone()),
            )
            .child(commands)
            .when(none.is_none(), |page| page.child(heads))
            .children(none.map(|none| {
                words(body)
                    .ps(px(M))
                    .pt(px(8.))
                    .text_color(palette.ink_2)
                    .child(none)
            }))
            .child(list)
            .children(self.question(palette, cx))
            .into_any_element()
    }

    /// Moves the selection by this many rows, and keeps it in view.
    fn step_details(&mut self, by: isize, cx: &mut Context<Self>) {
        let snapshot = self.latest();
        let Some(table) = self.details_table(snapshot.as_deref()) else {
            return;
        };
        if table.rows.is_empty() {
            return;
        }
        let now = table.rows.iter().position(|row| row.selected);
        let last = table.rows.len() as isize - 1;
        let next = match now {
            Some(at) => (at as isize).saturating_add(by),
            None if by < 0 => last,
            None => 0,
        }
        .clamp(0, last) as usize;
        self.details.selected = Some(table.rows[next].id);
        self.details_scroll
            .scroll_to_item(next, ScrollStrategy::Nearest);
        self.demand();
        cx.notify();
    }

    /// The demand names the rows on the screen; it follows the list when it is scrolled.
    pub(super) fn follow_details_scroll(&mut self) {
        // The list scrolls up from 0, one row every 32 px.
        let scrolled = -f32::from(self.details_scroll.0.borrow().base_handle.offset().y);
        let top = (scrolled.max(0.) / ROW) as usize;
        if top != self.details_top {
            self.details_top = top;
            self.demand();
        }
    }
}

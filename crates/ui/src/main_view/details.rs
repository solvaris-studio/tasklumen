//! The page Details (`system-pages.md` 2.4): a title about the selection, "End task", the head with
//! the totals, and one row for each process.

use super::{
    MainView,
    grid::{self, Reads as _},
    pages::{M, button},
    shapes::{self, Shapes as _},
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
    ScrollStrategy, StatefulInteractiveElement as _, Styled as _, Window, component::v_flex, div,
    prelude::FluentBuilder as _, px, uniform_list,
};
use std::rc::Rc;
use tasklumen_core::model::{ProcId, RowRef, Snapshot};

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

/// A cell: numbers at the end, words at the start; a dash has its reason as tooltip. `said` is for
/// the screen reader.
fn cell(
    cell: &Cell,
    said: String,
    sort: Sort,
    top: bool,
    body: TypeRole,
    palette: &Palette,
) -> AnyElement {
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
        .a11y_cell(said)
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
            face.tooltip(move |window, cx| shapes::tip(why.clone(), window, cx))
                .into_any_element()
        }
        None => face.into_any_element(),
    }
}

impl MainView {
    pub(super) fn details_table(&self, snapshot: Option<&Snapshot>) -> Option<Table> {
        details::table(snapshot, &self.details, &self.table.filter, &self.texts)
    }

    /// The selected process, if its row is in the table. The filter can hide it, and what cannot be
    /// seen is not ended or copied.
    fn details_chosen(&self, snapshot: Option<&Snapshot>) -> Option<ProcId> {
        let table = self.details_table(snapshot)?;
        table.rows.iter().find(|row| row.selected).map(|row| row.id)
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
        let word = |id: &str| self.texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
        let page = word("nav-details");
        let Some(table) = self.details_table(snapshot) else {
            // The table has the keyboard also while the processes are read.
            return v_flex()
                .id("rows")
                .a11y_rows(page)
                .size_full()
                .key_context(super::TABLE)
                .track_focus(&self.table_focus)
                .p(px(M))
                .child(
                    words(body)
                        .id("checking")
                        .a11y_words(word("short-checking"))
                        .text_color(palette.ink_2)
                        .child(word("short-checking")),
                )
                .into_any_element();
        };
        let room =
            f32::from(window.viewport_size().width) - super::pages::list_width(window) - M - R;
        let shown = Rc::new(details::fit(room, self.details.sort));

        let chosen = table.rows.iter().find(|row| row.selected);
        let target = chosen
            .and_then(|row| processes::target(snapshot, RowRef::Process(row.id), &self.texts));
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
                    .id("note")
                    .a11y_words(note.clone())
                    .text_color(palette.ink_2)
                    .child(note)
            }));

        let sort = self.details.sort;
        let ear = self.ear(window);
        let head = |column: Sort, label: String, heard: String, total: Option<String>| {
            let sorted = column == sort;
            let order = sorted.then(|| column.order());
            let more = self.head_words(&ear, &heard, total.as_deref(), order);
            let face = v_flex()
                .id(label.clone())
                .a11y_head(heard, more)
                .h_full()
                .pt(px(8.))
                .cursor_pointer()
                .when(sorted, |face| face.band(palette))
                .pointed(Some(palette.well), palette)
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
            .id("heads")
            .a11y_heads()
            .w_full()
            .h(px(56.))
            .ps(px(M))
            .pe(px(R))
            .border_b_1()
            .border_color(palette.rule_strong)
            .child(head(
                Sort::Name,
                table.name.clone(),
                table.name.clone(),
                Some(table.count.clone()),
            ))
            .children(
                table
                    .heads
                    .iter()
                    .filter(|head| shown.contains(&head.sort))
                    .map(|column| {
                        head(
                            column.sort,
                            column.label.clone(),
                            column.heard.clone(),
                            column.total.clone(),
                        )
                    }),
            );

        let none = table.none.clone();
        // The selected row, which the reader follows, says all its values.
        let chosen = table.rows.iter().find(|row| row.selected);
        let chosen_words = chosen.and_then(|row| {
            let values = row.cells.iter().zip(&table.heads);
            let values = values.filter(|(_, head)| shown.contains(&head.sort));
            let parts = values.map(|(cell, head)| {
                let words = ear.say(|texts| {
                    cell.said(&head.heard, texts, |written| {
                        head.sort.aloud(written, texts)
                    })
                });
                grid::named(&head.heard, words, cell.why.is_some())
            });
            self.row_words(&ear, format!("{:?}", row.id), parts)
        });
        let names: Rc<[String]> = table.heads.iter().map(|head| head.heard.clone()).collect();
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
                    let colours = palette.chosen(row.selected);
                    let palette = &*colours;
                    let id = row.id;
                    let view = view.clone();
                    let cells = Sort::COLUMNS
                        .iter()
                        .zip(&row.cells)
                        .zip(names.iter())
                        .filter(|(((column, _), _), _)| columns.contains(column))
                        .map(|(((column, _), value), name)| {
                            let said = ear.say(|texts| {
                                value.said(name, texts, |written| column.aloud(written, texts))
                            });
                            let top = row.top && *column == sort;
                            cell(value, said, *column, top, body, palette)
                        });
                    let line = grid::Line {
                        at,
                        place: grid::flat(at, drawn.len()),
                        selected: Some(row.selected),
                        open: None,
                        more: chosen_words.clone().filter(|_| row.selected),
                    };
                    h_flex()
                        .id(grid::row_id(id))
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
        let table_or_words = match none {
            Some(none) => words(body)
                .id("none")
                .a11y_words(none.clone())
                .ps(px(M))
                .pt(px(8.))
                .text_color(palette.ink_2)
                .child(none),
            None => v_flex()
                .id("table")
                .a11y_grid(page.clone(), rows.len(), shown.len() + 1)
                .w_full()
                .flex_1()
                .min_h_0()
                .child(heads)
                .child(list),
        };

        v_flex()
            .id("rows")
            .a11y_rows(page)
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
                let target = this.details_chosen(snapshot.as_deref()).and_then(|id| {
                    processes::target(snapshot.as_deref(), RowRef::Process(id), &this.texts)
                });
                if let Some(target) = target {
                    this.ask_before_end(target, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &crate::Copy, _, cx| {
                let snapshot = this.latest();
                let row = this.details_chosen(snapshot.as_deref()).and_then(|id| {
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
                    .id("title")
                    .a11y_title(table.title.clone())
                    .w_full()
                    .ps(px(M))
                    .pe(px(R))
                    .pt(px(24.))
                    .child(table.title.clone()),
            )
            .child(commands)
            .child(table_or_words)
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

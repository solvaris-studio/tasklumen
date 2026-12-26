//! The list of pages at the start of the window, and the page Processes (`system.md` 5.3 and 10).

use super::{
    MainView,
    grid::{self, Reads as _},
    stops::{FIRST, LAST, NEXT, PREVIOUS, Stop as _, frame},
};
use crate::direction::{Sides as _, h_flex};
use crate::{
    Down, First, Last, Up, now,
    processes::{self, Kind, Measure},
    theme::{Palette, Tokens, TypeRole},
};
use gpui_kit::{
    Context, FontWeight, HighlightStyle, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, Role, StatefulInteractiveElement as _, Styled as _, StyledText,
    UnderlineStyle, Window, canvas,
    component::{Icon, Sizable as _, tooltip::Tooltip, v_flex},
    div, px, uniform_list,
};
use std::{cell::Cell, rc::Rc};
use tasklumen_core::model::{
    AppGroup, Column, ColumnSet, Consumer, Demand, Page, PerfView, RowRef, SignalSet, Snapshot,
    Surface,
};
use tasklumen_i18n::Texts;

/// The pages that are built. The others join the list when they are.
pub(super) const PAGES: [(Page, &str); 8] = [
    (Page::Now, "nav-now"),
    (Page::Processes, "nav-processes"),
    (Page::Performance(PerfView::Cpu), "nav-performance"),
    (Page::AppHistory, "nav-history"),
    (Page::Startup, "nav-startup"),
    (Page::Users, "nav-users"),
    (Page::Details, "nav-details"),
    (Page::Services, "nav-services"),
];

/// Under this width of the window the list of pages is a rail of icons, so that the page keeps its
/// room (`system.md` 5.3 and 5.4).
const FOLDS: f32 = 1000.;

/// Whether the list of pages is a rail.
fn rail(window: &Window) -> bool {
    f32::from(window.viewport_size().width) < FOLDS
}

thread_local! {
    /// The width of the list with words, for the language of the texts.
    static LIST: Cell<f32> = const { Cell::new(184.) };
}

/// The list with words fits the longest word of the language in weight 600, with 68 for the
/// icon, the gaps and the padding: at least 184, at most 256 (`system.md` 5.3). The window
/// measures it once, as it opens; the words of a language do not change while it is open.
pub(super) fn measure_list(texts: &Texts, window: &Window) {
    let body = Tokens::get().role("body");
    let strong = TypeRole {
        weight: body.strong,
        ..body
    };
    let ids = PAGES.iter().map(|(_, id)| *id).chain(["nav-settings"]);
    let longest = ids
        .filter_map(|id| texts.text(id, &[]))
        .map(|word| super::title_bar::measure(window, &word, strong))
        .fold(0., f32::max);
    LIST.set((longest + 68.).ceil().clamp(184., 256.));
}

/// The width of the list with words, which the logo and the word in the title bar take too.
pub(super) fn wide_list() -> f32 {
    LIST.get()
}

/// The width of the list of pages at the start of the window.
pub(super) fn list_width(window: &Window) -> f32 {
    if rail(window) { 48. } else { wide_list() }
}

/// The text of the entry of a page in the list, such as `nav-processes`.
pub(super) fn word_of(page: Page) -> Option<&'static str> {
    let entries = PAGES.iter().chain([&(Page::Settings, "nav-settings")]);
    let mut found = entries.filter(|(entry, _)| same(*entry, page));
    found.next().map(|(_, id)| *id)
}

/// Whether two pages are the same entry of the list: Performance is one, whatever device it shows.
/// Look back stands behind Now, and Find behind Processes; these stay selected.
pub(super) fn same(a: Page, b: Page) -> bool {
    match (a, b) {
        (Page::Performance(_), Page::Performance(_)) => true,
        (Page::LookBack, Page::Now) | (Page::Now, Page::LookBack) => true,
        (Page::Ports, Page::Processes) | (Page::Processes, Page::Ports) => true,
        _ => a == b,
    }
}

/// A row of the table, 32 high (`system.md` 10.5).
const ROW: f32 = 32.;
/// The width of the sorted column with its bars, and of a narrow one.
const WIDE: f32 = 256.;
const NARROW: f32 = 80.;
/// What the name of an app has at least. Columns leave before it gets less.
const NAME: f32 = 226.;
/// The box of a number in the sorted column.
const NUMBER: f32 = 80.;
/// The margins at the start and the end (`system.md` 5.4).
pub(super) const M: f32 = 48.;
const R: f32 = 40.;

fn text(role: TypeRole) -> gpui_kit::Div {
    div()
        .font_family(role.family)
        .font_weight(role.weight)
        .text_size(role.size)
        .line_height(role.line)
}

impl MainView {
    /// Opens a page, and tells the probe what it shows from now on.
    pub(super) fn show(&mut self, page: Page) {
        // The list of Startup apps is read again each time the page opens.
        if page == Page::Startup && self.page != Page::Startup {
            self.ask_startup();
        }
        // So is App history; until its answer comes, the last one stays.
        if page == Page::AppHistory && self.page != Page::AppHistory {
            self.app_history.wanted = true;
        }
        if page == Page::LookBack && self.page != Page::LookBack {
            self.look_back.wanted = true;
        }
        if self.page == Page::Ports {
            self.forget_find();
        }
        if page == Page::Settings && self.page != Page::Settings {
            // Another program may have changed it meanwhile.
            self.replacement_looked.set(false);
        }
        if self.page == Page::Now && page != Page::Now && self.told == super::first_run::Told::Now {
            self.told = super::first_run::Told::Before;
        }
        self.evidence = None;
        if std::mem::discriminant(&self.page) != std::mem::discriminant(&page) {
            self.page_scroll.set_offset(gpui_kit::Point::default());
        }
        self.page = page;
        if let Page::Performance(view) = page {
            self.last_perf = view;
        }
        self.held_needs_a_page();
        self.demand();
    }

    /// The page an entry of the list opens: Performance opens with the device that was open last.
    pub(super) fn entry_page(&self, page: Page) -> Page {
        match page {
            Page::Performance(_) => Page::Performance(self.last_perf),
            _ => page,
        }
    }

    /// Opens a page from the list or the keys. Its content gets the keyboard.
    pub(super) fn open_page(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        self.show(page);
        self.ask_app_history(cx);
        self.ask_look(super::look_back::Look::Back, cx);
        self.ask_look(super::look_back::Look::Hour, cx);
        let _ = self.close_menu(window, cx);
        window.focus(self.rest(), cx);
        // The field may search another list now.
        self.count_hits();
        if page == Page::Ports {
            self.enter_find(window, cx);
        }
        cx.notify();
    }

    pub(super) fn demand(&self) {
        let columns = match self.page {
            Page::Processes => Measure::ALL
                .iter()
                .fold(ColumnSet::of(&[Column::Name]), |set, measure| {
                    set.with(measure.column())
                }),
            // "Busiest right now" needs the column of its device.
            Page::Performance(view) => {
                ColumnSet::of(&[Column::Name]).with(crate::performance::measure(view).column())
            }
            Page::Users => ColumnSet::of(&[
                Column::Name,
                Column::Session,
                Column::Cpu,
                Column::Memory,
                Column::Disk,
                Column::Network,
            ]),
            Page::Details => ColumnSet::of(&[
                Column::Name,
                Column::Pid,
                Column::Status,
                Column::User,
                Column::Description,
                Column::Cpu,
                Column::CpuTime,
                Column::Memory,
            ]),
            Page::Ports => ColumnSet::of(&[Column::Name, Column::User]),
            _ => ColumnSet::EMPTY,
        };
        let rows = match self.page {
            Page::Processes => processes::shown(self.latest().as_deref(), &self.table)
                .into_iter()
                .collect(),
            Page::Details => crate::details::shown(
                self.latest().as_deref(),
                &self.details,
                &self.table.filter,
                self.details_top,
                &self.texts,
            )
            .into_iter()
            .collect(),
            Page::Ports => self.find.processes().into_iter().collect(),
            _ => Default::default(),
        };
        let page = match (self.page, &self.find.what) {
            // The ports are read only while one is looked for. For a file, Find needs what Details
            // does: the processes, and which of them have a window.
            (Page::Ports, crate::find::What::Port(_)) => Page::Ports,
            (Page::Ports, _) => Page::Details,
            (page, _) => page,
        };
        let signals = if self.minute.runs() {
            tasklumen_core::rules::all_needs()
        } else {
            SignalSet::EMPTY
        };
        self.source.set_demand(
            Consumer::Window,
            Demand {
                surface: Surface::Visible,
                page,
                columns,
                rows,
                signals,
            },
        );
    }

    /// The list of pages: icon, word, and a bar in the accent colour at the open one. Settings stands
    /// at the bottom, after the free space. In a rail the word is the tooltip (`system.md` 5.3).
    pub(super) fn pages(
        &self,
        palette: &Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let rail = rail(window);
        // For the screen reader the pages are tabs, Settings the last of them (`system.md` 15).
        let count = PAGES.len() + 1;
        let entry = |page: Page, id: &'static str, at: usize| {
            let body = Tokens::get().role("body");
            let selected = same(self.page, page);
            let word = self.texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
            let place = h_flex()
                .id(id)
                .debug_selector(|| id.to_owned())
                .role(Role::Tab)
                .aria_label(word.clone())
                .aria_selected(selected)
                // Counted from 0.
                .aria_position_in_set(at);
            // The list keeps the focus, and the reader names the page that is open in it.
            let place = if selected {
                place.aria_active_descendant()
            } else {
                place
            };
            let place = place.relative();
            let place = if rail {
                let word = word.clone();
                place
                    .size(px(40.))
                    .justify_center()
                    .tooltip(move |window, cx| Tooltip::new(word.clone()).build(window, cx))
            } else {
                place.h(px(36.)).px(px(10.)).gap(px(12.))
            };
            place
                .rounded(px(4.))
                .cursor_pointer()
                .font_family(body.family)
                .text_size(body.size)
                .font_weight(if selected { body.strong } else { body.weight })
                .text_color(if selected { palette.ink } else { palette.ink_2 })
                .when_selected(selected, palette)
                .hover(|style| style.bg(palette.well))
                .children(selected.then(|| {
                    div()
                        .absolute()
                        .inset_s(px(0.))
                        .top(px(if rail { 12. } else { 10. }))
                        .w(px(3.))
                        .h(px(16.))
                        .rounded(px(2.))
                        .bg(palette.accent)
                }))
                .child(
                    Icon::empty()
                        .path(format!("icons/{id}.svg"))
                        .with_size(px(16.)),
                )
                .children((!rail).then_some(word))
                .children(selected.then(|| frame(&self.pages_focus, palette)))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_page(this.entry_page(page), window, cx);
                }))
        };
        let list: Vec<_> = PAGES
            .into_iter()
            .enumerate()
            .map(|(at, (page, id))| entry(page, id, at))
            .collect();
        let settings = entry(Page::Settings, "nav-settings", count - 1);
        let name = self.texts.text("palette-pages", &[]).unwrap_or_default();
        v_flex()
            .id("pages")
            .role(Role::TabList)
            .aria_label(name)
            // Windows takes the size of a set from what contains it.
            .aria_size_of_set(count)
            .w(px(list_width(window)))
            .flex_none()
            .h_full()
            .pt(px(4.))
            .pb(px(8.))
            .px(px(if rail { 4. } else { 8. }))
            .gap(px(2.))
            .key_context(super::PAGES)
            .track_focus(&self.pages_focus)
            .on_action(cx.listener(|this, _: &Up, window, cx| this.page_by(PREVIOUS, window, cx)))
            .on_action(cx.listener(|this, _: &Down, window, cx| this.page_by(NEXT, window, cx)))
            .on_action(cx.listener(|this, _: &First, window, cx| this.page_by(FIRST, window, cx)))
            .on_action(cx.listener(|this, _: &Last, window, cx| this.page_by(LAST, window, cx)))
            .children(list)
            .child(div().flex_1())
            .child(settings)
    }

    /// The page Processes: a sentence about what is selected, the head with the totals, the rows.
    pub(super) fn processes_page(
        &self,
        snapshot: Option<&Snapshot>,
        table: Option<processes::Table>,
        palette: &Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let tokens = Tokens::get();
        let (title, small, body, value) = (
            tokens.role("title"),
            tokens.role("small"),
            tokens.role("body"),
            tokens.role("value"),
        );
        let Some(mut table) = table else {
            let words = self.texts.text("short-checking", &[]).unwrap_or_default();
            return v_flex()
                .p(px(48.))
                .child(
                    text(body)
                        .id("checking")
                        .a11y_words(words.clone())
                        .text_color(palette.ink_2)
                        .child(words),
                )
                .into_any_element();
        };
        let width = f32::from(window.viewport_size().width);
        table.fit(width - list_width(window) - M - R - NAME, WIDE, NARROW);
        let table = Rc::new(table);
        // The selected row tells where it is drawn this time; until then nobody knows.
        self.row_bounds.set(None);
        let row_bounds = self.row_bounds.clone();
        // For the screen reader the heads are the first row of the tree grid (`system.md` 15).
        let ear = self.ear(window);
        let heads = h_flex()
            .id("heads")
            .a11y_heads()
            .w_full()
            .h(px(56.))
            .ps(px(M))
            .pe(px(R))
            .border_b_1()
            .border_color(palette.rule_strong)
            .child(
                v_flex()
                    .id("head-name")
                    .a11y_head(
                        table.name.clone(),
                        self.head_words(
                            &ear,
                            &table.name,
                            Some(&table.count),
                            self.table.sort.is_none().then_some("a11y-sorted-a"),
                        ),
                    )
                    .flex_1()
                    .min_w_0()
                    .items_s()
                    .pt(px(8.))
                    .cursor_pointer()
                    .child(
                        text(small)
                            .text_color(palette.ink_2)
                            .child(table.name.clone()),
                    )
                    .child(text(value).child(table.count.clone()))
                    .stop_inside(palette)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.table.sort = None;
                        cx.notify();
                    })),
            )
            .children(table.heads.iter().map(|head| {
                let measure = head.measure;
                let sorted = head.sorted.then_some("a11y-sorted");
                let total = ear.say(|texts| head.total_said(texts));
                let words = self.head_words(&ear, &head.name, Some(&total), sorted);
                // The sorted column writes its total where its numbers stand, on its band.
                let column = v_flex()
                    .id(head.name.clone())
                    .a11y_head(head.name.clone(), words)
                    .flex_none()
                    .h_full()
                    .w(px(if head.sorted { WIDE } else { NARROW }))
                    .pt(px(8.))
                    .cursor_pointer();
                let column = if head.sorted {
                    column.bg(palette.well).items_s()
                } else {
                    column.items_end().hover(|style| style.bg(palette.well))
                };
                column
                    .child(
                        text(small)
                            .text_color(palette.ink_2)
                            .when_sorted(head.sorted)
                            .font_weight(if head.sorted {
                                small.strong
                            } else {
                                small.weight
                            })
                            .child(if head.sorted {
                                format!("{} ↓", head.name)
                            } else {
                                head.name.clone()
                            }),
                    )
                    .child(
                        text(value)
                            .font_weight(value.strong)
                            .when_sorted(head.sorted)
                            .child(head.total.clone()),
                    )
                    .stop_inside(palette)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.table.sort = Some(measure);
                        cx.notify();
                    }))
            }));

        let view = cx.entity().downgrade();
        let rows_table = table.clone();
        let colours = palette.clone();
        let focus = self.table_focus.clone();
        let places = Rc::new(processes::places(&table.rows));
        // What the reader hears of a row: its name, and that the sentence names it.
        let heard: Rc<Vec<String>> = Rc::new(
            table
                .rows
                .iter()
                .map(|row| {
                    let name = tasklumen_i18n::Value::Text(row.name.clone());
                    row.lit
                        .then(|| self.texts.text("a11y-row-lit", &[("name", name)]))
                        .flatten()
                        .unwrap_or_else(|| row.name.clone())
                })
                .collect(),
        );
        // The selected row, which the reader follows, says all its values.
        let chosen = table.rows.iter().find(|row| row.selected);
        let chosen_words = chosen.and_then(|row| {
            let values = row.cells.iter().zip(&table.heads).map(|(cell, head)| {
                let words = ear.say(|texts| cell.said(head, texts));
                grid::named(&head.name, words, cell.why.is_some())
            });
            let parts = row.detail_said(&self.texts).into_iter().chain(values);
            self.row_words(&ear, format!("{:?}", row.id), parts)
        });
        let rows = uniform_list("processes", table.rows.len(), move |range, _, _| {
            let palette = &colours;
            range
                .map(|at| {
                    let row = &rows_table.rows[at];
                    let id = row.id;
                    let (view, menu_view) = (view.clone(), view.clone());
                    let drawn = row.selected.then(|| {
                        let bounds = row_bounds.clone();
                        canvas(move |at, _, _| bounds.set(Some(at)), |_, _, _, _| {})
                            .absolute()
                            .size_full()
                    });
                    let name = match row.kind {
                        Kind::Section => text(body).font_weight(body.strong).child(format!(
                            "{} {}",
                            row.name,
                            row.detail.clone().unwrap_or_default()
                        )),
                        _ => h_flex()
                            .gap(px(8.))
                            .min_w_0()
                            .ps(px(if row.kind == Kind::Process { 28. } else { 0. }))
                            .child(div().w(px(16.)).text_color(palette.ink_3).child(
                                match row.open {
                                    Some(true) => "▾",
                                    Some(false) if crate::direction::is_rtl() => "◂",
                                    Some(false) => "▸",
                                    None => "",
                                },
                            ))
                            .child(
                                text(body)
                                    .truncate()
                                    .font_weight(if row.lit { body.strong } else { body.weight })
                                    .child(found(&row.name, row.found.clone(), palette)),
                            )
                            .children(
                                row.detail.clone().map(|detail| {
                                    text(small).text_color(palette.ink_3).child(detail)
                                }),
                            ),
                    };
                    let cells = row.cells.iter().zip(&rows_table.heads).enumerate();
                    let cells = cells.map(|(column, (cell, head))| {
                        let words = if cell.partial {
                            format!("{}+", cell.text)
                        } else {
                            cell.text.clone()
                        };
                        let number = text(body)
                            .w(px(if head.sorted { NUMBER } else { NARROW }))
                            .flex_none()
                            .text_right()
                            .font_weight(if cell.top { body.strong } else { body.weight })
                            .text_color(if cell.zero {
                                palette.ink_3
                            } else {
                                palette.ink
                            })
                            .child(words);
                        // The bar has no text of its own (`system.md` 15).
                        let place = h_flex()
                            .id(("cell", column))
                            .a11y_cell(ear.say(|texts| cell.said(head, texts)));
                        if !head.sorted {
                            return place.flex_none().w(px(NARROW)).child(number);
                        }
                        let bar = cell.bar.map(|share| {
                            let face = if row.lit {
                                div()
                                    .bg(palette.lit)
                                    .border_1()
                                    .border_color(palette.lit_edge)
                            } else if row.kind == Kind::Process {
                                div().bg(palette.column_2)
                            } else {
                                div().bg(palette.column)
                            };
                            face.h(px(if row.kind == Kind::Process { 6. } else { 12. }))
                                .w(px(((WIDE - NUMBER - 40.) * share).max(1.)))
                        });
                        place
                            .flex_none()
                            .w(px(WIDE))
                            .h_full()
                            .pe(px(12.))
                            .gap(px(14.))
                            .bg(palette.well)
                            .child(number)
                            .child(h_flex().flex_1().children(bar))
                    });
                    let line = grid::Line {
                        at,
                        place: places[at],
                        selected: Some(row.selected),
                        open: row.open,
                        more: chosen_words
                            .clone()
                            .filter(|_| row.selected)
                            .or_else(|| {
                                Some(ear.say(|texts| row.detail_said(texts).unwrap_or_default()))
                            })
                            .filter(|words| !words.is_empty()),
                    };
                    // A section has only its name.
                    let what = match row.id {
                        Some(id) => grid::row_id(id),
                        None => grid::row_id(&row.name),
                    };
                    h_flex()
                        .id(what)
                        .a11y_line(heard[at].clone(), line)
                        .w_full()
                        .h(px(ROW))
                        .ps(px(M))
                        .pe(px(R))
                        .when_row_selected(row.selected, palette)
                        .when_section(row.kind == Kind::Section, palette)
                        .children(drawn)
                        .child(
                            h_flex()
                                .id("name")
                                .a11y_name(heard[at].clone())
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .child(name),
                        )
                        .children(cells)
                        .on_click(move |_, window, cx| {
                            let _ = view.update(cx, |this, cx| {
                                window.focus(&this.table_focus, cx);
                                if let Some(id) = id {
                                    this.choose(id);
                                    cx.notify();
                                }
                            });
                        })
                        .on_mouse_down(MouseButton::Right, move |event, window, cx| {
                            let _ = menu_view.update(cx, |this, cx| {
                                window.focus(&this.table_focus, cx);
                                if let Some(id) = id {
                                    if this.table.selected != Some(id) {
                                        this.select(Some(id));
                                    }
                                    this.open_menu(event.position, window, cx);
                                }
                            });
                        })
                        .children(row.selected.then(|| frame(&focus, palette)))
                })
                .collect()
        })
        .track_scroll(&self.scroll)
        .w_full();
        // While filtering, the link stands 12 px under the last hit; without a filter the list
        // reaches the bottom of the window.
        let rows = if table.show_all.is_some() {
            rows.h(px(ROW * table.rows.len() as f32))
                .flex_shrink(1.)
                .min_h_0()
        } else {
            rows.flex_1()
        };
        // The heads and the rows are one tree grid; its rows say where they stand.
        let page = self.texts.text("nav-processes", &[]).unwrap_or_default();
        let grid = v_flex()
            .id("table")
            .a11y_tree_grid(page.clone(), table.rows.len(), table.heads.len() + 1)
            .w_full()
            .min_h_0()
            .child(heads)
            .child(rows);
        let grid = if table.show_all.is_some() {
            grid.flex_shrink(1.)
        } else {
            grid.flex_1()
        };
        let show_all = table.show_all.clone().map(|label| {
            div()
                .id("show-all")
                .ms(px(M))
                .mt(px(12.))
                .cursor_pointer()
                .font_family(body.family)
                .text_size(body.size)
                .text_color(palette.accent)
                .hover(|style| style.underline())
                .child(label)
                .stop(palette)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.search
                        .update(cx, |search, cx| search.clean(window, cx));
                }))
        });

        let commands = self.commands(snapshot, palette, cx);
        let question = self.question(palette, cx);
        v_flex()
            .id("rows")
            .a11y_rows(page)
            .relative()
            .size_full()
            .items_s()
            .key_context(super::TABLE)
            .track_focus(&self.table_focus)
            .on_action(cx.listener(Self::up))
            .on_action(cx.listener(Self::down))
            .on_action(cx.listener(Self::first))
            .on_action(cx.listener(Self::last))
            .on_action(cx.listener(Self::page_up))
            .on_action(cx.listener(Self::page_down))
            .on_action(cx.listener(Self::open))
            .on_action(cx.listener(Self::shut))
            .on_action(cx.listener(Self::end_task))
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(Self::menu_from_keys))
            .on_key_down(cx.listener(Self::type_into_filter))
            // Find says which app has the dropped file open.
            .on_drop(
                cx.listener(|this, paths: &gpui_kit::ExternalPaths, window, cx| {
                    this.drop_paths(paths, window, cx);
                }),
            )
            .child(
                text(title)
                    .id("title")
                    .a11y_title(table.title.clone())
                    .w_full()
                    .text_start()
                    .ps(px(M))
                    .pe(px(R))
                    .pt(px(24.))
                    .child(table.title.clone()),
            )
            .child(commands)
            .child(grid)
            .children(show_all)
            .children(question)
            .into_any_element()
    }

    /// "Ask to close" and "End task" for what is selected, what came of the last action, and the
    /// way to Find.
    fn commands(
        &self,
        snapshot: Option<&Snapshot>,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let small = Tokens::get().role("small");
        let target = self
            .table
            .selected
            .and_then(|selected| processes::target(snapshot, selected, &self.texts));
        let word = |id: &str| self.texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
        let ask = target.clone().filter(|target| target.closable);
        let end = target.clone().filter(|target| !target.windows);
        h_flex()
            .w_full()
            .ps(px(M))
            .pe(px(R))
            .pt(px(12.))
            .pb(px(16.))
            .gap(px(8.))
            .child(
                button(
                    "ask",
                    word("processes-ask-close"),
                    ask.is_some(),
                    false,
                    palette,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(target) = &ask {
                        this.ask_to_close(target);
                        cx.notify();
                    }
                })),
            )
            // A part of Windows is not ended from here: the words stand where the button would.
            .child(if target.as_ref().is_some_and(|target| target.windows) {
                text(small)
                    .h(px(32.))
                    .flex()
                    .reading()
                    .items_center()
                    .text_color(palette.ink_2)
                    .child(word("processes-part-of-windows"))
                    .into_any_element()
            } else {
                button("end", word("processes-end"), end.is_some(), false, palette)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if let Some(end) = end.clone() {
                            this.ask_before_end(end, window, cx);
                        }
                    }))
                    .into_any_element()
            })
            .child(
                text(small)
                    .flex_1()
                    .min_w_0()
                    .text_color(palette.ink_2)
                    .children(self.note.clone()),
            )
            .child(
                button("find", word("find-open"), true, false, palette)
                    .flex_none()
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_page(Page::Ports, window, cx);
                    })),
            )
    }

    /// The question before a task is ended: one sentence, one reason, the safe way first.
    pub(super) fn question(
        &self,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> Option<gpui_kit::AnyElement> {
        let target = self.question.clone()?;
        let texts = &self.texts;
        let word = |id: &str| texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
        let heading = processes::end_title(&target, texts);
        let reason = word(if target.windows {
            "end-text-windows"
        } else {
            "end-text"
        });
        let ask = target.clone();
        let end = target.clone();
        let mut buttons = h_flex().gap(px(8.)).pt(px(24.));
        if target.closable {
            buttons = buttons.child(
                button("q-ask", word("processes-ask-close"), true, true, palette)
                    .h(px(36.))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.question = None;
                        window.focus(&this.table_focus, cx);
                        this.ask_to_close(&ask);
                        cx.notify();
                    })),
            );
        }
        let cancel = button(
            "q-cancel",
            word("end-cancel"),
            true,
            !target.closable,
            palette,
        )
        .on_click(cx.listener(|this, _, window, cx| {
            this.question = None;
            window.focus(&this.table_focus, cx);
            cx.notify();
        }));
        let finish = button("q-end", word("processes-end"), true, false, palette).on_click(
            cx.listener(move |this, _, window, cx| {
                this.question = None;
                window.focus(&this.table_focus, cx);
                this.end(&end);
                cx.notify();
            }),
        );
        // The buttons of a question are 36 high (`system-pages.md` 2.9).
        let (cancel, finish) = (cancel.h(px(36.)), finish.h(px(36.)));
        buttons = if target.closable {
            buttons.child(finish).child(cancel)
        } else {
            buttons.child(cancel).child(finish)
        };
        Some(self.question_card(heading, reason, buttons, palette, cx))
    }

    /// A question is open, which has to be answered first.
    pub(super) fn asks(&self) -> bool {
        self.question.is_some()
            || self.history_ask.is_some()
            || self.stay_ask
            || self.replacement_ask
            || self.crash_ask
            || self.admin_asks()
    }

    /// The card of every question, over what it lies on: one sentence, one reason, its buttons.
    pub(super) fn question_card(
        &self,
        title: String,
        reason: String,
        buttons: gpui_kit::Div,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> gpui_kit::AnyElement {
        let tokens = Tokens::get();
        div()
            .absolute()
            .inset_0()
            // What lies under it cannot be clicked.
            .occlude()
            .key_context(super::QUESTION)
            .track_focus(&self.question_focus)
            .on_action(cx.listener(Self::confirm))
            .flex()
            .reading()
            .items_center()
            .justify_center()
            .bg(gpui_kit::hsla(0., 0., 0., 0.35))
            .child(
                v_flex()
                    // The screen reader says the question and its reason when it opens.
                    .id("question")
                    .role(Role::AlertDialog)
                    .aria_label(title.clone())
                    .aria_description(reason.clone())
                    .w(px(440.))
                    .p(px(24.))
                    .rounded(px(8.))
                    .bg(palette.raise)
                    .border_1()
                    .border_color(palette.rule_strong)
                    .child(text(tokens.role("title")).child(title))
                    .child(
                        text(tokens.role("body"))
                            .pt(px(8.))
                            .text_color(palette.ink_2)
                            .child(reason),
                    )
                    .child(buttons),
            )
            .into_any_element()
    }

    pub(super) fn ask_to_close(&mut self, target: &processes::Target) {
        let app = tasklumen_i18n::Value::Text(target.name.clone());
        self.note = match self.actions.ask_to_close(&target.ids) {
            Ok(()) => self.texts.text("now-asked", &[("app", app)]),
            Err(_) => self.texts.text("processes-ask-none", &[]),
        };
        let snapshot = self.latest();
        let apps = snapshot.as_ref().and_then(|now| now.apps.data.value());
        let is_all = |app: &&AppGroup| app.members.iter().all(|id| target.ids.contains(id));
        let app = apps.and_then(|apps| apps.iter().find(is_all));
        self.asked = Some((target.clone(), app.map(|app| app.id)));
        self.show_what_follows();
    }

    /// Once who was asked has closed, the note says so. Another note that took its place stays.
    pub(super) fn follow_asked(&mut self) {
        let Some((target, app)) = &self.asked else {
            return;
        };
        let name = [("app", tasklumen_i18n::Value::Text(target.name.clone()))];
        if self.note != self.texts.text("now-asked", &name) {
            self.asked = None;
        } else if !now::is_open(self.latest().as_deref(), *app, &target.ids) {
            self.note = self.texts.text("now-closed", &name);
            self.asked = None;
        }
    }

    pub(super) fn end(&mut self, target: &processes::Target) {
        let failed = target
            .ids
            .iter()
            .filter(|id| {
                !matches!(
                    self.actions.end(**id),
                    Ok(()) | Err(tasklumen_core::model::Refused::Ended)
                )
            })
            .count();
        let app = tasklumen_i18n::Value::Text(target.name.clone());
        self.note = (failed > 0)
            .then(|| self.texts.text("end-failed", &[("app", app)]))
            .flatten();
        if failed == 0 {
            self.select(None);
        }
        self.show_what_follows();
    }

    /// Selects a row, or none. The probe reads the program file of the selected one.
    pub(super) fn select(&mut self, id: Option<RowRef>) {
        self.table.selected = id;
        self.demand();
    }

    /// What the search field holds now. Typing on another page opens Processes, except on Details,
    /// which the field searches itself; the selection stays only if its row is still in the table
    /// (`system.md` 10.7).
    pub(super) fn filter(&mut self, value: String, cx: &mut Context<Self>) {
        self.table.filter = value;
        self.tell_hits(cx);
        if self.page == Page::Details {
            self.demand();
            cx.notify();
            return;
        }
        if !self.table.filter.trim().is_empty() && self.page != Page::Processes {
            self.show(Page::Processes);
        }
        if let Some(selected) = self.table.selected {
            let snapshot = self.latest();
            let shown = processes::table(snapshot.as_deref(), &self.table, &self.texts)
                .is_some_and(|table| table.rows.iter().any(|row| row.id == Some(selected)));
            if !shown {
                self.select(None);
            }
        }
        cx.notify();
    }

    /// A click on a row selects it. A click on a selected app opens or closes its processes.
    fn choose(&mut self, id: RowRef) {
        if self.table.selected == Some(id)
            && let RowRef::App(group) = id
            && !self.table.open.remove(&group)
        {
            self.table.open.insert(group);
        }
        self.select(Some(id));
    }
}

/// A name with the letters that the filter found in 700, with a line of 1 px under them.
fn found(
    name: &str,
    letters: Option<std::ops::Range<usize>>,
    palette: &Palette,
) -> impl IntoElement + use<> {
    let marks = letters
        .into_iter()
        .map(|letters| {
            (
                letters,
                HighlightStyle {
                    font_weight: Some(FontWeight::BOLD),
                    underline: Some(UnderlineStyle {
                        thickness: px(1.),
                        color: Some(palette.ink),
                        wavy: false,
                    }),
                    ..HighlightStyle::default()
                },
            )
        })
        .collect::<Vec<_>>();
    StyledText::new(name.to_owned()).with_highlights(marks)
}

/// A small button. The main one is filled with the accent colour; a disabled one does nothing.
pub(super) fn button(
    id: &'static str,
    label: String,
    enabled: bool,
    main: bool,
    palette: &Palette,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    button_face(id, enabled, main, palette)
        .aria_label(label.clone())
        .child(label)
}

/// The same without its words, for a button that has an icon before them.
pub(super) fn button_face(
    id: &'static str,
    enabled: bool,
    main: bool,
    palette: &Palette,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    let body = Tokens::get().role("body");
    let face = div()
        .id(id)
        // For the tests. A release build leaves it out.
        .debug_selector(|| id.to_owned())
        .role(Role::Button)
        .aria_disabled(!enabled)
        .h(px(32.))
        .px(px(12.))
        .flex()
        .reading()
        .items_center()
        .rounded(px(4.))
        .font_family(body.family)
        .text_size(body.size)
        .font_weight(body.strong);
    if !enabled {
        face.border_1()
            .border_color(palette.rule)
            .text_color(palette.ink_3)
    } else if main {
        face.bg(palette.accent)
            .text_color(super::on(palette.accent))
            .cursor_pointer()
            .stop(palette)
    } else {
        face.border_1()
            .border_color(palette.control_edge)
            .text_color(palette.ink)
            .cursor_pointer()
            .hover(|style| style.bg(palette.well))
            .stop(palette)
    }
}

/// Small helpers that keep the drawing above readable.
/// The text of a sorted head stands in the box of the numbers below it.
trait Boxed: Sized {
    fn when_sorted(self, sorted: bool) -> Self;
}

impl<E: gpui_kit::Styled> Boxed for E {
    fn when_sorted(self, sorted: bool) -> Self {
        if sorted {
            self.w(px(NUMBER)).text_right()
        } else {
            self
        }
    }
}

trait Marks: Sized {
    fn when_selected(self, selected: bool, palette: &Palette) -> Self;
    fn when_row_selected(self, selected: bool, palette: &Palette) -> Self;
    fn when_section(self, section: bool, palette: &Palette) -> Self;
}

impl<E: gpui_kit::Styled> Marks for E {
    /// In a contrast theme a frame of 2 px in highlight (`system.md` 3.4).
    fn when_selected(self, selected: bool, palette: &Palette) -> Self {
        match (selected, palette.contrast) {
            (false, _) => self,
            (true, Some(colors)) => self.border_2().border_color(colors.highlight),
            (true, None) => self.bg(palette.well),
        }
    }

    /// In a contrast theme the design fills the row with highlight. Until its words take the text
    /// of highlight, a frame keeps them readable.
    fn when_row_selected(self, selected: bool, palette: &Palette) -> Self {
        match (selected, palette.contrast) {
            (false, _) => self,
            (true, Some(colors)) => self.border_2().border_color(colors.highlight),
            (true, None) => self.bg(palette.raise),
        }
    }

    fn when_section(self, section: bool, palette: &Palette) -> Self {
        if section {
            self.border_t_1().border_color(palette.rule)
        } else {
            self
        }
    }
}

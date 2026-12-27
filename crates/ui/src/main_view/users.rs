//! The page Users (`system-pages.md` 2.3): a title about the selected person, the commands, the
//! head with the totals and the ruler of memory, then the people and Windows.

use super::{
    MainView,
    grid::{self, Reads as _},
    pages::{M, button},
    shapes::{self, Drawn as _, Shapes as _},
    stops::frame,
};
use crate::direction::{Sides as _, h_flex};
use crate::{
    details::Cell,
    processes::Place,
    spoken,
    theme::{Palette, Tokens, TypeRole},
    users::{self, Kind, Line, MEMORY, NUMBER, Number, SIGNED_IN, Table, Who},
};
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, component::v_flex, div,
    prelude::FluentBuilder as _, px,
};
use tasklumen_core::model::Snapshot;

const R: f32 = 40.;
/// A person, Windows, and an app under a person (`system-pages.md` 2.3).
const ROW: f32 = 32.;
/// The value of memory before its ruler.
const VALUE: f32 = 72.;
/// Between the value and the ruler.
const RULER_GAP: f32 = 12.;
/// The indent of an app under its person.
const INDENT: f32 = 26.;

fn words(role: TypeRole) -> gpui_kit::Div {
    div()
        .font_family(role.family)
        .font_weight(role.weight)
        .text_size(role.size)
        .line_height(role.line)
}

/// A number at the end of its column; the highest is bold, a dash has its reason as tooltip. `said`
/// is for the screen reader.
fn number(
    id: &'static str,
    cell: &Cell,
    said: String,
    width: f32,
    top: bool,
    body: TypeRole,
    palette: &Palette,
) -> AnyElement {
    let face = words(body)
        .id(id)
        .a11y_cell(said)
        .w(px(width))
        .flex_none()
        .text_right()
        .whitespace_nowrap()
        .when(top, |face| face.font_weight(body.strong))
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

/// What all rows share: which of Signed in, Processor, Disk and Network have room, the ruler of
/// memory and its largest value, and who listens.
struct Shown {
    columns: [bool; 4],
    ruler: f32,
    top: f32,
    ear: grid::Ear,
}

impl MainView {
    pub(super) fn users_table(&self, snapshot: Option<&Snapshot>) -> Option<Table> {
        users::table(snapshot, &self.users, (self.utc_offset)(), &self.texts)
    }

    pub(super) fn users_page(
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
        let Some(table) = self.users_table(snapshot) else {
            // The table has the keyboard also while the people are read.
            return v_flex()
                .id("rows")
                .a11y_rows(word("nav-users"))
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
        let [signed_in, cpu, disk, net] = users::fit(room);
        let ruler = MEMORY - VALUE - RULER_GAP;

        // Disconnect and Sign out need the service of Tasklumen, which is not connected yet.
        let later = word("users-later");
        let person = table.lines.iter().find(|line| line.selected);
        let person = person.filter(|line| line.kind == Kind::Person);
        let commands = h_flex()
            .w_full()
            .ps(px(M))
            .pe(px(R))
            .pt(px(12.))
            .pb(px(16.))
            .gap(px(8.))
            .children(
                [
                    ("users-disconnect", "users-disconnect"),
                    ("users-sign-out", "users-sign-out"),
                ]
                .map(|(id, label)| {
                    let later = later.clone();
                    // "Disconnect, Sam": the name of the person is not on the button.
                    let said = match person {
                        Some(person) => spoken::both(&self.texts, &word(label), &person.name),
                        None => word(label),
                    };
                    button(id, word(label), false, false, palette)
                        .aria_label(said)
                        .aria_description(later.clone())
                        .tooltip(move |window, cx| shapes::tip(later.clone(), window, cx))
                }),
            );

        // The head: labels, the totals of the PC, and the ruler of memory in GB.
        let ear = self.ear(window);
        let total = |label: String, sum: String, width: f32| {
            let more = self.head_words(&ear, &label, Some(&sum), None);
            v_flex()
                .id(label.clone())
                .a11y_head(label.clone(), more)
                .w(px(width))
                .flex_none()
                .items_end()
                .child(words(small).text_color(palette.ink_2).child(label))
                .child(words(value).font_weight(value.strong).child(sum))
        };
        let scale = table.scale;
        let steps = (scale.top / scale.step).round().max(1.) as usize;
        let ticks = (0..=steps).map(|at| {
            let x = ruler * at as f32 / steps as f32;
            let label = format!("{}", (scale.step * at as f32 * 100.).round() / 100.);
            div()
                .absolute()
                .inset_s(px(x - 20.))
                .w(px(40.))
                .top(px(30.))
                .flex()
                .reading()
                .justify_center()
                .child(words(small).text_color(palette.ink_2).child(label))
        });
        let memory_head = h_flex()
            .w(px(MEMORY))
            .flex_none()
            .h_full()
            .band(palette)
            .child(total(word("users-memory"), table.totals[1].clone(), VALUE))
            .child(
                div()
                    .relative()
                    .ms(px(RULER_GAP))
                    .w(px(ruler))
                    .h_full()
                    .children(ticks),
            );
        let name = word("users-name");
        let count = self.head_words(&ear, &name, Some(&table.count), None);
        let heads = h_flex()
            .id("heads")
            .a11y_heads()
            .w_full()
            .h(px(64.))
            .ps(px(M))
            .pe(px(R))
            .items_end()
            .pb(px(8.))
            .border_b_1()
            .border_color(palette.rule_strong)
            .child(
                v_flex()
                    .id("head-name")
                    .a11y_head(name.clone(), count)
                    .flex_1()
                    .min_w_0()
                    .child(words(small).text_color(palette.ink_2).child(name))
                    .child(
                        words(value)
                            .text_color(palette.ink_2)
                            .child(table.count.clone()),
                    ),
            )
            .when(signed_in, |row| {
                row.child(
                    // No total: an empty line keeps the label level with the others.
                    v_flex()
                        .id("head-signed-in")
                        .a11y_head(word("users-signed-in"), None)
                        .w(px(SIGNED_IN))
                        .flex_none()
                        .ps(px(12.))
                        .child(
                            words(small)
                                .text_color(palette.ink_2)
                                .child(word("users-signed-in")),
                        )
                        .child(div().h(value.line)),
                )
            })
            .when(cpu, |row| {
                row.child(total(word("users-cpu"), table.totals[0].clone(), NUMBER))
            })
            .child(div().w(px(12.)).flex_none())
            .child(memory_head)
            .when(disk, |row| {
                row.child(total(word("users-disk"), table.totals[2].clone(), NUMBER))
            })
            .when(net, |row| {
                row.child(total(
                    word("users-network"),
                    table.totals[3].clone(),
                    NUMBER,
                ))
            });

        let shown = Shown {
            columns: [signed_in, cpu, disk, net],
            ruler,
            top: scale.top,
            ear,
        };
        let rows = table
            .lines
            .iter()
            .zip(users::places(&table.lines))
            .enumerate()
            .map(|(at, (line, place))| self.user_line(at, line, place, &shown, palette, cx))
            .collect::<Vec<_>>();
        let page = word("nav-users");
        let columns = 2 + shown.columns.iter().filter(|shown| **shown).count();

        v_flex()
            .id("rows")
            .a11y_rows(page.clone())
            .relative()
            .size_full()
            .items_s()
            .key_context(super::TABLE)
            .track_focus(&self.table_focus)
            .on_action(cx.listener(|this, _: &crate::Up, _, cx| this.step_user(-1, cx)))
            .on_action(cx.listener(|this, _: &crate::Down, _, cx| this.step_user(1, cx)))
            .on_action(cx.listener(|this, _: &crate::First, _, cx| {
                this.step_user(isize::MIN / 2, cx);
            }))
            .on_action(cx.listener(|this, _: &crate::Last, _, cx| {
                this.step_user(isize::MAX / 2, cx);
            }))
            .on_action(cx.listener(|this, _: &crate::Open, _, cx| this.open_user(true, cx)))
            .on_action(cx.listener(|this, _: &crate::Shut, _, cx| this.open_user(false, cx)))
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
            .child(
                v_flex()
                    .id("table")
                    .a11y_tree_grid(page, rows.len(), columns)
                    .w_full()
                    .flex_1()
                    .min_h_0()
                    .child(heads)
                    .child(
                        v_flex()
                            .id("users")
                            .w_full()
                            .flex_1()
                            .overflow_y_scroll()
                            .track_scroll(&self.page_scroll)
                            .children(rows),
                    ),
            )
            .into_any_element()
    }

    fn user_line(
        &self,
        at: usize,
        line: &Line,
        place: Place,
        shown: &Shown,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colours = palette.chosen(line.selected);
        let palette = &*colours;
        let Shown {
            columns: [signed_in, cpu, disk, net],
            ruler,
            top,
            ear,
        } = shown;
        let (signed_in, cpu, disk, net) = (*signed_in, *cpu, *disk, *net);
        let (ruler, top) = (*ruler, *top);
        let word = |id: &str| self.texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
        let said = |cell: &Cell, id: &str, column: Number| {
            ear.say(|texts| cell.said(&word(id), texts, |written| column.aloud(written, texts)))
        };
        // The selected row, which the reader follows, says all its values.
        let detail = ear.listens().then(|| line.detail(&self.texts)).flatten();
        let more = if line.selected {
            let mut parts: Vec<String> = detail.into_iter().collect();
            if let Some(cell) = line.signed_in.as_ref().filter(|_| signed_in) {
                let words = ear.say(|texts| cell.said("", texts, str::to_owned));
                parts.push(grid::named(
                    &word("users-signed-in"),
                    words,
                    cell.why.is_some(),
                ));
            }
            for (cell, id, column, shows) in [
                (&line.cpu, "users-cpu", Number::Cpu, cpu),
                (&line.memory, "users-memory", Number::Memory, true),
                (&line.disk, "users-disk", Number::Disk, disk),
                (&line.net, "users-network", Number::Net, net),
            ] {
                if shows {
                    let words = said(cell, id, column);
                    parts.push(grid::named(&word(id), words, cell.why.is_some()));
                }
            }
            self.row_words(ear, format!("{:?}", line.who), parts)
        } else {
            detail
        };
        let tokens = Tokens::get();
        let (body, small) = (tokens.role("body"), tokens.role("small"));
        let child = matches!(line.kind, Kind::App | Kind::More);
        let who = line.who;
        let bar = (line.gigabytes / top.max(f32::MIN_POSITIVE)).clamp(0., 1.) * ruler;
        let chevron = match line.open {
            Some(true) => "⌄",
            Some(false) => "›",
            None => "",
        };
        let name = h_flex()
            .id("name")
            .a11y_name(line.name.clone())
            .flex_1()
            .min_w_0()
            .gap(px(8.))
            .when(child, |name| name.ps(px(INDENT)))
            .child(
                words(body)
                    .w(px(16.))
                    .flex_none()
                    .text_color(palette.ink_2)
                    .child(chevron),
            )
            .child(
                words(body)
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .when(!child, |name| name.font_weight(body.strong))
                    .text_color(if line.kind == Kind::More {
                        palette.ink_2
                    } else {
                        palette.ink
                    })
                    .child(line.name.clone()),
            )
            .children(line.count.map(|count| {
                words(small)
                    .flex_none()
                    .text_color(palette.ink_2)
                    .child(count.to_string())
            }))
            .children(line.word.clone().map(|word| {
                words(small)
                    .flex_none()
                    .text_color(palette.ink_2)
                    .child(word)
            }));
        let memory = h_flex()
            .w(px(MEMORY))
            .flex_none()
            .h_full()
            .band(palette)
            .child(number(
                "memory",
                &line.memory,
                said(&line.memory, "users-memory", Number::Memory),
                VALUE,
                line.top[1],
                body,
                palette,
            ))
            .child(
                div()
                    .ms(px(RULER_GAP))
                    .w(px(ruler))
                    .h_full()
                    .flex()
                    .reading()
                    .items_center()
                    .border_s(px(1.))
                    .border_color(palette.rule_strong)
                    .child(
                        div()
                            .h(px(if child { 6. } else { 12. }))
                            .w(px(bar.max(if line.gigabytes > 0. { 1. } else { 0. })))
                            .quiet(
                                if child {
                                    palette.column_2
                                } else {
                                    palette.column
                                },
                                palette,
                            ),
                    ),
            );
        h_flex()
            .id(grid::row_id((line.kind, line.who, line.app)))
            .a11y_line(
                line.name.clone(),
                grid::Line {
                    at,
                    place,
                    selected: Some(line.selected),
                    open: line.open,
                    more,
                },
            )
            .w_full()
            .flex_none()
            .h(px(ROW))
            .ps(px(M - 24.))
            .pe(px(R))
            .relative()
            .chosen_row(line.selected, palette)
            .when(!child, |row| {
                row.cursor_pointer().pointed(Some(palette.hover), palette)
            })
            .child(name)
            .when(signed_in, |row| {
                let cell = line.signed_in.clone();
                row.child(
                    div()
                        .w(px(SIGNED_IN))
                        .flex_none()
                        .ps(px(12.))
                        .children(cell.map(|cell| {
                            number(
                                "signed-in",
                                &cell,
                                ear.say(|texts| cell.said("", texts, str::to_owned)),
                                SIGNED_IN - 12.,
                                false,
                                body,
                                palette,
                            )
                        })),
                )
            })
            .when(cpu, |row| {
                row.child(number(
                    "cpu",
                    &line.cpu,
                    said(&line.cpu, "users-cpu", Number::Cpu),
                    NUMBER,
                    line.top[0],
                    body,
                    palette,
                ))
            })
            .child(div().w(px(12.)).flex_none())
            .child(memory)
            .when(disk, |row| {
                row.child(number(
                    "disk",
                    &line.disk,
                    said(&line.disk, "users-disk", Number::Disk),
                    NUMBER,
                    line.top[2],
                    body,
                    palette,
                ))
            })
            .when(net, |row| {
                row.child(number(
                    "net",
                    &line.net,
                    said(&line.net, "users-network", Number::Net),
                    NUMBER,
                    line.top[3],
                    body,
                    palette,
                ))
            })
            .when(!child, |row| {
                row.on_click(cx.listener(move |this, _, window, cx| {
                    window.focus(&this.table_focus, cx);
                    this.choose_user(who, cx);
                }))
            })
            .children(line.selected.then(|| frame(&self.table_focus, palette)))
            .into_any_element()
    }

    /// A click selects a row; a click on the selected person opens or closes it.
    fn choose_user(&mut self, who: Who, cx: &mut Context<Self>) {
        let snapshot = self.latest();
        let (selected, mut open) = users::resolve(snapshot.as_deref(), &self.users);
        if selected == Some(who) && matches!(who, Who::Person(_)) {
            if let Some(at) = open.iter().position(|one| *one == who) {
                open.remove(at);
            } else {
                open.push(who);
            }
        }
        self.users = users::View {
            selected: Some(who),
            open,
            chosen: true,
        };
        cx.notify();
    }

    /// Moves the selection among the people and Windows.
    fn step_user(&mut self, by: isize, cx: &mut Context<Self>) {
        let snapshot = self.latest();
        let tops = users::tops(snapshot.as_deref());
        if tops.is_empty() {
            return;
        }
        let (selected, open) = users::resolve(snapshot.as_deref(), &self.users);
        let now = selected.and_then(|who| tops.iter().position(|one| *one == who));
        let last = tops.len() as isize - 1;
        let next = match now {
            Some(at) => (at as isize).saturating_add(by),
            None if by < 0 => last,
            None => 0,
        }
        .clamp(0, last) as usize;
        self.users = users::View {
            selected: Some(tops[next]),
            open,
            chosen: true,
        };
        cx.notify();
    }

    /// The arrows to the sides open and close the selected person.
    fn open_user(&mut self, open: bool, cx: &mut Context<Self>) {
        let snapshot = self.latest();
        let (selected, mut opened) = users::resolve(snapshot.as_deref(), &self.users);
        let Some(who @ Who::Person(_)) = selected else {
            return;
        };
        opened.retain(|one| *one != who);
        if open {
            opened.push(who);
        }
        self.users = users::View {
            selected,
            open: opened,
            chosen: true,
        };
        cx.notify();
    }
}

//! The page App history (`system-pages.md` 2.1): the title, the range and "Clear history", the
//! head, the apps with a ruler of their processor time, and since when anything is known.

use super::{
    MainView,
    grid::{self, Ear, Reads as _},
    pages::{M, button},
    settings::{segment, segments},
    startup_apps::cell,
};
use crate::direction::{Sides as _, h_flex};
use crate::{
    app_history::{self, Row},
    settings::Ask,
    spoken,
    theme::{Palette, Tokens, TypeRole},
};
use gpui_kit::{
    AnyElement, AppContext as _, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    Role, StatefulInteractiveElement as _, Styled as _, Window, component::v_flex, div,
    prelude::FluentBuilder as _, px,
};
use tasklumen_core::{history::Deletion, model::Page};

const R: f32 = 40.;
const ROW: f32 = 32.;
/// The columns after the name at 1120.
const CPU: f32 = 232.;
const IO: f32 = 117.;
const NET: f32 = 96.;
/// The name keeps at least this much.
const NAME: f32 = 250.;
/// The hours and minutes before the ruler.
const HOURS: f32 = 48.;
/// While the page is open, it asks again after so many seconds: today goes on.
const AGAIN_S: i64 = 60;

fn words(role: TypeRole) -> gpui_kit::Div {
    div()
        .font_family(role.family)
        .font_weight(role.weight)
        .text_size(role.size)
        .line_height(role.line)
}

impl MainView {
    /// Asks the history for the days of the chosen range, from a thread of its own, once the time of
    /// the PC is known. It asks again when a minute has passed, and when a deletion is done. An
    /// answer to an older question is dropped.
    pub(super) fn ask_app_history(&mut self, cx: &mut Context<Self>) {
        if self.page != Page::AppHistory {
            return;
        }
        let Some(now) = self.source.latest().map(|snapshot| snapshot.unix_s) else {
            return;
        };
        let erasing = self.history.state().erasing;
        let asked = &mut self.app_history;
        let stale = !self.paused
            && asked
                .asked_at
                .is_none_or(|at| !(at..at + AGAIN_S).contains(&now));
        if !asked.wanted && !stale && asked.erasing == erasing {
            return;
        }
        asked.wanted = false;
        asked.erasing = erasing;
        asked.asked += 1;
        asked.asked_at = Some(now);
        let (number, range) = (asked.asked, app_history::range(asked.days, now));
        let history = self.history.clone();
        cx.spawn(async move |this, cx| {
            let answer = cx
                .background_spawn(async move { history.apps(range) })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.app_history.asked == number {
                    this.app_history.answer = Some(answer);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Another range: the table is empty until its answer comes.
    pub(super) fn choose_range(&mut self, days: u32, cx: &mut Context<Self>) {
        let asked = &mut self.app_history;
        if asked.days == days {
            return;
        }
        asked.days = days;
        asked.answer = None;
        asked.wanted = true;
        self.ask_app_history(cx);
        cx.notify();
    }

    pub(super) fn app_history_page(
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
        let shown = app_history::page(
            &self.app_history,
            self.history.state().keep,
            (self.utc_offset)(),
            &self.texts,
        );
        // The network goes first, then what was read and written. The processor time never goes.
        let room = f32::from(window.viewport_size().width)
            - super::pages::list_width(window)
            - M
            - R
            - NAME
            - CPU;
        let io = room >= IO;
        let net = room >= IO + NET;

        let ranges = segments(palette)
            .id("history-ranges")
            .role(Role::RadioGroup)
            .aria_label(word("a11y-range"))
            .aria_size_of_set(shown.ranges.len())
            .children(
                shown
                    .ranges
                    .iter()
                    .enumerate()
                    .map(|(at, (days, name, chosen))| {
                        let (days, chosen) = (*days, *chosen);
                        let face =
                            segment(("history-range", at), name.clone(), chosen, true, palette);
                        if chosen {
                            face
                        } else {
                            face.on_click(
                                cx.listener(move |this, _, _, cx| this.choose_range(days, cx)),
                            )
                        }
                    }),
            );
        let clear = button(
            "history-clear",
            word("history-clear"),
            shown.can_clear,
            false,
            palette,
        );
        let clear = if shown.can_clear {
            clear.on_click(cx.listener(|this, _, window, cx| {
                this.ask_about_history(Ask::Delete(Deletion::All), window, cx);
            }))
        } else {
            clear
        };
        let commands = h_flex()
            .w_full()
            .ps(px(M))
            .pe(px(R))
            .pb(px(16.))
            .gap(px(12.))
            .child(ranges)
            .child(div().flex_1())
            .child(clear);

        let ear = self.ear(window);
        let head = |label: String, width: f32, sorted: Option<&'static str>| {
            let more = self.head_words(&ear, &label, None, sorted);
            words(small)
                .id(label.clone())
                .a11y_head(label.clone(), more)
                .w(px(width))
                .flex_none()
                .ps(px(16.))
                .text_color(palette.ink_2)
                .child(label)
        };
        let name = word("history-name");
        let count = Some(&*shown.count).filter(|count| !count.is_empty());
        let count = self.head_words(&ear, &name, count, None);
        let heads = h_flex()
            .id("heads")
            .a11y_heads()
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
                    .id("head-name")
                    .a11y_head(name.clone(), count)
                    .flex_1()
                    .min_w_0()
                    .child(words(small).text_color(palette.ink_2).child(name))
                    .child(
                        words(value)
                            .text_color(palette.ink_2)
                            .child(shown.count.clone()),
                    ),
            )
            .child(head(word("history-cpu"), CPU, Some("a11y-sorted")))
            .when(io, |row| row.child(head(word("history-io"), IO, None)))
            .when(net, |row| row.child(head(word("history-net"), NET, None)));

        let rows: Vec<AnyElement> = shown
            .rows
            .iter()
            .enumerate()
            .map(|(at, row)| {
                let line = grid::Line {
                    at,
                    place: grid::flat(at, shown.rows.len()),
                    selected: None,
                    open: None,
                    more: None,
                };
                app_history_row(line, row, [io, net], &ear, palette)
            })
            .collect();
        let lines = [shown.net_note.clone(), shown.since.clone()];
        let foot = v_flex()
            .w_full()
            .ps(px(M))
            .pe(px(R))
            .pt(px(16.))
            .pb(px(24.))
            .gap(px(4.))
            .children(shown.note.clone().map(|note| {
                words(body)
                    .id("note")
                    .a11y_words(note.clone())
                    .text_color(palette.ink_2)
                    .child(note)
            }))
            .children(lines.into_iter().flatten().enumerate().map(|(at, line)| {
                words(small)
                    .id(("line", at))
                    .a11y_words(line.clone())
                    .text_color(palette.ink_2)
                    .child(line)
            }));

        let column = v_flex()
            .size_full()
            .items_s()
            .child(
                words(title)
                    .id("title")
                    .a11y_title(word("nav-history"))
                    .w_full()
                    .ps(px(M))
                    .pe(px(R))
                    .pt(px(24.))
                    .pb(px(16.))
                    .child(word("nav-history")),
            )
            .child(commands)
            .child(
                v_flex()
                    .id("table")
                    .a11y_grid(
                        word("nav-history"),
                        rows.len(),
                        2 + usize::from(io) + usize::from(net),
                    )
                    .w_full()
                    .flex_1()
                    .min_h_0()
                    .child(heads)
                    .child(
                        v_flex()
                            .id("history")
                            .w_full()
                            .flex_1()
                            .overflow_y_scroll()
                            .track_scroll(&self.page_scroll)
                            .children(rows)
                            .child(foot),
                    ),
            );
        div()
            .relative()
            .size_full()
            .child(column)
            .children(self.history_question(palette, cx))
            .into_any_element()
    }
}

/// One app: its name, its processor time with a ruler, what it read and wrote, its network.
fn app_history_row(
    line: grid::Line,
    row: &Row,
    [io, net]: [bool; 2],
    ear: &Ear,
    palette: &Palette,
) -> AnyElement {
    let at = line.at;
    let body = Tokens::get().role("body");
    // Its dash explains itself in a sentence, without the name of the column.
    let net_said = ear.say(|texts| {
        row.net
            .said("", texts, |written| spoken::aloud(texts, written))
    });
    let ruler = CPU - 16. - HOURS - 8.;
    let filled = if row.share > 0. {
        (ruler * row.share).max(1.)
    } else {
        0.
    };
    h_flex()
        .id(("history-row", at))
        .a11y_line(row.name.clone(), line)
        .w_full()
        .flex_none()
        .h(px(ROW))
        .ps(px(M))
        .pe(px(R))
        .text_color(if row.rest { palette.ink_2 } else { palette.ink })
        .child(
            words(body)
                .id("name")
                .a11y_name(row.name.clone())
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .child(row.name.clone()),
        )
        .child(
            // The ruler has no text of its own.
            h_flex()
                .id("cpu")
                .a11y_cell(ear.say(|texts| spoken::time(texts, &row.cpu)))
                .w(px(CPU))
                .flex_none()
                .ps(px(16.))
                .gap(px(8.))
                .child(
                    words(body)
                        .w(px(HOURS))
                        .flex_none()
                        .text_right()
                        .child(row.cpu.clone()),
                )
                .child(
                    div().w(px(ruler)).h(px(8.)).flex_none().child(
                        div()
                            .h_full()
                            .w(px(filled))
                            .rounded(px(2.))
                            .bg(if row.rest {
                                palette.column_2
                            } else {
                                palette.column
                            }),
                    ),
                ),
        )
        .when(io, |line| {
            line.child(
                words(body)
                    .id("io")
                    .a11y_cell(ear.say(|texts| spoken::aloud(texts, &row.io)))
                    .w(px(IO))
                    .flex_none()
                    .ps(px(16.))
                    .child(row.io.clone()),
            )
        })
        .when(net, |line| {
            // A dash brings its reason; a number of the last row stays in `ink-2` like the row.
            line.child(if row.rest && row.net.why.is_none() {
                words(body)
                    .id("net")
                    .a11y_cell(net_said)
                    .w(px(NET))
                    .flex_none()
                    .ps(px(16.))
                    .child(row.net.text.clone())
                    .into_any_element()
            } else {
                cell(("history-net", at), &row.net, net_said, NET, body, palette)
            })
        })
        .into_any_element()
}

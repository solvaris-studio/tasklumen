//! The page Startup apps (`system-pages.md` 2.2): a title, the head, then the apps that start with
//! Windows and those that do not, each with its switch. The switch of an entry of the user works at
//! once, without a question: it can be turned back. An app of every user needs an administrator, so
//! the service of Tasklumen switches it (`service.md` 7.1).

use super::{
    MainView,
    grid::{self, Reads as _},
    pages::M,
    settings::{locked_switch, switch},
    shapes::{self, Shapes as _},
    stops::frame,
};
use crate::direction::{Sides as _, h_flex};
use crate::{
    admin::{self, Ask},
    details::Cell,
    processes::Place,
    startup_apps::{self, Page as List, Row},
    theme::{Palette, Tokens, TypeRole},
};
use gpui_kit::{
    AnyElement, Context, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Role,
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

/// A cell of words, cut with "…"; a dash has its reason as tooltip. `said` is for the screen reader.
pub(super) fn cell(
    id: impl Into<ElementId>,
    cell: &Cell,
    said: String,
    width: f32,
    body: TypeRole,
    palette: &Palette,
) -> AnyElement {
    let face = words(body)
        .id(id)
        .a11y_cell(said)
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

/// What all rows share: which columns have room, and who listens.
struct Shown {
    impact: bool,
    publisher: bool,
    ear: grid::Ear,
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
        let name = word("nav-startup");
        let page = v_flex()
            .id("rows")
            .a11y_rows(name.clone())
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
                .id("title")
                .a11y_title(text.clone())
                .w_full()
                .ps(px(M))
                .pe(px(R))
                .pt(px(24.))
                .pb(px(24.))
                .child(text)
        };
        let (heading_text, count, groups) = match startup_apps::page(&self.startup, &self.texts) {
            List::Reading(text) | List::Failed(text) | List::Nothing(text) => {
                return page.child(heading(text)).into_any_element();
            }
            List::Table {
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
        let count_words = self.head_words(&ear, &word("startup-name"), Some(&count), None);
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
                    .a11y_head(word("startup-name"), count_words)
                    .flex_1()
                    .min_w_0()
                    .child(
                        words(small)
                            .text_color(palette.ink_2)
                            .child(word("startup-name")),
                    )
                    .child(words(value).text_color(palette.ink_2).child(count)),
            )
            // Each group has the apps that slow the start the most at its top.
            .when(impact, |row| {
                row.child(head(word("startup-impact"), IMPACT, Some("a11y-sorted")))
            })
            .when(publisher, |row| {
                row.child(head(word("startup-publisher"), PUBLISHER, None))
            })
            .child(head(word("startup-starts"), STARTS, None));

        let shown = Shown {
            impact,
            publisher,
            ear,
        };
        let all: usize = groups.iter().map(|group| group.rows.len()).sum();
        let mut at = 0;
        let mut parts = Vec::with_capacity(groups.len());
        for group in &groups {
            let mut rows: Vec<AnyElement> = Vec::with_capacity(group.rows.len() + 1);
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
            for (in_group, row) in group.rows.iter().enumerate() {
                let place = grid::flat(in_group, group.rows.len());
                rows.push(self.startup_row(at, row, place, &shown, palette, cx));
                at += 1;
            }
            parts.push(
                v_flex()
                    // Not its number: the first group can be empty and gone.
                    .id(group.title.clone())
                    .a11y_group(group.title.clone(), group.rows.len())
                    .w_full()
                    .flex_none()
                    .children(rows),
            );
        }

        // In the room below the title: the rows stay where they are, also under a second click.
        let note = admin::note(&self.admin_now, admin::Kind::Startup, &self.texts);
        let note = self.startup.note.clone().or(note).map(|note| {
            words(small)
                .id("note")
                .a11y_words(note.clone())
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
            .child(
                v_flex()
                    .id("table")
                    .a11y_grid(name, all, 2 + usize::from(impact) + usize::from(publisher))
                    .w_full()
                    .flex_1()
                    .min_h_0()
                    .child(heads)
                    .child(
                        v_flex()
                            .id("startup")
                            .w_full()
                            .flex_1()
                            .overflow_y_scroll()
                            .track_scroll(&self.page_scroll)
                            .children(parts),
                    ),
            )
            .into_any_element()
    }

    fn startup_row(
        &self,
        at: usize,
        row: &Row,
        place: Place,
        shown: &Shown,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colours = palette.chosen(row.selected);
        let palette = &*colours;
        let tokens = Tokens::get();
        let (body, small) = (tokens.role("body"), tokens.role("small"));
        let word = |id: &str| self.texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
        let Shown {
            impact,
            publisher,
            ear,
        } = shown;
        let state = match row.on {
            Some(true) => word("startup-is-on"),
            Some(false) => word("startup-is-off"),
            None => crate::now::MISSING.to_owned(),
        };
        let state_said = if row.on.is_some() {
            state.clone()
        } else {
            word("startup-unknown")
        };
        // Why the switch cannot be used, or that Windows asks for an administrator, unless one has
        // approved already.
        let needs = row.locked.clone().or_else(|| {
            let asks = row.by_service && !self.admin_now.grant.is_live();
            // Only the ear gets this.
            (asks && ear.listens()).then(|| word("startup-asks"))
        });
        let said =
            |cell: &Cell, id: &str| ear.say(|texts| cell.said(&word(id), texts, str::to_owned));
        // The selected row, which the reader follows, says all its values.
        let more = if row.selected && ear.listens() {
            let mut parts: Vec<String> = row.kind.clone().into_iter().collect();
            for (cell, id, shows) in [
                (&row.impact, "startup-impact", *impact),
                (&row.publisher, "startup-publisher", *publisher),
            ] {
                if shows {
                    parts.push(grid::named(&word(id), said(cell, id), cell.why.is_some()));
                }
            }
            let name = word("startup-starts");
            parts.push(grid::named(&name, state_said.clone(), row.on.is_none()));
            parts.extend(needs.clone().filter(|needs| *needs != state_said));
            self.row_words(ear, format!("{} {:?}", row.key, row.on), parts)
        } else {
            row.kind.clone()
        };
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
            .id("switch")
            .debug_selector(|| format!("startup-switch-{}", row.name))
            .role(Role::Switch)
            .aria_label(ear.say(|texts| {
                let app = Value::Text(row.name.clone());
                let words = texts.text("startup-starts-with", &[("app", app)]);
                words.unwrap_or_default()
            }))
            .aria_disabled(row.locked.is_some())
            .when_some(row.on, |face, on| face.aria_toggled(on.into()))
            .when_some(needs, |face, needs| face.aria_description(needs))
            .w(px(STARTS))
            .flex_none()
            .ps(px(16.))
            .gap(px(10.))
            .child(track)
            .child(words(body).text_color(palette.ink_2).child(state));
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
            // A press that began on this row, or comes late from a reader, never reaches the next app.
            .id(grid::row_id(&row.key))
            .a11y_line(
                row.name.clone(),
                grid::Line {
                    at,
                    place,
                    selected: Some(row.selected),
                    open: None,
                    more,
                },
            )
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
                    .id("name")
                    .a11y_name(row.name.clone())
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
            .when(*impact, |line| {
                line.child(cell(
                    "impact",
                    &row.impact,
                    said(&row.impact, "startup-impact"),
                    IMPACT,
                    body,
                    palette,
                ))
            })
            .when(*publisher, |line| {
                line.child(cell(
                    "publisher",
                    &row.publisher,
                    said(&row.publisher, "startup-publisher"),
                    PUBLISHER,
                    body,
                    palette,
                ))
            })
            .child(
                div()
                    .id("starts")
                    .a11y_cell(state_said)
                    .flex_none()
                    .child(switch),
            )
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

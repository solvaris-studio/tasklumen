//! The command palette on the screen (`system-pages.md` 2.7): Ctrl+K, on every page. The keys stay in
//! the field: Up and Down choose, Enter carries out, Esc closes and the focus goes back.

use super::{
    MainView,
    grid::Reads as _,
    marked::marked,
    reach::Reach as _,
    shapes::{self, Drawn as _, Shapes as _},
    title_bar,
};
use crate::direction::{Sides as _, h_flex};
use crate::{
    palette::{self, Command, Does, Entry, Kind, Open},
    settings::Pause,
    theme::{Palette, Tokens},
};
use gpui_kit::{
    AnyElement, AppContext as _, Context, Entity, FontWeight, HighlightStyle,
    InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, Role, ScrollStrategy,
    StatefulInteractiveElement as _, Styled as _, UnderlineStyle, Window,
    component::{
        Icon, IconName, Sizable as _,
        input::{Enter, Escape, Input, InputEvent, InputState, MoveDown, MoveUp},
        v_flex,
    },
    div,
    prelude::FluentBuilder as _,
    px,
};
use std::time::Duration;
use tasklumen_core::model::{Page, RowRef, Speed};
use tasklumen_i18n::Value;

/// The height of an entry.
const ENTRY: f32 = 36.;
/// The height of a heading: 8 over its words and 4 under them.
const HEADING: f32 = 28.;
/// The screen reader says how many entries there are this long after the last key (`system-pages.md`
/// 6), so that it does not speak into the typing.
const TYPED: Duration = Duration::from_millis(500);

impl MainView {
    /// Ctrl+K: opens the palette, or closes it. Not over a question.
    pub(super) fn toggle_palette(
        &mut self,
        _: &crate::TogglePalette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.close_palette(window, cx) {
            return;
        }
        if self.asks() {
            return;
        }
        let _ = self.close_menu(window, cx);
        self.palette_return = window.focused(cx);
        self.palette = Some(Open::default());
        self.choose_first_entry();
        self.palette_field(window, cx).update(cx, |field, cx| {
            field.set_value("", window, cx);
            field.focus(window, cx);
        });
        cx.notify();
    }

    fn choose_first_entry(&mut self) {
        let list = self.palette_entries();
        if let Some(open) = &mut self.palette {
            open.choose_first(&list);
        }
    }

    /// The field of the palette, made the first time it opens.
    fn palette_field(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<InputState> {
        if let Some((field, _)) = &self.palette_field {
            return field.clone();
        }
        let hint = self.texts.text("palette-field", &[]).unwrap_or_default();
        let field = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let typed = cx.subscribe_in(&field, window, |this, field, event, _, cx| {
            if matches!(event, InputEvent::Change) {
                let query = field.read(cx).value().to_string();
                this.palette_typed(&query, cx);
            }
        });
        self.palette_field = Some((field.clone(), typed));
        field
    }

    /// Closes the palette; the focus goes back where it was. `false` if it was not open.
    pub(super) fn close_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.palette.take().is_none() {
            return false;
        }
        self.news.palette = None;
        self.news.typed = None;
        self.news.stale = true;
        let back = self
            .palette_return
            .take()
            .unwrap_or_else(|| self.focus.clone());
        window.focus(&back, cx);
        cx.notify();
        true
    }

    /// What was typed changed: the first entry is chosen again.
    pub(super) fn palette_typed(&mut self, query: &str, cx: &mut Context<Self>) {
        let snapshot = self.latest();
        if let Some(open) = &mut self.palette {
            open.typed(query, snapshot.as_deref(), &self.texts);
            self.choose_first_entry();
            self.palette_scroll.scroll_to_item(0);
            cx.notify();
            self.news.palette = None;
            self.news.typed = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(TYPED).await;
                let _ = this.update(cx, |this, cx| {
                    this.news.palette = Some(this.palette_found());
                    cx.notify();
                });
            }));
        }
    }

    /// What the screen reader says once nobody types any more: how many entries there are, and the
    /// first of them, or that there is none.
    fn palette_found(&self) -> String {
        let list = self.palette_entries();
        let query = self.palette.as_ref().map(|open| open.query.trim());
        let Some(first) = list.first() else {
            let typed = Value::Text(query.unwrap_or_default().to_owned());
            return self
                .texts
                .text("palette-nothing", &[("text", typed)])
                .unwrap_or_default();
        };
        let count = [("count", Value::Number(list.len() as f64))];
        let count = self.texts.text("find-entries", &count).unwrap_or_default();
        self.texts.head_and_text(count, self.entry_heard(first))
    }

    /// An entry for the screen reader: "Northwind Browser, 8.5 GB".
    fn entry_heard(&self, entry: &Entry) -> String {
        let Some(fact) = &entry.fact else {
            return entry.words.clone();
        };
        let args = [
            ("app", Value::Text(entry.words.clone())),
            ("value", Value::Text(fact.clone())),
        ];
        let heard = self.texts.text("a11y-column", &args);
        heard.unwrap_or_else(|| entry.words.clone())
    }

    pub(super) fn palette_entries(&self) -> Vec<Entry> {
        let Some(open) = &self.palette else {
            return Vec::new();
        };
        let now = palette::State {
            history: self.history.state().keep,
            paused: self.paused,
            records: !self.minute.can_begin(),
        };
        palette::entries(
            open,
            self.latest().as_deref(),
            &self.palette_last,
            now,
            &self.texts,
        )
    }

    fn palette_step(&mut self, by: isize, cx: &mut Context<Self>) {
        let list = self.palette_entries();
        if let Some(open) = &mut self.palette {
            open.choose_next(&list, by);
            self.palette_scroll
                .scroll_to_item(palette::place(&list, open.chosen));
            // The keyboard stays in the field, so the reader does not follow by itself.
            let chosen = list.get(open.chosen);
            self.news.typed = None;
            self.news.palette = chosen.map(|entry| self.entry_heard(entry));
            cx.notify();
        }
    }

    /// Carries out this entry, if it is still offered: another one can stand in its place by now. The
    /// palette closes first. An app is shown on Processes, selected, before one of its commands, so
    /// that its note and its question are seen there.
    pub(super) fn carry_out(&mut self, does: &Does, window: &mut Window, cx: &mut Context<Self>) {
        let mut list = self.palette_entries().into_iter();
        let Some(entry) = list.find(|entry| entry.on && entry.does == *does) else {
            return;
        };
        self.close_palette(window, cx);
        if palette::remembered(&entry.does) {
            self.palette_last.retain(|does| *does != entry.does);
            self.palette_last.insert(0, entry.does.clone());
            self.palette_last.truncate(palette::LAST);
        }
        let snapshot = self.latest();
        let offer = |id| self.offer(snapshot.as_deref(), RowRef::App(id));
        match entry.does {
            Does::Show(id) => self.show_app(id, window, cx),
            Does::AskToClose(id) => {
                if let Some(offer) = offer(id) {
                    self.show_app(id, window, cx);
                    self.ask_to_close(&offer.target);
                }
            }
            Does::End(id) => {
                if let Some(offer) = offer(id) {
                    self.show_app(id, window, cx);
                    self.ask_before_end(offer.target, window, cx);
                }
            }
            Does::File(id) => {
                if let Some(offer) = offer(id) {
                    self.show_app(id, window, cx);
                    let shown = offer
                        .file
                        .as_deref()
                        .is_some_and(|file| self.actions.show_file(file).is_ok());
                    let app = tasklumen_i18n::Value::Text(offer.target.name.clone());
                    let failed = || self.texts.text("file-failed", &[("app", app)]);
                    let note = (!shown).then(failed).flatten();
                    self.set_note(note);
                }
            }
            Does::Find(typed) => self.find_at_once(&typed, window, cx),
            Does::Page(page) => self.open_page(self.entry_page(page), window, cx),
            Does::Command(Command::PauseHour) => self.pause_history(Pause::Hour, cx),
            Does::Command(Command::PauseTomorrow) => self.pause_history(Pause::Tomorrow, cx),
            Does::Command(Command::SaveCopy) => {
                self.open_page(Page::Settings, window, cx);
                self.save_copy(cx);
            }
            Does::Command(Command::Measure) => self.measure_now(&crate::Measure, window, cx),
            Does::Command(Command::Pause) => self.choose_speed(Speed::Paused, cx),
            Does::Command(Command::GoOn) => self.go_on(cx),
            Does::Command(Command::Record) => self.record_minute(cx),
            Does::Service(name) => {
                self.open_page(Page::Services, window, cx);
                self.service = Some(name);
            }
        }
        cx.notify();
    }

    /// Opens Processes with the app selected and in view. A filter that hides it is cleared.
    pub(super) fn show_app(
        &mut self,
        id: tasklumen_core::model::GroupId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_page(Page::Processes, window, cx);
        let app = RowRef::App(id);
        let place = |view: &Self| {
            view.current_table()
                .and_then(|table| table.rows.iter().position(|row| row.id == Some(app)))
        };
        if place(self).is_none() && !self.table.filter.is_empty() {
            self.search
                .update(cx, |search, cx| search.clean(window, cx));
            self.filter(String::new(), cx);
        }
        self.select(Some(app));
        if let Some(at) = place(self) {
            self.scroll.scroll_to_item(at, ScrollStrategy::Nearest);
        }
    }

    /// The palette over everything below the title bar, `min(560, window - 48)` wide, 8 under it.
    pub(super) fn palette_overlay(
        &self,
        palette: &Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let open = self.palette.as_ref()?;
        let (field, _) = self.palette_field.as_ref()?;
        let list = self.palette_entries();
        let tokens = Tokens::get();
        let (body, small) = (tokens.role("body"), tokens.role("small"));
        let word = |id: &str| self.texts.text(id, &[]).unwrap_or_default();
        let chosen = open.place(&list);
        let field = h_flex()
            .h(px(40.))
            .ps(px(10.))
            .pe(px(10.))
            .gap(px(8.))
            .rounded(px(4.))
            .id("palette-field")
            .field(true, palette)
            .text_color(palette.ink_2)
            .child(Icon::new(IconName::Search).small())
            .child(
                div().flex_1().min_w_0().child(
                    Input::new(field)
                        .appearance(false)
                        .aria_label(word("palette-field")),
                ),
            )
            .child(
                div()
                    .font_family(small.family)
                    .text_size(small.size)
                    .text_color(palette.ink_3)
                    .child(word("palette-esc")),
            );
        let query = open.query.trim();
        let below = if list.is_empty() && !query.is_empty() {
            let nothing = self
                .texts
                .text(
                    "palette-nothing",
                    &[("text", tasklumen_i18n::Value::Text(query.to_owned()))],
                )
                .unwrap_or_default();
            v_flex()
                .px(px(12.))
                .py(px(8.))
                .gap(px(4.))
                .font_family(body.family)
                .text_size(body.size)
                .child(
                    div()
                        .id("palette-nothing")
                        .a11y_words(nothing.clone())
                        .text_color(palette.ink)
                        .child(nothing),
                )
                .child(
                    div()
                        .id("palette-what")
                        .a11y_words(word("palette-what"))
                        .font_family(small.family)
                        .text_size(small.size)
                        .text_color(palette.ink_2)
                        .child(word("palette-what")),
                )
                .into_any_element()
        } else {
            // A heading over the first entry of each part.
            let mut rows: Vec<AnyElement> = Vec::new();
            for (at, entry) in list.iter().enumerate() {
                if at == 0 || list[at - 1].heading != entry.heading {
                    rows.push(
                        div()
                            .id(("palette-heading", at))
                            .a11y_words(word(entry.heading.key()))
                            .h(px(HEADING))
                            .flex_none()
                            .flex()
                            .reading()
                            .items_end()
                            .ps(px(12.))
                            .pb(px(4.))
                            .font_family(small.family)
                            .text_size(small.size)
                            .text_color(palette.ink_2)
                            .child(word(entry.heading.key()))
                            .into_any_element(),
                    );
                }
                rows.push(self.palette_row(at, entry, Some(at) == chosen, palette, cx));
            }
            v_flex()
                .id("palette-list")
                .role(Role::ListBox)
                .aria_label(word("palette-field"))
                .aria_size_of_set(list.len())
                .max_h(px(ENTRY * palette::SHOWN as f32 + HEADING * 2.))
                .overflow_y_scroll()
                .track_scroll(&self.palette_scroll)
                .children(rows)
                .into_any_element()
        };
        let width = (window.viewport_size().width - px(48.)).min(px(560.));
        // The colour of shadows at this strength, light or dark (`system.md` 3 and 4.4).
        let shade = |light: f32, dark: f32| {
            let mut color = palette.shadow;
            color.a *= if palette.dark { dark } else { light };
            color
        };
        let panel = v_flex()
            .id("palette")
            .role(Role::Dialog)
            .aria_label(word("palette-field"))
            .w(width)
            .p(px(8.))
            .gap(px(4.))
            .rounded(px(8.))
            .bg(palette.raise)
            .border_1()
            .border_color(palette.rule_strong)
            // The shadow of a dialog: 0, 24, 48. A contrast theme has none.
            .when(palette.contrast.is_none(), |panel| {
                panel.shadow(vec![gpui_kit::BoxShadow {
                    color: shade(0.24, 0.5),
                    offset: gpui_kit::point(px(0.), px(24.)),
                    blur_radius: px(48.),
                    spread_radius: px(0.),
                    inset: false,
                }])
            })
            // The field has the keyboard; these keys are the palette's, not the field's.
            .capture_action(cx.listener(|this, _: &MoveUp, _, cx| {
                this.palette_step(-1, cx);
                cx.stop_propagation();
            }))
            .capture_action(cx.listener(|this, _: &MoveDown, _, cx| {
                this.palette_step(1, cx);
                cx.stop_propagation();
            }))
            .capture_action(cx.listener(|this, _: &Enter, window, cx| {
                let chosen = this.palette.as_ref().and_then(|open| open.does.clone());
                if let Some(does) = chosen {
                    this.carry_out(&does, window, cx);
                }
                cx.stop_propagation();
            }))
            .capture_action(cx.listener(|this, _: &Escape, window, cx| {
                this.close_palette(window, cx);
                cx.stop_propagation();
            }))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(field)
            .child(below);
        Some(
            div()
                .absolute()
                .top(px(title_bar::HEIGHT))
                .inset_s(px(0.))
                .inset_e(px(0.))
                .bottom_0()
                .flex()
                .reading()
                .justify_center()
                .items_start()
                .pt(px(8.))
                .bg(shapes::scrim(shade(0.32, 0.56), palette))
                // A screen reader does not press through it either.
                .occlude()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, window, cx| {
                        this.close_palette(window, cx);
                    }),
                )
                .child(panel)
                .into_any_element(),
        )
    }

    /// One entry: the bar of the chosen one, icon 16, the words with what was typed in 700, and
    /// a fact at the end.
    fn palette_row(
        &self,
        at: usize,
        entry: &Entry,
        chosen: bool,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (around, colours) = (palette, palette.chosen(chosen));
        let palette = &*colours;
        let tokens = Tokens::get();
        let (body, small) = (tokens.role("body"), tokens.role("small"));
        let icon = match entry.kind {
            Kind::Find => IconName::Search,
            Kind::App => IconName::Frame,
            Kind::Ask => IconName::WindowClose,
            Kind::End => IconName::CircleX,
            Kind::File => IconName::FolderOpen,
            Kind::Page => IconName::PanelLeft,
            Kind::Command => IconName::Settings,
            Kind::Service => IconName::Settings2,
        };
        let icon_ink = if !entry.on {
            palette.ink_off
        } else if entry.kind == Kind::End {
            palette.critical
        } else {
            palette.ink_2
        };
        // What was typed: 700, and in the chosen entry with a line of 1 px under it.
        let marks: Vec<_> = entry
            .typed
            .clone()
            .into_iter()
            .map(|typed| {
                (
                    typed,
                    HighlightStyle {
                        font_weight: Some(FontWeight::BOLD),
                        underline: chosen.then_some(UnderlineStyle {
                            thickness: px(1.),
                            color: Some(palette.ink),
                            wavy: false,
                        }),
                        ..HighlightStyle::default()
                    },
                )
            })
            .collect();
        // An entry that does something else is another one, also in the same place: a press that
        // began on the one that was there does not carry it out.
        let does = entry.does.clone();
        let row = h_flex()
            .id(gpui_kit::ElementId::Name(
                format!("palette-entry {does:?}").into(),
            ))
            .debug_selector(move || format!("palette-entry-{at}"))
            .role(Role::ListBoxOption)
            .aria_label(self.entry_heard(entry))
            .aria_selected(chosen)
            .aria_disabled(!entry.on)
            .aria_position_in_set(at)
            .h(px(ENTRY))
            .flex_none()
            .pe(px(12.))
            .gap(px(12.))
            .rounded(px(4.))
            .font_family(body.family)
            .text_size(body.size)
            .text_color(if entry.on {
                palette.ink
            } else {
                palette.ink_off
            })
            .child(div().w(px(3.)).h(px(16.)).rounded(px(2.)).bg(if chosen {
                palette.accent
            } else {
                gpui_kit::transparent_black()
            }))
            .child(Icon::new(icon).size(px(16.)).ink_inside(icon_ink, palette))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .child(marked(entry.words.clone(), marks)),
            )
            .children(entry.fact.clone().map(|fact| {
                div()
                    .font_family(small.family)
                    .text_size(small.size)
                    .ink_inside(palette.ink_3, palette)
                    .child(fact)
            }));
        let row = if chosen {
            row.bg(palette.hover_raise)
        } else {
            row
        };
        if entry.on {
            row.in_reach_of(&self.palette_scroll)
                .cursor_pointer()
                .pointed_face(Some(palette.hover_raise), around)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.carry_out(&does, window, cx);
                }))
                .into_any_element()
        } else {
            row.into_any_element()
        }
    }
}

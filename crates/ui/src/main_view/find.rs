//! The page Find on the screen (`system-pages.md` 2.6): one field for a file, a folder or a port,
//! then who uses it. It stands behind Processes, which stays selected.

use super::{
    IN_BROWSER, MainView,
    grid::{self, Reads as _},
    pages::{M, button},
    paragraph,
    shapes::{self, Drawn as _, Shapes as _},
    stops::{Stop as _, frame},
};
use crate::direction::{Sides as _, h_flex};
use crate::{
    find::{self, Asked, Cell, Column, Meaning, Search, Shown, Table, What},
    processes,
    theme::{Palette, Tokens, TypeRole},
};
use gpui_kit::{
    AnyElement, AppContext as _, ClipboardItem, Context, Entity, ExternalPaths, Focusable as _,
    InteractiveElement as _, IntoElement, ParentElement as _, PathPromptOptions, Role,
    ScrollStrategy, StatefulInteractiveElement as _, Styled as _, Window,
    component::{
        Icon, IconName, Sizable as _,
        input::{Input, InputEvent, InputState},
        v_flex,
    },
    div,
    prelude::FluentBuilder as _,
    px, uniform_list,
};
use std::rc::Rc;
use tasklumen_core::model::{Consumer, Page, ProcId, Query, RowRef, Snapshot};

const R: f32 = 40.;
const ROW: f32 = 32.;
/// Between two columns.
const GAP: f32 = 16.;
/// The longest line of words.
const LINE: f32 = 560.;

fn words(role: TypeRole) -> gpui_kit::Div {
    div()
        .font_family(role.family)
        .font_weight(role.weight)
        .text_size(role.size)
        .line_height(role.line)
}

/// A cell, cut with "…" if it is too long. Its tooltip has the whole, or why there is nothing.
fn cell(column: Column, cell: &Cell, body: TypeRole, palette: &Palette) -> AnyElement {
    let quiet = matches!(column, Column::Uses | Column::User | Column::Protocol);
    words(body)
        .id(column.label())
        .a11y_cell(cell.heard())
        .w(px(column.width()))
        .flex_none()
        .ps(px(GAP))
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .when(column == Column::Pid, |face| face.text_right())
        .text_color(if quiet || cell.missing {
            palette.ink_2
        } else {
            palette.ink
        })
        .child(cell.text.clone())
        .when_some(cell.tip.clone(), |face, tip| {
            face.tooltip(move |window, cx| shapes::tip(tip.clone(), window, cx))
        })
        .into_any_element()
}

impl MainView {
    /// The field, made when the page is first opened.
    fn find_field(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<InputState> {
        if let Some((field, _)) = &self.find_field {
            return field.clone();
        }
        let hint = self.texts.text("find-field", &[]).unwrap_or_default();
        let field = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let typed = cx.subscribe_in(&field, window, |this, field, event, window, cx| {
            let typed = field.read(cx).value().to_string();
            match event {
                InputEvent::PressEnter { .. } => this.find(&typed, false, window, cx),
                // An emptied field is a new start. Nothing is looked for while somebody types. The field
                // reports a change after Enter too, although its text is still the same.
                InputEvent::Change => {
                    let wrong = matches!(&this.find.what, What::Neither(wrong) if *wrong != typed);
                    if typed.is_empty() || wrong {
                        this.forget_find();
                        cx.notify();
                    }
                }
                _ => {}
            }
        });
        self.find_field = Some((field.clone(), typed));
        field
    }

    /// The page opens empty, with the keyboard in its field.
    pub(super) fn enter_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.find_field(window, cx).update(cx, |field, cx| {
            field.set_value("", window, cx);
            field.focus(window, cx);
        });
    }

    /// Stops the search and forgets what was looked for.
    pub(super) fn forget_find(&mut self) {
        if let What::Path(Search { id: Some(id), .. }) = &self.find.what {
            self.source.cancel(*id);
        }
        self.find = Asked::default();
        self.news.found = false;
        self.demand();
    }

    /// Opens the page and looks for this at once: from the palette, or for a dropped file.
    pub(super) fn find_at_once(
        &mut self,
        typed: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_page(Page::Ports, window, cx);
        self.find_typed(typed, window, cx);
    }

    /// Writes this into the field and looks for it.
    fn find_typed(&mut self, typed: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.find_field(window, cx)
            .update(cx, |field, cx| field.set_value(typed, window, cx));
        self.find(typed, false, window, cx);
    }

    /// Looks for what was typed. `network_ok`: the user agreed to ask another computer, for this
    /// one search.
    pub(super) fn find(
        &mut self,
        typed: &str,
        network_ok: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.forget_find();
        self.set_note(None);
        let what = match find::meaning(typed) {
            Meaning::Nothing => What::Nothing,
            Meaning::Neither => What::Neither(typed.to_owned()),
            Meaning::Port(port) => What::Port(port),
            Meaning::Path(path) => {
                let query = Query::FileLockers {
                    path: path.clone(),
                    network_ok,
                    below: true,
                };
                let id = self.source.request(Consumer::Window, query);
                What::Path(Search::new(path, network_ok, id))
            }
        };
        // The list gets the keyboard, and also the question about another computer.
        if matches!(what, What::Port(_) | What::Path(_)) {
            window.focus(&self.table_focus, cx);
        }
        self.find = Asked::new(what);
        self.show_what_follows();
        self.demand();
        self.take_find();
        cx.notify();
    }

    /// Keeps the answers that came, and selects the first row once. Called whenever the source has
    /// news.
    pub(super) fn take_find(&mut self) {
        if self.page != Page::Ports {
            return;
        }
        let snapshot = self.latest();
        if let What::Path(search) = &mut self.find.what
            && let Some(id) = search.id
            && let Some(answer) = self.source.take(id)
        {
            search.take(answer, snapshot.as_deref());
            self.demand();
        }
        if self.find.fresh {
            let shown = find::page(&self.find, snapshot.as_deref(), &self.texts);
            self.find.settle(&shown);
        }
    }

    /// "Stop looking": what was found so far stays.
    fn stop_find(&mut self, cx: &mut Context<Self>) {
        if let What::Path(search) = &mut self.find.what
            && let Some(id) = search.id.take()
        {
            self.source.cancel(id);
            search.stopped = true;
            search.result.get_or_insert_with(|| Ok(Default::default()));
            self.take_find();
            cx.notify();
        }
    }

    /// "Do not look": nothing was asked, and the path stays in the field.
    fn leave_server(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.forget_find();
        self.find_field(window, cx)
            .update(cx, |field, cx| field.focus(window, cx));
        cx.notify();
    }

    /// Esc, the arrow, Alt+Left and the back button of the mouse. `false` if another page is open.
    pub(super) fn leave_find(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.page != Page::Ports {
            return false;
        }
        self.open_page(Page::Processes, window, cx);
        true
    }

    /// Esc on this page: one step back, from the question about another computer, from a search
    /// that runs, then to Processes. `false` if another page is open.
    pub(super) fn cancel_find(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.page != Page::Ports {
            return false;
        }
        let shown = self.shown_find();
        if shown.server.is_some() {
            self.leave_server(window, cx);
        } else if shown.looking {
            self.stop_find(cx);
        } else {
            self.leave_find(window, cx);
        }
        true
    }

    /// Windows asks for a file or a folder; the search starts with the answer.
    fn choose_path(&mut self, folder: bool, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: !folder,
            directories: folder,
            multiple: false,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            let _ = this.update_in(cx, |this, window, cx| {
                if let Some(path) = paths.first().and_then(|path| path.to_str())
                    && this.page == Page::Ports
                {
                    this.find_typed(path, window, cx);
                }
            });
        })
        .detach();
    }

    /// A file or a folder that was dropped on Processes or on this page.
    pub(super) fn drop_paths(
        &mut self,
        paths: &ExternalPaths,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.question.is_some() {
            return;
        }
        if let Some(path) = paths.paths().first().and_then(|path| path.to_str()) {
            self.find_at_once(path, window, cx);
        }
    }

    pub(super) fn shown_find(&self) -> Shown {
        find::page(&self.find, self.latest().as_deref(), &self.texts)
    }

    /// The app of this process, to be asked to close, and the process itself, to be ended: another
    /// process of the app may have nothing to do with the file.
    fn find_targets(
        &self,
        id: ProcId,
        snapshot: Option<&Snapshot>,
    ) -> Option<(processes::Target, processes::Target)> {
        let group = snapshot?.procs.data.value()?.get(id)?.group;
        Some((
            processes::target(snapshot, RowRef::App(group), &self.texts)?,
            processes::target(snapshot, RowRef::Process(id), &self.texts)?,
        ))
    }

    /// Opens Details with this process selected and in view.
    pub(super) fn show_process(&mut self, id: ProcId, window: &mut Window, cx: &mut Context<Self>) {
        if !self.table.filter.is_empty() {
            self.search
                .update(cx, |search, cx| search.clean(window, cx));
            self.filter(String::new(), cx);
        }
        self.open_page(Page::Details, window, cx);
        self.details.selected = Some(id);
        let snapshot = self.latest();
        let place = self
            .details_table(snapshot.as_deref())
            .and_then(|table| table.rows.iter().position(|row| row.id == id));
        if let Some(place) = place {
            self.details_scroll
                .scroll_to_item(place, ScrollStrategy::Center);
        }
        self.demand();
        cx.notify();
    }

    pub(super) fn find_page(
        &self,
        snapshot: Option<&Snapshot>,
        palette: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tokens = Tokens::get();
        let (title, body, small) = (
            tokens.role("title"),
            tokens.role("body"),
            tokens.role("small"),
        );
        let shown = find::page(&self.find, snapshot, &self.texts);
        let word = |id: &str| self.texts.text(id, &[]).unwrap_or_else(|| id.to_owned());

        let back_tip = word("find-back");
        let back = div()
            .id("find-back")
            .role(Role::Button)
            .aria_label(word("find-back"))
            .absolute()
            .inset_s(px(M - 40.))
            .top(px(24.))
            .size(px(32.))
            .flex()
            .reading()
            .items_center()
            .justify_center()
            .rounded(px(4.))
            .cursor_pointer()
            .pointed_face(Some(palette.hover), palette)
            .tooltip(move |window, cx| shapes::tip(back_tip.clone(), window, cx))
            .child(
                Icon::new(crate::direction::back())
                    .size(px(16.))
                    .ink_inside(palette.ink, palette),
            )
            .stop(palette)
            .on_click(cx.listener(|this, _, window, cx| {
                this.leave_find(window, cx);
            }));
        let heading =
            words(title)
                .id("find-title")
                .a11y_title(shown.title.plain())
                .w_full()
                .ps(px(M))
                .pe(px(R))
                .pt(px(24.))
                .children(
                    shown.title.paragraphs.iter().map(|spans| {
                        div().child(paragraph(spans, title.strong, palette.rule_strong))
                    }),
                );

        let context = if shown.server.is_some() {
            super::QUESTION
        } else {
            super::TABLE
        };
        // The question about another computer has its reason with it, as every question.
        let asks = shown.server.as_ref().map(|_| {
            let notes: Vec<_> = shown.notes.iter().map(|note| note.plain()).collect();
            notes.join(" ")
        });
        let mut rest = v_flex()
            .id("find-rest")
            .role(if asks.is_some() {
                Role::AlertDialog
            } else {
                Role::Group
            })
            .aria_label(shown.title.plain())
            .when_some(asks, |rest, why| rest.aria_description(why))
            .w_full()
            .flex_1()
            .min_h_0()
            .items_s()
            .key_context(context)
            .track_focus(&self.table_focus)
            .on_action(cx.listener(|this, _: &crate::Up, _, cx| this.step_find(-1, cx)))
            .on_action(cx.listener(|this, _: &crate::Down, _, cx| this.step_find(1, cx)))
            .on_action(cx.listener(|this, _: &crate::PageUp, _, cx| this.step_find(-10, cx)))
            .on_action(cx.listener(|this, _: &crate::PageDown, _, cx| this.step_find(10, cx)))
            .on_action(cx.listener(|this, _: &crate::First, _, cx| {
                this.step_find(isize::MIN / 2, cx);
            }))
            .on_action(cx.listener(|this, _: &crate::Last, _, cx| {
                this.step_find(isize::MAX / 2, cx);
            }))
            .on_action(cx.listener(|this, _: &crate::EndTask, window, cx| {
                let snapshot = this.latest();
                let target = this
                    .shown_find()
                    .chosen()
                    .and_then(|id| this.find_targets(id, snapshot.as_deref()));
                if let Some((_, process)) = target {
                    this.ask_before_end(process, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &crate::Copy, _, cx| {
                let table = this.shown_find().table;
                let row = table
                    .as_ref()
                    .and_then(|table| table.rows.iter().find(|row| row.selected));
                if let Some(row) = row {
                    let cells = row.cells.iter().map(|cell| cell.text.as_str());
                    let line: Vec<&str> =
                        [row.name.text.as_str()].into_iter().chain(cells).collect();
                    let line = tasklumen_i18n::unmarked(&line.join("\t"));
                    cx.write_to_clipboard(ClipboardItem::new_string(line));
                }
            }))
            // Enter is the safe answer: nothing is asked of the other computer.
            .on_action(cx.listener(|this, _: &crate::Confirm, window, cx| {
                if this.shown_find().server.is_some() {
                    this.leave_server(window, cx);
                }
            }));
        if shown.start {
            rest = rest.child(self.find_hints(palette));
        }
        if shown.table.is_some() || shown.looking {
            rest = rest.child(self.find_commands(&shown, snapshot, palette, cx));
        }
        let rows = shown.table.is_some();
        if let Some(table) = shown.table {
            rest = rest.child(self.find_table(table, palette, window, cx));
        }
        rest = rest.child(
            v_flex()
                .flex_none()
                .max_w(px(LINE + M + R))
                .ps(px(M))
                .pe(px(R))
                .pt(px(if rows { 16. } else { 4. }))
                .pb(px(16.))
                .gap(px(8.))
                .children(shown.notes.into_iter().enumerate().map(|(at, note)| {
                    v_flex()
                        .id(("find-words", at))
                        .a11y_words(note.plain())
                        .children(note.head.map(|head| words(body).child(head)))
                        .child(words(body).text_color(palette.ink_2).child(note.text))
                })),
        );
        if let Some(server) = shown.server {
            let name = [("server", tasklumen_i18n::Value::Text(server))];
            let yes = self
                .texts
                .text("find-server-yes", &name)
                .unwrap_or_default();
            rest = rest.child(
                h_flex()
                    .ps(px(M))
                    .gap(px(8.))
                    .child(
                        button(
                            "find-server-no",
                            word("find-server-no"),
                            true,
                            true,
                            palette,
                        )
                        .h(px(36.))
                        .on_click(cx.listener(|this, _, window, cx| this.leave_server(window, cx))),
                    )
                    .child(
                        button("find-server-yes", yes, true, false, palette)
                            .h(px(36.))
                            .on_click(cx.listener(|this, _, window, cx| {
                                if let What::Path(search) = &this.find.what {
                                    let path = search.path.clone();
                                    this.find(&path, true, window, cx);
                                }
                            })),
                    ),
            );
        }
        let location = shown.location;
        if shown.again {
            rest = rest.child(
                h_flex()
                    .flex_none()
                    .ps(px(M))
                    .pb(px(24.))
                    .gap(px(8.))
                    .child(
                        button("find-again", word("find-again"), true, false, palette).on_click(
                            cx.listener(|this, _, window, cx| {
                                if let What::Path(search) = &this.find.what {
                                    let path = search.path.clone();
                                    this.find(&path, false, window, cx);
                                }
                            }),
                        ),
                    )
                    .children(location.map(|path| {
                        button("find-location", word("find-location"), true, false, palette)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let note = match this.actions.show_file(&path) {
                                    Ok(()) => None,
                                    Err(_) => this.texts.text("find-location-failed", &[]),
                                };
                                this.set_note(note);
                                cx.notify();
                            }))
                    }))
                    .children(self.note.clone().filter(|_| !rows).map(|note| {
                        words(small)
                            .id("find-note")
                            .a11y_words(note.clone())
                            .text_color(palette.ink_2)
                            .child(note)
                    })),
            );
        }

        v_flex()
            .relative()
            .size_full()
            .items_s()
            .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                this.drop_paths(paths, window, cx);
            }))
            .child(heading)
            .child(self.find_entry(shown.wrong, palette, window, cx))
            .child(rest)
            .child(back)
            .children(self.question(palette, cx))
            .into_any_element()
    }

    /// The field with what it was understood as, and the two buttons that ask Windows for a path.
    fn find_entry(
        &self,
        wrong: bool,
        palette: &Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let body = Tokens::get().role("body");
        let word = |id: &str| self.texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
        let field = self.find_field.as_ref().map(|(field, _)| field);
        let typed = field.map(|field| field.read(cx).value().to_string());
        let icon = match find::meaning(typed.as_deref().unwrap_or_default()) {
            Meaning::Nothing | Meaning::Neither => IconName::Search,
            Meaning::Port(_) => IconName::Network,
            Meaning::Path(path) if path.starts_with(r"\\") => IconName::Globe,
            Meaning::Path(path) if find::last_part(&path).contains('.') => IconName::File,
            Meaning::Path(_) => IconName::Folder,
        };
        let focused = field.is_some_and(|field| field.focus_handle(cx).is_focused(window));
        v_flex()
            .w_full()
            .ps(px(M))
            .pe(px(R))
            .pt(px(12.))
            .pb(px(16.))
            .gap(px(8.))
            .child(
                h_flex()
                    .w_full()
                    .gap(px(8.))
                    .child(
                        h_flex()
                            .flex_1()
                            .min_w_0()
                            .max_w(px(520.))
                            .h(px(32.))
                            .ps(px(10.))
                            .pe(px(4.))
                            .gap(px(8.))
                            .rounded(px(4.))
                            .id("find-field")
                            .field(focused, palette)
                            .text_color(palette.ink_2)
                            .child(Icon::new(icon).small())
                            .children(field.map(|field| {
                                div().flex_1().min_w_0().child(
                                    Input::new(field)
                                        .appearance(false)
                                        .cleanable(true)
                                        .role(Role::SearchInput)
                                        .aria_label(word("find-field")),
                                )
                            })),
                    )
                    .when(!IN_BROWSER, |entry| {
                        entry
                            .child(
                                button(
                                    "find-choose-file",
                                    word("find-choose-file"),
                                    true,
                                    false,
                                    palette,
                                )
                                .flex_none()
                                .on_click(cx.listener(
                                    |this, _, window, cx| {
                                        this.choose_path(false, window, cx);
                                    },
                                )),
                            )
                            .child(
                                button(
                                    "find-choose-folder",
                                    word("find-choose-folder"),
                                    true,
                                    false,
                                    palette,
                                )
                                .flex_none()
                                .on_click(cx.listener(
                                    |this, _, window, cx| {
                                        this.choose_path(true, window, cx);
                                    },
                                )),
                            )
                    }),
            )
            .when(wrong, |entry| {
                entry.child(
                    words(body)
                        .id("find-wrong")
                        .a11y_words(word("find-wrong"))
                        .child(word("find-wrong")),
                )
            })
            .into_any_element()
    }

    /// What can be typed, before anything was.
    fn find_hints(&self, palette: &Palette) -> AnyElement {
        let tokens = Tokens::get();
        let (body, small) = (tokens.role("body"), tokens.role("small"));
        let word = |id: &str| self.texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
        let hint = |icon: IconName, head: &'static str, text: &str| {
            h_flex()
                .id(head)
                .a11y_words(self.texts.head_and_text(word(head), word(text)))
                .items_start()
                .gap(px(12.))
                .child(
                    div()
                        .pt(px(2.))
                        .child(Icon::new(icon).size(px(16.)).text_color(palette.ink_2)),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(words(body).child(word(head)))
                        .child(words(body).text_color(palette.ink_2).child(word(text))),
                )
        };
        v_flex()
            .w_full()
            .max_w(px(LINE + M + R))
            .ps(px(M))
            .pe(px(R))
            .pt(px(4.))
            .gap(px(16.))
            .child(hint(
                IconName::File,
                "find-hint-file",
                "find-hint-file-what",
            ))
            .child(hint(
                IconName::Network,
                "find-hint-port",
                "find-hint-port-what",
            ))
            .child(
                words(small)
                    .id("find-not-kept")
                    .a11y_words(word("find-not-kept"))
                    .text_color(palette.ink_3)
                    .child(word("find-not-kept")),
            )
            .into_any_element()
    }

    /// "Ask to close", "End task" and "Show details" for the selected row, and "Stop looking" while
    /// more can come.
    fn find_commands(
        &self,
        shown: &Shown,
        snapshot: Option<&Snapshot>,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let small = Tokens::get().role("small");
        let word = |id: &str| self.texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
        let chosen = shown.chosen();
        let targets = chosen.and_then(|id| self.find_targets(id, snapshot));
        let windows = targets.as_ref().is_some_and(|(app, _)| app.windows);
        let ask = targets
            .as_ref()
            .map(|(app, _)| app.clone())
            .filter(|app| app.closable);
        let end = targets.map(|(_, process)| process).filter(|_| !windows);
        h_flex()
            .w_full()
            .flex_none()
            .flex_wrap()
            .ps(px(M))
            .pe(px(R))
            .pb(px(16.))
            .gap(px(8.))
            .child(
                button(
                    "find-ask",
                    word("processes-ask-close"),
                    ask.is_some(),
                    false,
                    palette,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(app) = &ask {
                        this.ask_to_close(app);
                        cx.notify();
                    }
                })),
            )
            // A part of Windows is not ended from here: the words stand where the button would.
            .child(if windows {
                words(small)
                    .id("find-windows")
                    .a11y_words(word("processes-part-of-windows"))
                    .h(px(32.))
                    .flex()
                    .reading()
                    .items_center()
                    .text_color(palette.ink_2)
                    .child(word("processes-part-of-windows"))
                    .into_any_element()
            } else {
                button(
                    "find-end",
                    word("processes-end"),
                    end.is_some(),
                    false,
                    palette,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    if let Some(end) = end.clone() {
                        this.ask_before_end(end, window, cx);
                    }
                }))
                .into_any_element()
            })
            .child(
                button(
                    "find-details",
                    word("menu-details"),
                    chosen.is_some(),
                    false,
                    palette,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    if let Some(id) = chosen {
                        this.show_process(id, window, cx);
                    }
                })),
            )
            .when(shown.looking, |row| {
                row.child(div().flex_1()).child(
                    button("find-stop", word("find-stop"), true, false, palette)
                        .on_click(cx.listener(|this, _, _, cx| this.stop_find(cx))),
                )
            })
            .children(self.note.clone().map(|note| {
                words(small)
                    .id("find-note")
                    .a11y_words(note.clone())
                    .text_color(palette.ink_2)
                    .child(note)
            }))
            .into_any_element()
    }

    /// The head and the rows, one grid for the screen reader. The list is only as high as its rows,
    /// so that the words about it stand right under it.
    fn find_table(
        &self,
        table: Table,
        palette: &Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tokens = Tokens::get();
        let (small, body, value) = (
            tokens.role("small"),
            tokens.role("body"),
            tokens.role("value"),
        );
        let word = |id: &str| self.texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
        let width =
            f32::from(window.viewport_size().width) - super::pages::list_width(window) - M - R;
        let columns = Column::fit(table.columns, width);
        let grid = v_flex()
            .id("find-table")
            .a11y_grid(word("nav-find"), table.rows.len(), columns.len() + 1)
            .w_full()
            .flex_shrink(1.)
            .min_h_0();
        // The selected row says its values too, each after the name of its column.
        let names: Vec<String> = table
            .columns
            .iter()
            .map(|column| word(column.label()))
            .collect();
        let head = h_flex()
            .id("find-heads")
            .a11y_heads()
            .w_full()
            .flex_none()
            .h(px(56.))
            .ps(px(M))
            .pe(px(R))
            .items_start()
            .border_b_1()
            .border_color(palette.rule_strong)
            .child(
                v_flex()
                    .id("find-app")
                    .a11y_head(word("find-app"), Some(table.count.clone()))
                    .flex_1()
                    .min_w_0()
                    .pt(px(8.))
                    .child(
                        words(small)
                            .text_color(palette.ink_2)
                            .child(word("find-app")),
                    )
                    .child(words(value).child(table.count.clone())),
            )
            .children(columns.iter().map(|column| {
                words(small)
                    .id(column.label())
                    .a11y_head(word(column.label()), None)
                    .w(px(column.width()))
                    .flex_none()
                    .ps(px(GAP))
                    .pt(px(8.))
                    .text_color(palette.ink_2)
                    .when(*column == Column::Pid, |head| head.text_right())
                    .child(word(column.label()))
            }));

        let height = ROW * table.rows.len() as f32;
        let table = Rc::new(table);
        let drawn = table.clone();
        let view = cx.entity().downgrade();
        let colours = palette.clone();
        let focus = self.table_focus.clone();
        let texts = self.texts.clone();
        let list = uniform_list("find", table.rows.len(), move |range, _, _| {
            let palette = &colours;
            range
                .map(|at| {
                    let row = &drawn.rows[at];
                    let colours = palette.chosen(row.selected);
                    let palette = &*colours;
                    let (key, view) = (row.key, view.clone());
                    let cells = drawn
                        .columns
                        .iter()
                        .zip(&row.cells)
                        .filter(|(column, _)| columns.contains(column))
                        .map(|(column, value)| cell(*column, value, body, palette));
                    let name = words(body)
                        .id("app")
                        .a11y_name(row.name.heard())
                        .flex_none()
                        .max_w_full()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .when(row.selected, |name| name.font_weight(body.strong))
                        .when(row.name.missing, |name| name.text_color(palette.ink_2))
                        .child(row.name.text.clone())
                        .when_some(row.name.tip.clone(), |name, tip| {
                            name.tooltip(move |window, cx| shapes::tip(tip.clone(), window, cx))
                        });
                    // The chosen row is the active one. Marked as chosen, it would lose its press:
                    // Windows offers a row either to be pressed or to be chosen.
                    let said = grid::Line {
                        at,
                        place: grid::flat(at, drawn.rows.len()),
                        selected: None,
                        open: None,
                        more: Some(row.heard(&names, &texts)),
                    };
                    let line = h_flex().id(at).a11y_line(row.name.heard(), said);
                    let line = if row.selected {
                        line.aria_active_descendant()
                    } else {
                        line
                    };
                    line.w_full()
                        .h(px(ROW))
                        .ps(px(M))
                        .pe(px(R))
                        .relative()
                        .chosen_row(row.selected, palette)
                        .pointed(Some(palette.hover), palette)
                        .child(
                            h_flex()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .gap(px(8.))
                                .child(name)
                                .children(row.detail.clone().map(|detail| {
                                    let tip = detail.clone();
                                    words(small)
                                        .id("detail")
                                        .a11y_words(detail.clone())
                                        .flex_1()
                                        .min_w_0()
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .text_ellipsis()
                                        .text_color(palette.ink_3)
                                        .child(detail)
                                        .tooltip(move |window, cx| {
                                            shapes::tip(tip.clone(), window, cx)
                                        })
                                })),
                        )
                        .children(cells)
                        .on_click(move |_, window, cx| {
                            let _ = view.update(cx, |this, cx| {
                                window.focus(&this.table_focus, cx);
                                this.find.selected = Some(key);
                                this.find.fresh = false;
                                cx.notify();
                            });
                        })
                        .children(row.selected.then(|| frame(&focus, palette)))
                })
                .collect()
        })
        .track_scroll(&self.find_scroll)
        .w_full()
        .h(px(height))
        .flex_shrink(1.)
        .min_h_0();
        grid.child(head).child(list).into_any_element()
    }

    /// Moves the selection by this many rows, and keeps it in view.
    fn step_find(&mut self, by: isize, cx: &mut Context<Self>) {
        let Some(table) = self.shown_find().table else {
            return;
        };
        let last = table.rows.len() as isize - 1;
        let now = table.rows.iter().position(|row| row.selected);
        let next = match now {
            Some(at) => (at as isize).saturating_add(by),
            None if by < 0 => last,
            None => 0,
        }
        .clamp(0, last) as usize;
        self.find.selected = Some(table.rows[next].key);
        self.find.fresh = false;
        self.find_scroll
            .scroll_to_item(next, ScrollStrategy::Nearest);
        cx.notify();
    }
}

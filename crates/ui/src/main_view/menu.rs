//! The menu of a row on Processes (`system.md` 6.2 and 10.6). What cannot be done for the
//! selected row is disabled, not hidden. It opens at the pointer, or under the row when the
//! keyboard opened it, and stays inside the window.

use super::{
    MainView,
    pages::M,
    shapes::{self, Drawn as _},
};
use crate::direction::{Sides as _, h_flex};
use crate::{
    Confirm, Down, First, Last, ShowMenu, Up,
    processes::{self, Offer},
    theme::{Palette, Tokens},
};
use gpui_kit::{
    AnyElement, Bounds, ClipboardItem, Context, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Point, Role, StatefulInteractiveElement as _, Styled as _, Window,
    anchored,
    component::{Icon, IconName, v_flex},
    deferred, div, point, px,
};
use std::{cell::Cell, rc::Rc};
use tasklumen_core::model::{Page, Refused, RowRef, Snapshot};

/// The name under which the keys of the menu are bound.
pub(crate) const MENU: &str = "Menu";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Entry {
    Ask,
    End,
    EndTree,
    Eco,
    File,
    Copy,
}

/// The entries in their order; `None` is a line between them.
const ENTRIES: [Option<Entry>; 8] = [
    Some(Entry::Ask),
    Some(Entry::End),
    Some(Entry::EndTree),
    None,
    Some(Entry::Eco),
    None,
    Some(Entry::File),
    Some(Entry::Copy),
];

/// An open menu.
pub(super) struct Open {
    at: Point<Pixels>,
    pub(super) offer: Offer,
    /// The entry that the keyboard is on, as a place in [`ENTRIES`].
    pub(super) chosen: Option<usize>,
}

/// The entry at this place; `None` for a line.
#[cfg(test)]
pub(super) fn entry_at(at: usize) -> Option<Entry> {
    ENTRIES.get(at).copied().flatten()
}

/// Where the selected row was drawn last, for the menu that the keyboard opens.
pub(super) type RowBounds = Rc<Cell<Option<Bounds<Pixels>>>>;

impl Entry {
    pub(super) fn enabled(self, offer: &Offer) -> bool {
        match self {
            Self::Ask => offer.target.closable,
            Self::End | Self::Copy => true,
            Self::EndTree => offer.tree.is_some(),
            Self::Eco => !offer.eco.is_empty(),
            Self::File => offer.file.is_some(),
        }
    }

    fn word(self, offer: &Offer) -> &'static str {
        match self {
            Self::Ask => "menu-ask-close",
            Self::End => "menu-end",
            Self::EndTree => "menu-end-tree",
            Self::Eco if offer.eco_on => "menu-efficiency-on",
            Self::Eco => "menu-efficiency-off",
            Self::File => "menu-file",
            Self::Copy => "menu-copy",
        }
    }

    fn keys(self) -> Option<&'static str> {
        match self {
            Self::End => Some("Delete"),
            Self::Copy => Some("Ctrl+C"),
            _ => None,
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::Ask => Icon::new(IconName::WindowClose),
            Self::End | Self::EndTree => Icon::new(IconName::CircleX),
            Self::Eco => crate::assets::leaf(),
            Self::File => Icon::new(IconName::FolderOpen),
            Self::Copy => Icon::new(IconName::Copy),
        }
    }
}

impl MainView {
    pub(super) fn offer(&self, snapshot: Option<&Snapshot>, selected: RowRef) -> Option<Offer> {
        processes::offer(snapshot, selected, self.actions.own(), &self.texts)
    }

    /// Opens the menu for what is selected, at this point of the window.
    pub(super) fn open_menu(
        &mut self,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let snapshot = self.latest();
        let offer = self
            .table
            .selected
            .and_then(|selected| self.offer(snapshot.as_deref(), selected));
        if let Some(offer) = offer {
            self.menu = Some(Open {
                at,
                offer,
                chosen: None,
            });
            window.focus(&self.menu_focus, cx);
            cx.notify();
        }
    }

    /// Shift+F10: under the selected row, with the keyboard on the first entry that can be used.
    pub(super) fn menu_from_keys(
        &mut self,
        _: &ShowMenu,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.question.is_some() {
            return;
        }
        let at = self.row_bounds.get().map_or_else(
            || window.mouse_position(),
            |row| {
                if crate::direction::is_rtl() {
                    point(row.right() - px(M), row.bottom())
                } else {
                    point(row.left() + px(M), row.bottom())
                }
            },
        );
        self.open_menu(at, window, cx);
        self.step_menu(1);
    }

    /// The menu follows its row. What can be done changes with each reading: the file of a row
    /// selected a moment ago is read with the next one. The menu closes when the row is gone.
    pub(super) fn keep_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.menu.is_none() {
            return;
        }
        let snapshot = self.latest();
        let offer = self
            .table
            .selected
            .filter(|_| self.page == Page::Processes)
            .and_then(|selected| self.offer(snapshot.as_deref(), selected));
        match (offer, &mut self.menu) {
            (Some(offer), Some(open)) => open.offer = offer,
            _ => {
                self.menu = None;
                window.focus(&self.table_focus, cx);
            }
        }
    }

    pub(super) fn close_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let open = self.menu.take().is_some();
        if open {
            window.focus(&self.table_focus, cx);
            cx.notify();
        }
        open
    }

    /// Moves the keyboard to the next entry that can be used, around the end.
    fn step_menu(&mut self, by: isize) {
        let Some(menu) = &mut self.menu else {
            return;
        };
        let usable: Vec<usize> = ENTRIES
            .iter()
            .enumerate()
            .filter(|(_, entry)| entry.is_some_and(|entry| entry.enabled(&menu.offer)))
            .map(|(at, _)| at)
            .collect();
        let Some(count) = isize::try_from(usable.len())
            .ok()
            .filter(|count| *count > 0)
        else {
            return;
        };
        let now = menu
            .chosen
            .and_then(|chosen| usable.iter().position(|at| *at == chosen));
        let next = match now {
            Some(now) => (now as isize + by).rem_euclid(count),
            None if by < 0 => count - 1,
            None => 0,
        };
        menu.chosen = Some(usable[next as usize]);
    }

    fn menu_up(&mut self, _: &Up, _: &mut Window, cx: &mut Context<Self>) {
        self.step_menu(-1);
        cx.notify();
    }

    fn menu_down(&mut self, _: &Down, _: &mut Window, cx: &mut Context<Self>) {
        self.step_menu(1);
        cx.notify();
    }

    fn menu_first(&mut self, _: &First, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(menu) = &mut self.menu {
            menu.chosen = None;
        }
        self.step_menu(1);
        cx.notify();
    }

    fn menu_last(&mut self, _: &Last, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(menu) = &mut self.menu {
            menu.chosen = None;
        }
        self.step_menu(-1);
        cx.notify();
    }

    fn menu_confirm(&mut self, _: &Confirm, window: &mut Window, cx: &mut Context<Self>) {
        let entry = self
            .menu
            .as_ref()
            .and_then(|menu| menu.chosen)
            .and_then(|chosen| ENTRIES[chosen]);
        if let Some(entry) = entry {
            self.perform(entry, window, cx);
        }
    }

    /// Does what the entry says. The menu closes first, and the focus goes back to the table.
    pub(super) fn perform(&mut self, entry: Entry, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = self.menu.take() else {
            return;
        };
        window.focus(&self.table_focus, cx);
        let offer = open.offer;
        if !entry.enabled(&offer) {
            return;
        }
        match entry {
            Entry::Ask => self.ask_to_close(&offer.target),
            Entry::End => self.ask_before_end(offer.target, window, cx),
            Entry::EndTree => {
                if let Some(tree) = offer.tree {
                    self.ask_before_end(tree, window, cx);
                }
            }
            Entry::Eco => self.efficiency(&offer),
            Entry::File => {
                let shown = offer
                    .file
                    .as_deref()
                    .is_some_and(|file| self.actions.show_file(file).is_ok());
                let app = tasklumen_i18n::Value::Text(offer.target.name.clone());
                let failed = || self.texts.text("file-failed", &[("app", app)]);
                let note = (!shown).then(failed).flatten();
                self.set_note(note);
            }
            Entry::Copy => {
                let copy = tasklumen_i18n::unmarked(&offer.copy);
                cx.write_to_clipboard(ClipboardItem::new_string(copy));
            }
        }
        cx.notify();
    }

    /// The question before "End task" opens, and has the focus.
    pub(super) fn ask_before_end(
        &mut self,
        target: processes::Target,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.question = Some(target);
        window.focus(&self.question_focus, cx);
        cx.notify();
    }

    fn efficiency(&mut self, offer: &Offer) {
        let failed = offer
            .eco
            .iter()
            .filter(|id| {
                !matches!(
                    self.actions.efficiency(**id, offer.eco_on),
                    Ok(()) | Err(Refused::Ended)
                )
            })
            .count();
        let app = tasklumen_i18n::Value::Text(offer.target.name.clone());
        let words = || self.texts.text("efficiency-failed", &[("app", app)]);
        let note = (failed > 0).then(words).flatten();
        self.set_note(note);
        self.show_what_follows();
    }

    /// The open menu, drawn over everything else.
    pub(super) fn menu(&self, palette: &Palette, cx: &mut Context<Self>) -> Option<AnyElement> {
        let open = self.menu.as_ref()?;
        let tokens = Tokens::get();
        let (body, small) = (tokens.role("body"), tokens.role("small"));
        let entries = ENTRIES.iter().enumerate().map(|(at, entry)| {
            let place = ENTRIES[..at].iter().flatten().count();
            let Some(entry) = *entry else {
                return div()
                    .py(px(4.))
                    .child(div().h(px(1.)).bg(palette.rule))
                    .into_any_element();
            };
            let enabled = entry.enabled(&open.offer);
            // The keyboard is on it: in a contrast theme it is filled, as under the pointer.
            let is_chosen = open.chosen == Some(at);
            let (around, colours) = (palette, palette.chosen(is_chosen));
            let palette = &*colours;
            let word = self
                .texts
                .text(entry.word(&open.offer), &[])
                .unwrap_or_default();
            let icon = if !enabled {
                palette.ink_off
            } else if matches!(entry, Entry::End | Entry::EndTree) {
                palette.critical
            } else {
                palette.ink_2
            };
            let row = h_flex()
                .id(("menu", at))
                .debug_selector(move || format!("menu-{at}"))
                .role(Role::MenuItem)
                .aria_label(word.clone())
                .aria_disabled(!enabled)
                .aria_position_in_set(place)
                .h(px(32.))
                .ps(px(10.))
                .pe(px(12.))
                .gap(px(12.))
                .rounded(px(4.))
                .font_family(body.family)
                .text_size(body.size)
                .text_color(if enabled {
                    palette.ink
                } else {
                    palette.ink_off
                })
                .child(entry.icon().size(px(16.)).ink_inside(icon, palette))
                .child(div().flex_1().child(word))
                .children(entry.keys().map(|keys| {
                    div()
                        .ps(px(24.))
                        .font_family(small.family)
                        .text_size(small.size)
                        .ink_inside(
                            if enabled {
                                palette.ink_2
                            } else {
                                palette.ink_off
                            },
                            palette,
                        )
                        .child(keys)
                }));
            let row = match entry.keys() {
                Some(keys) => row.aria_keyshortcuts(keys),
                None => row,
            };
            // The keyboard is on it: the ground of the pointer and a frame of 2 px inside.
            let row = if is_chosen {
                row.aria_active_descendant()
                    .bg(palette.hover_raise)
                    .border_2()
                    .border_color(palette.ink)
            } else {
                row
            };
            if enabled {
                // In a contrast theme the chosen one is filled already, and the look of the pointer
                // would hide its frame.
                let row = if is_chosen && around.contrast.is_some() {
                    row
                } else {
                    shapes::entry(row, around)
                };
                row.on_click(cx.listener(move |this, _, window, cx| {
                    this.perform(entry, window, cx);
                }))
                .into_any_element()
            } else {
                row.into_any_element()
            }
        });
        let panel = v_flex()
            .id("menu")
            // What lies under it cannot be pressed through it.
            .occlude()
            .role(Role::Menu)
            .aria_label(open.offer.target.name.clone())
            .aria_size_of_set(ENTRIES.iter().flatten().count())
            .key_context(MENU)
            .track_focus(&self.menu_focus)
            .on_action(cx.listener(Self::menu_up))
            .on_action(cx.listener(Self::menu_down))
            .on_action(cx.listener(Self::menu_first))
            .on_action(cx.listener(Self::menu_last))
            .on_action(cx.listener(Self::menu_confirm))
            .on_mouse_down_out(cx.listener(|this, _, window, cx| {
                this.close_menu(window, cx);
            }))
            .min_w(px(240.))
            .p(px(4.))
            .rounded(px(8.))
            .bg(palette.raise)
            .border_1()
            .border_color(palette.rule_strong)
            .above_page(palette)
            .children(entries);
        Some(
            deferred(
                anchored()
                    .anchor(crate::direction::anchor())
                    .position(open.at)
                    .snap_to_window_with_margin(px(8.))
                    .child(panel),
            )
            .with_priority(1)
            .into_any_element(),
        )
    }
}

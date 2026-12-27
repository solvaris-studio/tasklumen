//! The page Settings (`system-surfaces.md` 2.3): one column, groups with a name, and rows with
//! their control on the end side. So far the groups Window, Tray, History, AI assistants, Task
//! Manager, Updates and Crash reports.

use super::{
    MainView,
    choices::{Choice, choices},
    grid::Reads as _,
    heard::Heard as _,
    no_dialog,
    pages::{M, button, button_face},
    reach::Reach as _,
    shapes::{self, Drawn as _, Shapes as _},
    stops::{FIRST, LAST, NEXT, PREVIOUS, Stop as _, Way, frame},
};
use crate::direction::{Sides as _, h_flex};
use crate::{
    Assistants, Change, Down, First, Last, TrayControl, Up, assistants, copy, replacement,
    settings::{self, Ask, Copying, Pause, Picking, Row},
    theme::{Palette, Tokens, TypeRole},
    updates::{self, Button},
};
use gpui_kit::{
    AnyElement, AppContext as _, ClickEvent, Context, Div, ElementId, FocusHandle,
    InteractiveElement as _, IntoElement, ParentElement as _, Role, ScrollHandle, Stateful,
    StatefulInteractiveElement as _, Styled as _, Window,
    accesskit::Action,
    assets::IconName,
    component::{Icon, v_flex},
    div,
    prelude::FluentBuilder as _,
    px,
};
use tasklumen_core::{
    history::{Choices, Deletion, Erasing, NotRecorded, TimeRange},
    model::Page,
};

/// The width of the column.
pub(super) const COLUMN: f32 = 640.;
const R: f32 = 40.;

pub(super) fn words(role: TypeRole) -> gpui_kit::Div {
    div()
        .font_family(role.family)
        .font_weight(role.weight)
        .text_size(role.size)
        .line_height(role.line)
}

/// What keeps the keyboard where a control goes and another comes in its place.
pub(super) struct Stops {
    /// "1 hour", and "Go on" after it.
    pause: FocusHandle,
    /// "Add an app", then what it opens: "Cancel" while the apps are read, and their list.
    picking: FocusHandle,
    /// The app in that list that the arrows chose, and how far the list is scrolled.
    picked: usize,
    scroll: ScrollHandle,
    /// The switch beside "Check now", which goes while GitHub is asked.
    check: FocusHandle,
    /// "Install", and "Cancel" after it.
    install: FocusHandle,
    /// What had the keyboard before a question opened.
    before: Option<FocusHandle>,
}

impl Stops {
    /// `stop` makes a stop of the Tab key.
    pub(super) fn new(stop: impl Fn() -> FocusHandle) -> Self {
        Self {
            pause: stop(),
            picking: stop(),
            picked: 0,
            scroll: ScrollHandle::new(),
            check: stop(),
            install: stop(),
            before: None,
        }
    }
}

/// A group: its name as a heading, and its rows. The screen reader says the name as it enters.
pub(super) fn group(
    id: &'static str,
    title: String,
    first: bool,
    rows: impl IntoIterator<Item = AnyElement>,
) -> AnyElement {
    let body = Tokens::get().role("body");
    v_flex()
        .id(id)
        .w_full()
        .role(Role::Group)
        .aria_label(title.clone())
        .child(
            words(body)
                .id("title")
                .heads(title.clone())
                .font_weight(body.strong)
                .mt(px(if first { 12. } else { 32. }))
                .mb(px(2.))
                .child(title),
        )
        .children(rows)
        .into_any_element()
}

/// A row with buttons: the screen reader hears its name before theirs, since "Last hour" alone does
/// not say what it does.
pub(super) fn row(row: &Row, first: bool, control: AnyElement, palette: &Palette) -> Stateful<Div> {
    row_of_buttons(row.name.clone(), row, first, control, palette)
}

/// The same for a row whose name changes. The place keeps its `id`.
fn row_of_buttons(
    id: impl Into<ElementId>,
    row: &Row,
    first: bool,
    control: AnyElement,
    palette: &Palette,
) -> Stateful<Div> {
    row_as(id, row, first, control, palette)
        .role(Role::Group)
        .aria_label(row.name.clone())
}

/// A row: its name and what explains it at the start, its control at the end. A rule above every
/// row but the first of its group. For a control that says the name itself: [`switch_for`] and
/// [`choices`].
pub(super) fn row_as(
    id: impl Into<ElementId>,
    row: &Row,
    first: bool,
    control: AnyElement,
    palette: &Palette,
) -> Stateful<Div> {
    let tokens = Tokens::get();
    let (body, small) = (tokens.role("body"), tokens.role("small"));
    h_flex()
        .id(id)
        .w_full()
        .min_h(px(48.))
        .py(px(10.))
        .gap(px(24.))
        .when(!first, |row| row.border_t_1().border_color(palette.rule))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(words(body).child(row.name.clone()))
                .child(
                    words(small)
                        .id("why")
                        .a11y_words(row.text.clone())
                        .mt(px(2.))
                        .text_color(palette.ink_2)
                        .child(row.text.clone()),
                ),
        )
        .child(
            h_flex()
                .flex_none()
                .gap(px(8.))
                .items_center()
                .child(control),
        )
}

/// The icon of "End task", before the words of a button that deletes.
fn danger(colour: gpui_kit::Hsla, palette: &Palette) -> Icon {
    Icon::new(IconName::CircleX)
        .size(px(16.))
        .ink_inside(colour, palette)
}

/// The frame of a segmented control: a rule between its choices.
pub(super) fn segments(palette: &Palette) -> Div {
    h_flex()
        .h(px(32.))
        .rounded(shapes::clip_radius(4.))
        .border_1()
        .border_color(palette.control_edge)
        .overflow_hidden()
}

/// One choice of it that is a stop of the Tab key of its own and has to be pressed: for a choice that
/// deletes or sends something, where an arrow is too little. All others are made by [`choices`]. The caller
/// adds the click.
pub(super) fn segment(
    id: (&'static str, usize),
    name: String,
    chosen: bool,
    usable: bool,
    palette: &Palette,
) -> Stateful<Div> {
    let face = segment_face(id, name.clone(), chosen, usable, palette)
        .role(Role::RadioButton)
        .aria_label(name)
        .aria_toggled(chosen.into())
        .aria_disabled(!usable)
        .aria_position_in_set(id.1);
    // On the ground of the chosen one in a contrast theme the frame of the keyboard has its ink.
    let colours = palette.chosen(chosen && usable);
    let palette = &*colours;
    // The chosen one too, so that the keyboard stays where it is after a choice.
    if !usable {
        face
    } else if chosen {
        face.stop_inside(palette)
    } else {
        face.cursor_pointer().stop_inside(palette)
    }
}

/// How a choice looks. The chosen one is in `ink` and 600 on the well, with a bar of the accent
/// colour at its foot. One that can be chosen reacts to the pointer.
pub(super) fn segment_face(
    id: (&'static str, usize),
    name: String,
    chosen: bool,
    usable: bool,
    palette: &Palette,
) -> Stateful<Div> {
    // The chosen one is filled in a contrast theme.
    let colours = palette.chosen(chosen && usable);
    let palette = &*colours;
    let body = Tokens::get().role("body");
    let face = div()
        .id(id)
        // For the tests. A release build leaves it out.
        .debug_selector(|| format!("{}-{}", id.0, id.1))
        .relative()
        .h_full()
        .px(px(12.))
        .flex()
        .reading()
        .items_center()
        .font_family(body.family)
        .text_size(body.size)
        .when(id.1 > 0, |face| {
            face.border_s(px(1.)).border_color(palette.rule)
        })
        .font_weight(if chosen { body.strong } else { body.weight })
        .text_color(if !usable {
            palette.ink_off
        } else if chosen {
            palette.ink
        } else {
            palette.ink_2
        })
        .when(chosen && usable, |face| {
            face.bg(palette.well).child(
                div()
                    .absolute()
                    .inset_s(px(0.))
                    .inset_e(px(0.))
                    .bottom_0()
                    .h(px(3.))
                    .bg(palette.accent),
            )
        })
        // In a contrast theme it keeps a shape when nobody can change it.
        .when(chosen && !usable && palette.contrast.is_some(), |face| {
            face.child(shapes::framed(1., palette.ink_off))
        })
        .child(name);
    if usable && !chosen {
        face.pointed(Some(palette.well), palette)
    } else {
        face
    }
}

/// The switch of a row in Settings. The row beside it says what it switches, so the screen reader
/// hears its name, what explains it, and on or off. One that cannot be used is grey, and what
/// explains it says why. The caller adds the click.
pub(super) fn switch_for(
    id: &'static str,
    about: &Row,
    on: bool,
    usable: bool,
    palette: &Palette,
) -> Stateful<Div> {
    let face = if usable {
        switch(on, palette)
    } else {
        locked_switch(on, palette)
    };
    let face = face
        .id(id)
        .debug_selector(|| id.to_owned())
        .role(Role::Switch)
        .aria_label(about.name.clone())
        .aria_description(about.text.clone())
        .aria_toggled(on.into())
        .aria_disabled(!usable);
    if usable {
        face.cursor_pointer().stop(palette)
    } else {
        face
    }
}

/// The switch itself (`system-surfaces.md` 1.4), without a word beside it.
pub(super) fn switch(on: bool, palette: &Palette) -> Div {
    h_flex()
        .w(px(40.))
        .h(px(20.))
        .flex_none()
        .rounded(px(10.))
        .px(px(4.))
        .map(|track| match (on, palette.contrast) {
            (true, _) => track.justify_flex_end().bg(palette.accent_face),
            (false, None) => track.justify_flex_start().bg(palette.ink_2),
            // An empty track with its knob in the colour of the text.
            (false, Some(_)) => track
                .justify_flex_start()
                .border_1()
                .border_color(palette.ink),
        })
        .child(
            div()
                .size(px(12.))
                .rounded(px(6.))
                .bg(match (on, palette.contrast) {
                    (true, _) => palette.on_accent,
                    (false, None) => palette.layer,
                    (false, Some(_)) => palette.ink,
                }),
        )
}

/// A switch that says its state and cannot be used: grey, like a button that cannot be pressed. In a
/// contrast theme all of it is an outline, so that it also differs on a chosen row, where grey takes
/// the text of highlight like everything else.
pub(super) fn locked_switch(on: bool, palette: &Palette) -> gpui_kit::Div {
    if palette.contrast.is_none() {
        return switch(on, palette).bg(palette.rule);
    }
    h_flex()
        .w(px(40.))
        .h(px(20.))
        .flex_none()
        .rounded(px(10.))
        .px(px(4.))
        .border_1()
        .border_color(palette.ink_off)
        .when(on, |track| track.justify_flex_end())
        .when(!on, |track| track.justify_flex_start())
        .child(
            div()
                .size(px(12.))
                .rounded(px(6.))
                .border_1()
                .border_color(palette.ink_off),
        )
}

impl MainView {
    pub(super) fn settings_page(
        &self,
        palette: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let title = Tokens::get().role("title");
        let word = |id: &str| self.texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
        let list = super::pages::list_width(window);
        let width = (f32::from(window.viewport_size().width) - list - M - R).clamp(240., COLUMN);
        let heading = words(title)
            .id("settings-title")
            .a11y_title(word("nav-settings"))
            .child(word("nav-settings"));
        let state = self.history.state();
        let about_the_file = settings::about_the_file(&state, &self.texts).map(|said| {
            words(Tokens::get().role("body"))
                .id("settings-file")
                .role(Role::Paragraph)
                .aria_label(said.clone())
                .debug_selector(|| "settings-file".to_owned())
                .w(px(width))
                .mt(px(8.))
                .text_color(palette.ink_2)
                .child(said)
        });
        if state.choices == Choices::Unknown {
            // The rest would show what nobody chose, and could change nothing.
            return v_flex()
                .size_full()
                .items_s()
                .ps(px(M))
                .pt(px(24.))
                .child(heading)
                .children(about_the_file)
                .into_any_element();
        }
        let column = v_flex()
            .id("settings")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.page_scroll)
            .items_s()
            .ps(px(M))
            .pe(px(R))
            .pt(px(24.))
            .pb(px(40.))
            .child(heading)
            .children(about_the_file)
            .child(
                v_flex()
                    .w(px(width))
                    .mt(px(20.))
                    .child(self.window_group(palette, cx))
                    .child(self.tray_group(palette, cx))
                    .child(self.history_group(palette, cx))
                    .child(self.assistants_group(palette, cx))
                    .child(self.task_manager_group(palette, window, cx))
                    .child(self.updates_group(palette, cx))
                    .child(self.crash_reports_group(palette, cx)),
            );
        div()
            .relative()
            .size_full()
            .child(column)
            .children(self.history_question(palette, cx))
            .children(self.replacement_question(palette, cx))
            .into_any_element()
    }

    /// The group History: whether it is kept and how long, pauses, apps that are left out, a copy,
    /// and what deletes.
    fn history_group(&self, palette: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let body = Tokens::get().role("body");
        let state = self.history.state();
        let now = self.source.latest().map(|snapshot| snapshot.unix_s);
        let offset = (self.utc_offset)();
        let shown = settings::history(&state, now, offset, &self.copying, &self.texts);
        let word = |id: &str| self.texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
        // Without a history the buttons say why they are off.
        let off = (!state.keep).then(|| word("settings-delete-off"));
        let push = |id: &'static str, label: &str, usable: bool| {
            let button = button(id, word(label), usable, false, palette);
            match &off {
                Some(off) => button.aria_description(off.clone()),
                None => button,
            }
        };

        let keep = switch_for("settings-keep", &shown.keep, shown.on, true, palette);
        let keep = keep.on_click(cx.listener(move |this, _, window, cx| {
            if this.history.state().keep {
                this.ask_about_history(Ask::TurnOff, window, cx);
            } else {
                this.history.set_keep(true);
                cx.notify();
            }
        }));
        // A shorter time deletes what is older, so the arrows do not choose here.
        let lengths = segments(palette)
            .id("settings-days")
            .role(Role::RadioGroup)
            .aria_label(shown.keep_for.name.clone())
            .aria_description(shown.keep_for.text.clone())
            .aria_size_of_set(shown.lengths.len())
            .children(
                shown
                    .lengths
                    .iter()
                    .enumerate()
                    .map(|(at, (days, name, chosen))| {
                        let (days, chosen, usable) = (*days, *chosen, shown.can_change);
                        let id = ("settings-days", at);
                        let face = segment(id, name.clone(), chosen, usable, palette);
                        let face = match &off {
                            Some(off) => face.aria_description(off.clone()),
                            None => face,
                        };
                        if usable && !chosen {
                            face.on_click(cx.listener(move |this, _, _, cx| {
                                this.history.keep_for(days);
                                cx.notify();
                            }))
                        } else {
                            face
                        }
                    }),
            );
        let pause = |how: Pause| {
            cx.listener(move |this: &mut Self, _: &ClickEvent, window, cx| {
                // "Go on" comes in the place of "1 hour", and the other way round.
                window.focus(&this.stops.pause, cx);
                this.pause_history(how, cx);
            })
        };
        let pausing = if shown.paused {
            let go_on = push("settings-go-on", "settings-go-on", true);
            let go_on = go_on.track_focus(&self.stops.pause);
            vec![go_on.on_click(pause(Pause::GoOn))]
        } else {
            let usable = shown.can_pause;
            let hour = push("settings-pause-hour", "settings-pause-hour", usable);
            let tomorrow = push("settings-pause-tomorrow", "settings-pause-tomorrow", usable);
            if usable {
                vec![
                    hour.track_focus(&self.stops.pause)
                        .on_click(pause(Pause::Hour)),
                    tomorrow.on_click(pause(Pause::Tomorrow)),
                ]
            } else {
                vec![hour, tomorrow]
            }
        };

        let closed = self.picking == Picking::Closed;
        let add = push(
            "settings-not-recorded-add",
            "settings-not-recorded-add",
            shown.can_add && closed,
        );
        let add = if shown.can_add && closed {
            add.track_focus(&self.stops.picking)
                .on_click(cx.listener(|this, _, window, cx| {
                    window.focus(&this.stops.picking, cx);
                    this.pick_not_recorded(cx);
                }))
        } else {
            add
        };
        let left_out = shown.left_out.iter().enumerate().map(|(at, app)| {
            let again = app.clone();
            let label = word("settings-not-recorded-again");
            let record = button("settings-record-again", label, true, false, palette).on_click(
                cx.listener(move |this, _, window, cx| {
                    // This row goes.
                    window.focus(&this.stops.picking, cx);
                    this.record_again(&again, cx);
                }),
            );
            h_flex()
                .id(("settings-left-out", at))
                .role(Role::Group)
                .aria_label(self.texts.name(&app.name).into_owned())
                .w_full()
                .h(px(40.))
                .ps(px(16.))
                .gap(px(12.))
                .child(
                    words(body)
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .child(self.texts.name(&app.name).into_owned()),
                )
                .child(record)
        });
        let apps = v_flex()
            .w_full()
            .border_t_1()
            .border_color(palette.rule)
            .child(row(
                &shown.not_recorded,
                true,
                add.into_any_element(),
                palette,
            ))
            .children(left_out)
            .children(self.picker(palette, cx))
            .when(!shown.left_out.is_empty() || !closed, |block| {
                block.pb(px(10.))
            });

        // While the copy is made, its button is off but keeps the keyboard.
        let copying = state.keep && matches!(self.copying, Copying::Choosing | Copying::Saving);
        let save = push("settings-copy", "settings-copy-button", shown.can_copy);
        let save = if shown.can_copy {
            save.on_click(cx.listener(|this, _, _, cx| this.save_copy(cx)))
        } else {
            save.when(copying, |save| save.stop(palette))
        };

        let usable = shown.can_delete;
        let deleting = state.keep && state.erasing == Erasing::Running;
        let ask = |button: Stateful<Div>, deletion: Deletion| {
            if usable {
                button.on_click(cx.listener(move |this: &mut Self, _, window, cx| {
                    this.ask_about_history(Ask::Delete(deletion), window, cx);
                }))
            } else {
                button.when(deleting, |button| button.stop(palette))
            }
        };
        let hour = push("settings-hour", "settings-last-hour", usable);
        let day = push("settings-day", "settings-last-day", usable);
        let all = button_face("settings-all", usable, false, palette)
            .aria_label(word("settings-delete-all"))
            .gap(px(8.))
            .child(danger(
                if usable {
                    palette.critical
                } else {
                    palette.ink_off
                },
                palette,
            ))
            .child(word("settings-delete-all"));
        let all = match &off {
            Some(off) => all.aria_description(off.clone()),
            None => all,
        };
        let deletes = h_flex()
            .gap(px(8.))
            .child(ask(hour, Deletion::LastHour))
            .child(ask(day, Deletion::LastDay))
            .child(ask(all, Deletion::All));

        let pausing = h_flex().gap(px(8.)).children(pausing).into_any_element();
        let (keep_id, days_id) = ("settings-keep-row", "settings-days-row");
        group(
            "settings-history",
            shown.title.clone(),
            false,
            [
                row_as(keep_id, &shown.keep, true, keep.into_any_element(), palette)
                    .into_any_element(),
                row_as(
                    days_id,
                    &shown.keep_for,
                    false,
                    lengths.into_any_element(),
                    palette,
                )
                .into_any_element(),
                row_of_buttons("settings-pause", &shown.pause, false, pausing, palette)
                    .into_any_element(),
                apps.into_any_element(),
                row(&shown.copy, false, save.into_any_element(), palette).into_any_element(),
                row(&shown.delete, false, deletes.into_any_element(), palette).into_any_element(),
            ],
        )
    }

    /// The group Window: the update speed.
    fn window_group(&self, palette: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let shown = crate::speed::group(self.speed(), &self.texts);
        let (speeds, names): (Vec<_>, Vec<_>) = shown
            .speeds
            .into_iter()
            .map(|(speed, name, chosen)| {
                let usable = true;
                (
                    speed,
                    Choice {
                        name,
                        chosen,
                        usable,
                    },
                )
            })
            .unzip();
        let control = choices(
            "settings-speed",
            shown.row.name.clone(),
            &names,
            None,
            move |this, at, _, cx| this.choose_speed(speeds[at], cx),
            palette,
            cx,
        )
        .aria_description(shown.row.text.clone());
        let control = control.into_any_element();
        let row = row_as("settings-speed-row", &shown.row, true, control, palette);
        group(
            "settings-window",
            shown.title,
            true,
            [row.into_any_element()],
        )
    }

    /// The group Tray: the start with Windows, the icon, and the widget.
    fn tray_group(&self, palette: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let shown = crate::tray::group(self.tray.state(), &self.texts);
        let choice = |id: &'static str, about: &Row, on: bool, set: fn(&dyn TrayControl, bool)| {
            switch_for(id, about, on, true, palette)
                .on_click(cx.listener(move |this, _, _, cx| {
                    set(&*this.tray, !on);
                    cx.notify();
                }))
                .into_any_element()
        };
        let start = choice("settings-start", &shown.start, shown.starts, |tray, on| {
            tray.set_start(on)
        });
        let stay = choice("settings-stay", &shown.stay, shown.stays, |tray, on| {
            tray.set_stay(on)
        });
        let (sizes, names): (Vec<_>, Vec<_>) = shown
            .widgets
            .into_iter()
            .map(|(size, name, chosen)| {
                let usable = true;
                (
                    size,
                    Choice {
                        name,
                        chosen,
                        usable,
                    },
                )
            })
            .unzip();
        let widget = choices(
            "settings-widget",
            shown.widget.name.clone(),
            &names,
            None,
            move |this, at, _, _| this.tray.set_widget(sizes[at]),
            palette,
            cx,
        )
        .aria_description(shown.widget.text.clone())
        .into_any_element();
        group(
            "settings-tray",
            shown.title,
            false,
            [
                row_as("settings-start-row", &shown.start, true, start, palette).into_any_element(),
                row_as("settings-stay-row", &shown.stay, false, stay, palette).into_any_element(),
                row_as("settings-widget-row", &shown.widget, false, widget, palette)
                    .into_any_element(),
            ],
        )
    }

    /// The group AI assistants: the switch for what is there now, and where that one is on, the
    /// switch for the history.
    fn assistants_group(&self, palette: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let allowed = self.assistants.allowed();
        let shown = assistants::group(allowed, &self.texts);
        let choice = |id: &'static str, about: &Row, on: bool, after: Assistants| {
            switch_for(id, about, on, true, palette)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.assistants.allow(after);
                    cx.notify();
                }))
                .into_any_element()
        };
        let (now, history) = (allowed.now, allowed.history);
        let first = choice(
            "settings-assistants",
            &shown.now,
            now,
            allowed.with_now(!now),
        );
        let first = row_as("settings-assistants-row", &shown.now, true, first, palette);
        let second = shown.history.map(|about| {
            let after = allowed.with_history(!history);
            let control = choice("settings-assistants-history", &about, history, after);
            row_as("assistants-history-row", &about, false, control, palette).into_any_element()
        });
        let rows = std::iter::once(first.into_any_element()).chain(second);
        group("settings-ai", shown.title, false, rows)
    }

    /// The group Updates: whether Tasklumen asks GitHub once a day for a new version, what it found,
    /// the newer version if this copy installs it, and the page of the releases, where setup is.
    fn updates_group(&self, palette: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let shown = updates::group(&self.updates.now(), &self.texts);
        let on = shown.on;
        let switch = switch_for("settings-updates-check", &shown.check, on, true, palette)
            .track_focus(&self.stops.check)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.updates.allow(!on);
                cx.notify();
            }));
        let check = h_flex()
            .gap(px(12.))
            .children(shown.now.map(|label| {
                button("settings-updates-now", label, true, false, palette).on_click(cx.listener(
                    |this, _, window, cx| {
                        // The button goes while GitHub is asked.
                        window.focus(&this.stops.check, cx);
                        this.updates.check();
                    },
                ))
            }))
            .child(switch);
        let open = button("settings-releases-open", shown.open, true, false, palette)
            .on_click(cx.listener(|this, _, _, _| this.updates.open_releases()));
        let update = shown.update.map(|update| {
            let control = match update.button {
                Some(Button::Install(label)) => {
                    button("settings-update-install", label, true, true, palette)
                        .track_focus(&self.stops.install)
                        .on_click(cx.listener(|this, _, window, cx| {
                            window.focus(&this.stops.install, cx);
                            this.updates.install();
                            cx.notify();
                        }))
                        .into_any_element()
                }
                Some(Button::Cancel(label)) => {
                    button("settings-update-cancel", label, true, false, palette)
                        .track_focus(&self.stops.install)
                        .on_click(cx.listener(|this, _, window, cx| {
                            window.focus(&this.stops.install, cx);
                            this.updates.cancel();
                        }))
                        .into_any_element()
                }
                None => div().into_any_element(),
            };
            row_of_buttons("settings-update", &update.row, false, control, palette)
                .into_any_element()
        });
        let check = check.into_any_element();
        let check = row_as("settings-updates-row", &shown.check, true, check, palette);
        let releases = row(&shown.releases, false, open.into_any_element(), palette);
        let rows = std::iter::once(check.into_any_element())
            .chain(update)
            .chain([releases.into_any_element()]);
        group("settings-updates", shown.title, false, rows)
    }

    /// The group Task Manager: the switch that lets Windows open Tasklumen in place of its Task
    /// Manager, and the way to the one of Windows. Each visit reads again what Windows opens.
    fn task_manager_group(
        &self,
        palette: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if !self.replacement_looked.replace(true) {
            let control = self.replacement.clone();
            window.on_next_frame(move |_, _| control.look());
        }
        let now = self.replacement.now();
        let shown = replacement::group(&now, &self.texts);
        let (on, usable) = (shown.on, shown.usable);
        let instead = switch_for("settings-instead", &shown.instead, on, usable, palette);
        let instead = if usable {
            instead.on_click(cx.listener(move |this, _, window, cx| {
                // Turning it off needs no question: Windows asks for an administrator anyway.
                if on {
                    this.replacement.set(false);
                    cx.notify();
                } else {
                    this.ask_replacement(window, cx);
                }
            }))
        } else {
            // While setup is at work the switch is off, but keeps the keyboard.
            instead.when(now.change == Some(Change::Running), |switch| {
                switch.stop(palette)
            })
        };
        let instead = instead.into_any_element();
        let open = button("settings-own-open", shown.open, true, false, palette)
            .on_click(cx.listener(|this, _, _, _| this.replacement.open_task_manager()));
        group(
            "settings-task-manager",
            shown.title,
            false,
            [
                row_as(
                    "settings-instead-row",
                    &shown.instead,
                    true,
                    instead,
                    palette,
                )
                .into_any_element(),
                row(&shown.own, false, open.into_any_element(), palette).into_any_element(),
            ],
        )
    }

    /// Before a question opens: what has the keyboard gets it back after the answer.
    pub(super) fn keep_the_place(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.asks() {
            self.stops.before = window.focused(cx);
        }
    }

    /// After the answer. What went meanwhile is lost, and the page takes over.
    fn back_to_the_place(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let place = self.stops.before.take();
        let place = place.unwrap_or_else(|| self.rest().clone());
        window.focus(&place, cx);
    }

    /// Opens the question before Tasklumen takes the place of Windows Task Manager.
    pub(super) fn ask_replacement(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.keep_the_place(window, cx);
        self.replacement_ask = true;
        window.focus(&self.question_focus, cx);
        cx.notify();
    }

    /// Closes it. `go`: setup is to turn it on.
    pub(super) fn answer_replacement(
        &mut self,
        go: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !std::mem::take(&mut self.replacement_ask) {
            return;
        }
        if go {
            self.replacement.set(true);
        }
        self.back_to_the_place(window, cx);
        cx.notify();
    }

    /// The text of `distribution.md` 6.3. "Cancel" comes first and is the main button, so that
    /// Enter changes nothing.
    pub(super) fn replacement_question(
        &self,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.replacement_ask {
            return None;
        }
        let question = replacement::question(&self.replacement.now(), &self.texts);
        let cancel = button("instead-cancel", question.cancel, true, true, palette)
            .h(px(36.))
            .on_click(cx.listener(|this, _, window, cx| {
                this.answer_replacement(false, window, cx);
            }));
        let go = button("instead-go", question.go, true, false, palette)
            .h(px(36.))
            .on_click(cx.listener(|this, _, window, cx| {
                this.answer_replacement(true, window, cx);
            }));
        let buttons = h_flex().gap(px(8.)).pt(px(24.)).child(cancel).child(go);
        Some(self.question_card(question.title, question.text, buttons, palette, cx))
    }

    /// Pauses the history for an hour or until tomorrow, or lets it go on. Look back and the last
    /// hour ask again, so that the gap shows at once.
    pub(super) fn pause_history(&mut self, how: Pause, cx: &mut Context<Self>) {
        let Some(now) = self.source.latest().map(|snapshot| snapshot.unix_s) else {
            return;
        };
        self.history.pause(match how {
            Pause::Hour => Some(settings::an_hour_from(now)),
            Pause::Tomorrow => Some(settings::tomorrow_from(now, (self.utc_offset)())),
            Pause::GoOn => None,
        });
        self.look_back.wanted = true;
        self.now_hour.wanted = true;
        cx.notify();
    }

    /// "Add an app": the apps of the last 30 days are read on another thread, then listed.
    pub(super) fn pick_not_recorded(&mut self, cx: &mut Context<Self>) {
        let Some(now) = self.source.latest().map(|snapshot| snapshot.unix_s) else {
            return;
        };
        if self.picking != Picking::Closed {
            return;
        }
        self.picking = Picking::Reading;
        self.stops.picked = 0;
        cx.notify();
        let history = self.history.clone();
        let month = TimeRange {
            start: now - 30 * 24 * 60 * 60,
            end: now,
        };
        cx.spawn(async move |this, cx| {
            let answer = cx
                .background_spawn(async move { history.apps(month) })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.picking == Picking::Reading {
                    let left = this.history.state().not_recorded;
                    this.picking = Picking::Open(settings::choices(&answer.apps, &left));
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// An app was chosen: the question comes first, because its past cannot be shown again.
    pub(super) fn choose_not_recorded(
        &mut self,
        app: NotRecorded,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.stops.picking, cx);
        self.ask_about_history(Ask::LeaveOut(app), window, cx);
        self.picking = Picking::Closed;
    }

    /// From now on the app is recorded again. Nothing comes back from the others.
    pub(super) fn record_again(&mut self, app: &NotRecorded, cx: &mut Context<Self>) {
        self.history.record(&app.key, &app.name, true);
        cx.notify();
    }

    /// Closes the list of apps without a choice, for "Cancel" and Esc.
    pub(super) fn close_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let open = self.page == Page::Settings && self.picking != Picking::Closed;
        if open {
            self.picking = Picking::Closed;
            window.focus(&self.stops.picking, cx);
            cx.notify();
        }
        open
    }

    /// Takes the app that the arrows chose.
    fn take_the_picked(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Picking::Open(apps) = &self.picking else {
            return;
        };
        if let Some(app) = apps.get(self.stops.picked).cloned() {
            self.choose_not_recorded(app, window, cx);
        }
    }

    /// The arrows in the list of apps.
    fn pick_by(&mut self, way: Way, cx: &mut Context<Self>) {
        let Picking::Open(apps) = &self.picking else {
            return;
        };
        let last = apps.len().saturating_sub(1);
        self.stops.picked = way(self.stops.picked.min(last), last);
        self.stops.scroll.scroll_to_item(self.stops.picked);
        self.show_the_stop();
        cx.notify();
    }

    /// The list under the row while an app is chosen: the apps by name, and "Cancel".
    fn picker(&self, palette: &Palette, cx: &mut Context<Self>) -> Option<AnyElement> {
        let tokens = Tokens::get();
        let (body, small) = (tokens.role("body"), tokens.role("small"));
        let word = |id: &str| self.texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
        let (head, apps) = match &self.picking {
            Picking::Closed => return None,
            Picking::Reading => (word("settings-not-recorded-reading"), &[][..]),
            Picking::Open(apps) if apps.is_empty() => {
                (word("settings-not-recorded-nothing"), &[][..])
            }
            Picking::Open(apps) => (word("settings-not-recorded-choose"), &apps[..]),
        };
        let picked = self.stops.picked.min(apps.len().saturating_sub(1));
        let lines = apps.iter().enumerate().map(|(at, app)| {
            let chosen = app.clone();
            let line = h_flex()
                .id(("settings-choice", at))
                .debug_selector(move || format!("settings-choice-{at}"))
                .role(Role::ListBoxOption)
                .aria_label(self.texts.name(&app.name).into_owned())
                .aria_selected(at == picked)
                .aria_position_in_set(at);
            let line = if at == picked {
                line.aria_active_descendant()
            } else {
                line
            };
            // In a contrast theme the one that the arrows chose is filled, as in a menu.
            let is_filled = at == picked && palette.contrast.is_some();
            let (around, colours) = (palette, palette.chosen(is_filled));
            let palette = &*colours;
            let line = line
                .when(is_filled, |line| {
                    line.bg(palette.hover_raise).text_color(palette.ink)
                })
                .relative()
                .w_full()
                .h(px(32.))
                .flex_none()
                .px(px(8.))
                .rounded(px(4.))
                .cursor_pointer();
            shapes::entry(line, around)
                .child(
                    words(body)
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .child(self.texts.name(&app.name).into_owned()),
                )
                .children((at == picked).then(|| frame(&self.stops.picking, palette)))
                .in_reach_of(&self.stops.scroll)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.choose_not_recorded(chosen.clone(), window, cx);
                }))
        });
        let take = cx.listener(|this, _: &ClickEvent, window, cx| {
            if !this.asks() && this.palette.is_none() {
                this.take_the_picked(window, cx);
            }
        });
        // One stop: the arrows choose an app, and Enter takes it.
        let list = v_flex()
            .id("settings-choices")
            .w_full()
            .max_h(px(240.))
            .overflow_y_scroll()
            .track_scroll(&self.stops.scroll)
            .children(lines);
        let list = if apps.is_empty() {
            list
        } else {
            list.role(Role::ListBox)
                .aria_label(head.clone())
                .aria_size_of_set(apps.len())
                .key_context(super::COLUMNS)
                .track_focus(&self.stops.picking)
                .on_action(cx.listener(|this, _: &Up, _, cx| this.pick_by(PREVIOUS, cx)))
                .on_action(cx.listener(|this, _: &Down, _, cx| this.pick_by(NEXT, cx)))
                .on_action(cx.listener(|this, _: &First, _, cx| this.pick_by(FIRST, cx)))
                .on_action(cx.listener(|this, _: &Last, _, cx| this.pick_by(LAST, cx)))
                .on_click(cx.listener(|this, event: &ClickEvent, window, cx| {
                    if event.is_keyboard() {
                        this.take_the_picked(window, cx);
                    }
                }))
                // A click on its middle would take the entry that stands there.
                .on_a11y_action(Action::Click, move |_, window, cx| {
                    take(&ClickEvent::default(), window, cx);
                })
        };
        let cancel = button(
            "settings-not-recorded-cancel",
            word("settings-cancel"),
            true,
            false,
            palette,
        )
        .on_click(cx.listener(|this, _, window, cx| {
            this.close_picker(window, cx);
        }));
        // Until there is a list, "Cancel" has the keyboard.
        let cancel = if apps.is_empty() {
            cancel.track_focus(&self.stops.picking)
        } else {
            cancel
        };
        Some(
            v_flex()
                .w_full()
                .p(px(4.))
                .rounded(px(4.))
                .border_1()
                .border_color(palette.control_edge)
                .bg(palette.raise)
                .child(
                    words(small)
                        .id("settings-choices-head")
                        .a11y_words(head.clone())
                        .px(px(8.))
                        .py(px(6.))
                        .text_color(palette.ink_2)
                        .child(head),
                )
                .child(list)
                .child(
                    h_flex()
                        .w_full()
                        .justify_flex_end()
                        .pt(px(4.))
                        .child(cancel),
                )
                .into_any_element(),
        )
    }

    /// "Save a copy": Windows asks where, then the copy is read and written on another thread.
    pub(super) fn save_copy(&mut self, cx: &mut Context<Self>) {
        let Some(now) = self.source.latest().map(|snapshot| snapshot.unix_s) else {
            return;
        };
        if matches!(self.copying, Copying::Choosing | Copying::Saving) {
            return;
        }
        let offset = (self.utc_offset)();
        let name = copy::suggested_name(now, offset);
        let chosen = cx.prompt_for_new_path(std::path::Path::new(""), Some(&name));
        self.copying = Copying::Choosing;
        cx.notify();
        let (history, texts, save) = (self.history.clone(), self.texts.clone(), self.save_file);
        cx.spawn(async move |this, cx| {
            let path = match chosen.await {
                Ok(Ok(Some(path))) => path,
                Ok(Err(error)) => {
                    let _ = this.update(cx, |this, cx| {
                        this.copying = Copying::Failed(no_dialog(&error, &this.texts));
                        cx.notify();
                    });
                    return;
                }
                _ => {
                    let _ = this.update(cx, |this, cx| {
                        this.copying = Copying::Idle;
                        cx.notify();
                    });
                    return;
                }
            };
            let _ = this.update(cx, |this, cx| {
                this.copying = Copying::Saving;
                cx.notify();
            });
            let done = cx
                .background_spawn(async move {
                    let kept = copy::read(&*history, now);
                    if kept.is_empty() {
                        return Copying::Empty;
                    }
                    let format = copy::Format::of(&path);
                    let text = match format {
                        copy::Format::Table => copy::table(&kept, offset, &texts),
                        copy::Format::Program => copy::program(&kept, now, offset, &texts),
                    };
                    // The marks of direction are for the screen, not for a file.
                    let text = tasklumen_i18n::unmarked(&text);
                    let file = path.file_name().map_or_else(
                        || path.display().to_string(),
                        |name| name.to_string_lossy().into_owned(),
                    );
                    match save(&path, text.as_bytes()) {
                        Ok(()) => Copying::Saved(file, format == copy::Format::Table),
                        Err(error) => Copying::Failed(error.to_string()),
                    }
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.copying = done;
                cx.notify();
            });
        })
        .detach();
    }

    /// Opens the question before history is deleted. Its main button keeps everything.
    pub(super) fn ask_about_history(
        &mut self,
        ask: Ask,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.keep_the_place(window, cx);
        self.history_ask = Some(ask);
        window.focus(&self.question_focus, cx);
        cx.notify();
    }

    /// Closes the question. `go`: the user chose to delete.
    pub(super) fn answer_about_history(
        &mut self,
        go: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(ask) = self.history_ask.take() else {
            return;
        };
        if go {
            match ask {
                Ask::TurnOff => self.history.set_keep(false),
                Ask::Delete(deletion) => self.history.delete(deletion),
                Ask::LeaveOut(app) => self.history.record(&app.key, &app.name, false),
            }
            self.look_back.wanted = true;
            self.now_hour.wanted = true;
            self.app_history.wanted = true;
            self.ask_app_history(cx);
        }
        self.back_to_the_place(window, cx);
        cx.notify();
    }

    /// The question of `system-surfaces.md` 2.3.1: "Cancel" first, as the main button, then what
    /// deletes, with the icon of "End task" in the colour of danger.
    pub(super) fn history_question(
        &self,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let ask = self.history_ask.clone()?;
        let question = settings::question(ask, &self.history.state(), &self.texts);
        let cancel = button("h-cancel", question.cancel, true, true, palette)
            .h(px(36.))
            .on_click(cx.listener(|this, _, window, cx| {
                this.answer_about_history(false, window, cx);
            }));
        let go = button_face("h-go", true, false, palette)
            .aria_label(question.go.clone())
            .h(px(36.))
            .gap(px(8.))
            .child(danger(palette.critical, palette))
            .child(question.go)
            .on_click(cx.listener(|this, _, window, cx| {
                this.answer_about_history(true, window, cx);
            }));
        let buttons = h_flex().gap(px(8.)).pt(px(24.)).child(cancel).child(go);
        Some(self.question_card(question.title, question.text, buttons, palette, cx))
    }
}

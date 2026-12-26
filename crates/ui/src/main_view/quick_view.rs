//! The small window at the icon in the tray (`system-surfaces.md` 2.4). It says what the page Now
//! says, in less room: the sentence, its button, the five readings and the way to Tasklumen. It closes
//! as soon as the user turns to something else.

use super::{
    MainView, begin,
    grid::Reads as _,
    heard::Heard as _,
    lit_paragraph,
    now_page::{clicks, heard_link, height, lines, plain, text},
    on, paragraph,
    stops::{self, Stop as _},
    told_aloud,
};
use crate::direction::{Sides as _, h_flex};
use crate::{
    NextStop, PreviousStop, look_back,
    now::{self, Block, Button, Said},
    theme::{Palette, Tokens, TypeRole},
};
use gpui_kit::{
    App, AppContext as _, Context, FocusHandle, InteractiveElement as _, InteractiveText,
    IntoElement, ParentElement as _, Render, Role, StatefulInteractiveElement as _, Styled as _,
    Subscription, Task, Window,
    component::{ActiveTheme as _, v_flex},
    div,
    prelude::FluentBuilder as _,
    px,
};
use std::{rc::Rc, sync::Arc};
use tasklumen_core::{
    history::{HistoryControl, UserMark},
    model::{
        Actions, ColumnSet, Consumer, Demand, GroupId, Page, PageRef, ProbeSource, SignalSet,
        Snapshot, Surface,
    },
    rules::{ActionId, VerdictState},
};
use tasklumen_i18n::{Sentence, Texts};

/// The width of the window, its border included.
pub const QUICK_WIDTH: f32 = 360.;
const BORDER: f32 = 1.;
const SIDE: f32 = 20.;
const INNER: f32 = QUICK_WIDTH - 2. * (SIDE + BORDER);
const TOP: f32 = 16.;
/// Above a part, and above the note under the button.
const GAP: f32 = 16.;
const NOTE: f32 = 8.;
const BUTTON: f32 = 36.;
/// The five readings between their two rules, and the link at the end.
const READINGS: f32 = 52.;
/// The width of each: processor, memory, disk, network and graphics. "999 Mbps" needs the most.
const COLUMNS: [f32; 5] = [64., 60., 46., 82., 66.];
const LINK: f32 = 44.;
/// The steps of the sentence, with the thickness of the line of the light (`system.md` 8.1).
const SIZES: [(&str, f32); 3] = [
    ("sentence-24", 4.),
    ("sentence-20", 3.),
    ("sentence-18", 3.),
];
const LINES: usize = 4;

/// The names under which its keys are bound.
pub(crate) const QUICK: &str = "QuickView";

/// Where the main window opens when the user leaves this one through a link or a button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goes {
    /// As it is, or with the page Now.
    Open,
    To(PageRef),
    /// Look back over the hours around this finding, by the time when it began.
    Event(i64),
    /// As it is, and one minute is recorded there.
    Record,
}

type Opens = Rc<dyn Fn(Goes, &mut App)>;
type Fits = Rc<dyn Fn(f32, &mut Window, &mut App)>;

/// What the app does for this window.
pub struct QuickStarted {
    /// Brings the main window. This one closes by itself.
    pub open: Opens,
    /// Gives the window this height, and keeps its place at the taskbar.
    pub fit: Fits,
    pub utc_offset: fn() -> i64,
    /// Windows 11 rounds the corners of a window.
    pub is_round: bool,
}

pub struct QuickView {
    source: Arc<dyn ProbeSource>,
    actions: Arc<dyn Actions>,
    history: Arc<dyn HistoryControl>,
    texts: Arc<Texts>,
    started: QuickStarted,
    /// What came of the click on the button.
    said: Option<Said>,
    /// What the window said when the pointer or the keyboard came to the button. It stays until they
    /// leave, so that a click or a key never meets another button.
    held: Option<Arc<Snapshot>>,
    /// The pointer is over the button.
    over: bool,
    /// The button was pressed. The answer comes also while the pointer or the keyboard is still there.
    pressed: bool,
    /// The last hour, for its newest finding.
    hour: look_back::Asked,
    focus: FocusHandle,
    /// Of the button, where the keyboard begins, and of the words that lead somewhere.
    button_focus: FocusHandle,
    word_focus: [FocusHandle; stops::ALSO],
    _focus_lost: Subscription,
    /// The height and the name that the window has.
    high: f32,
    name: String,
    _news: Task<()>,
}

/// What the window says now.
struct Shown {
    sentence: Sentence,
    size: usize,
    block: Block,
    /// Calm: the newest finding of the last hour, with the time when it began.
    event: Option<(i64, String)>,
    also: Vec<Sentence>,
}

impl QuickView {
    pub fn new(
        source: Arc<dyn ProbeSource>,
        actions: Arc<dyn Actions>,
        history: Arc<dyn HistoryControl>,
        texts: Arc<Texts>,
        started: QuickStarted,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        begin(&texts, window, cx);
        let news = source.subscribe(Consumer::Flyout);
        let news = cx.spawn(async move |this, cx| {
            while news.recv().await.is_ok() {
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        });
        source.set_demand(
            Consumer::Flyout,
            Demand {
                surface: Surface::Visible,
                page: Page::Now,
                columns: ColumnSet::EMPTY,
                rows: Default::default(),
                signals: SignalSet::EMPTY,
            },
        );
        let seen = source.clone();
        cx.on_release(move |_, _| seen.set_demand(Consumer::Flyout, Demand::none()))
            .detach();
        // It was active and is not any more: the user clicked somewhere else.
        let mut was_active = false;
        cx.observe_window_activation(window, move |_, window, _| {
            if window.is_window_active() {
                was_active = true;
            } else if was_active {
                window.remove_window();
            }
        })
        .detach();
        let focus = cx.focus_handle();
        let stop = || cx.focus_handle().tab_index(0).tab_stop(true);
        let button_focus = stop();
        let word_focus = std::array::from_fn(|_| stop());
        let has_button = now::block(source.latest().as_deref(), &texts)
            .button
            .is_some();
        window.focus(if has_button { &button_focus } else { &focus }, cx);
        // The button goes once the app was asked to close.
        let lost = cx.on_focus_lost(window, |this, window, cx| window.focus(&this.focus, cx));
        let mut view = Self {
            source,
            actions,
            history,
            texts,
            started,
            said: None,
            held: None,
            over: false,
            pressed: false,
            hour: look_back::Asked {
                range: 0,
                ..look_back::Asked::default()
            },
            focus,
            button_focus,
            word_focus,
            _focus_lost: lost,
            high: 0.,
            name: String::new(),
            _news: news,
        };
        view.ask_hour(cx);
        view
    }

    /// Reads the last hour, on a thread of its own. The window is there only for moments, so once is
    /// enough.
    fn ask_hour(&mut self, cx: &mut Context<Self>) {
        let Some(now) = self.source.latest().map(|snapshot| snapshot.unix_s) else {
            return;
        };
        if !self.history.state().keep {
            return;
        }
        let time = look_back::RANGES[0].time(now, (self.started.utc_offset)());
        let history = self.history.clone();
        cx.spawn(async move |this, cx| {
            let answer = cx
                .background_spawn(async move { history.look_back(time) })
                .await;
            let _ = this.update(cx, |this, cx| {
                if answer.step_s > 0 {
                    this.hour.answer = Some((time, answer));
                    cx.notify();
                }
            });
        })
        .detach();
    }

    #[cfg(test)]
    pub(super) fn said(&self) -> Option<&Said> {
        self.said.as_ref()
    }

    /// The sentence waits while the pointer is over the button, or the keyboard is on it. Where nobody
    /// uses the keyboard, it is on the button only because it begins there. Many programs switch the
    /// screen reader on in the window, so that says nothing about who is there.
    fn hold(&mut self, window: &Window) {
        let keys = window.last_input_was_keyboard();
        if !self.over && !(keys && self.button_focus.is_focused(window)) {
            self.held = None;
            self.pressed = false;
        } else if self.held.is_none() && !self.pressed {
            self.held = self.source.latest();
        }
    }

    /// What came of a press on the button, which the screen reader tells by itself. The sentence is
    /// the name of the window.
    fn aloud(&self) -> String {
        let said = self.said.as_ref();
        said.and_then(|said| said.text(self.source.latest().as_deref(), &self.texts))
            .unwrap_or_default()
    }

    fn shown(&self, window: &Window) -> Shown {
        let latest = self.source.latest();
        let snapshot = self.held.as_ref().or(latest.as_ref()).map(Arc::as_ref);
        let verdict = now::verdict(snapshot);
        let sentence = now::sentence(snapshot, &self.texts);
        let mut block = now::block(snapshot, &self.texts);
        if let Some(said) = &self.said {
            said.put_into(&mut block, snapshot, &self.texts);
            // "Asked." stands in the place of the button until the app has closed.
            let asks = |button: &Button| {
                matches!(button.action, ActionId::AskToClose | ActionId::AskToReopen)
            };
            if said.text(snapshot, &self.texts).is_some() {
                block.button = block.button.filter(|button| !asks(button));
            }
        }
        let calm = verdict.state == VerdictState::Calm;
        let event = snapshot.filter(|_| calm).and_then(|snapshot| {
            let state = self.history.state();
            let offset = (self.started.utc_offset)();
            let texts = &self.texts;
            look_back::page(
                &self.hour,
                state.keep,
                state.keep_days,
                offset,
                snapshot,
                texts,
            )
            .newest
        });
        let tokens = Tokens::get();
        let fits = |size: &usize| {
            let role = tokens.role(SIZES[*size].0);
            let paragraphs = sentence.paragraphs.iter();
            let all: usize = paragraphs
                .map(|spans| lines(window, spans, role, INNER))
                .sum();
            all <= LINES
        };
        let size = (0..SIZES.len()).find(fits).unwrap_or(SIZES.len() - 1);
        let also = if verdict.state == VerdictState::Checking {
            Vec::new()
        } else {
            block.also.clone()
        };
        Shown {
            sentence,
            size,
            block,
            event,
            also,
        }
    }

    /// How high the window has to be. It counts what `render` draws.
    fn needed(&self, shown: &Shown, window: &Window) -> f32 {
        let tokens = Tokens::get();
        let (body, small) = (tokens.role("body"), tokens.role("small"));
        let line = |role: TypeRole| f32::from(role.line);
        let words = |sentence: &Sentence, role| height(window, sentence, role, INNER);
        let block = &shown.block;
        let mut high = 2. * BORDER + TOP;
        if block.state.is_some() {
            high += line(small) + 4.;
        }
        high += words(&shown.sentence, tokens.role(SIZES[shown.size].0));
        if block.progress.is_some() {
            high += NOTE + line(body);
        }
        if block.button.is_some() {
            high += GAP + BUTTON;
        }
        if let Some(note) = &block.note {
            high += NOTE + words(&plain(note), small);
        }
        if shown.event.is_some() {
            high += GAP + line(body);
        }
        if !shown.also.is_empty() {
            high += GAP;
            high += shown.also.iter().map(|one| words(one, body)).sum::<f32>();
        }
        (high + GAP + 2. + READINGS + LINK).ceil()
    }

    fn leave(&mut self, goes: Goes, window: &mut Window, cx: &mut App) {
        (self.started.open.clone())(goes, cx);
        window.remove_window();
    }

    fn carry_out(
        &mut self,
        action: ActionId,
        app: Option<GroupId>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            ActionId::AskToClose | ActionId::AskToReopen => {
                let (source, actions) = (self.source.as_ref(), self.actions.as_ref());
                if let Some(said) = now::ask_to_close(app, source, actions, &self.texts) {
                    self.said = Some(said);
                }
                // From here on it has to follow what the app does.
                (self.held, self.pressed) = (None, true);
            }
            ActionId::OpenPage(to) => self.leave(Goes::To(to), window, cx),
            ActionId::OpenSettings(link) => {
                cx.open_url(link.uri());
                window.remove_window();
            }
            ActionId::CoolingHelp => self.said = Some(Said::CoolingTips),
            // The answer is the next sentence, so the window stays.
            ActionId::StillSlow => {
                self.actions.user_marked(UserMark::StillSlow);
                (self.held, self.pressed) = (None, true);
            }
            // It goes on after this small window has closed.
            ActionId::RecordMinute => self.leave(Goes::Record, window, cx),
            // It is not shown: `now::block`.
            ActionId::AboutService => {}
        }
        cx.notify();
    }

    fn press(&mut self, button: &Button, window: &mut Window, cx: &mut Context<Self>) {
        if button.action != ActionId::StillSlow {
            self.actions.user_marked(UserMark::ActionUsed);
        }
        self.carry_out(button.action, button.app, window, cx);
    }

    fn button(
        &self,
        button: &Button,
        palette: &Palette,
        body: TypeRole,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let face = if button.outlined {
            div()
                .border_1()
                .border_color(palette.control_edge)
                .text_color(palette.ink)
        } else {
            div().bg(palette.accent).text_color(on(palette.accent))
        };
        let pressed = button.clone();
        // A button that does something else is another one: the press of a screen reader on the one
        // it has read never meets the one that came in its place.
        let does = format!("{:?} {:?}", button.action, button.app);
        let face = face
            .id(gpui_kit::ElementId::Name(does.into()))
            .debug_selector(|| "quick-button".to_owned())
            .role(Role::Button)
            .aria_label(button.label.clone())
            .track_focus(&self.button_focus)
            .stop(palette)
            .h(px(BUTTON))
            .max_w_full()
            .px(px(16.))
            .flex()
            .reading()
            .items_center()
            .rounded(px(4.))
            .text_size(body.size)
            .font_weight(body.strong)
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, window, cx| this.press(&pressed, window, cx)))
            .child(div().min_w_0().truncate().child(button.label.clone()));
        // The place stays while the button in it changes, and so the pointer stays over it.
        div()
            .id("quick-button-place")
            .mt(px(GAP))
            .max_w_full()
            .on_hover(cx.listener(|this, over: &bool, _, cx| {
                (this.over, this.pressed) = (*over, false);
                cx.notify();
            }))
            .child(face)
    }
}

/// A quiet link with a rule under it.
fn link(
    id: &'static str,
    words: String,
    body: TypeRole,
    palette: &Palette,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    text(body)
        .id(id)
        .debug_selector(|| id.to_owned())
        .role(Role::Link)
        .aria_label(words.clone())
        .stop(palette)
        .max_w_full()
        .truncate()
        .cursor_pointer()
        .text_color(palette.ink)
        .underline()
        .text_decoration_color(palette.rule_strong)
        .hover(|style| style.text_decoration_color(palette.ink))
        .child(words)
}

impl Render for QuickView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Tokens::get().now(cx.theme().mode.is_dark());
        let tokens = Tokens::get();
        let (body, small, value) = (
            tokens.role("body"),
            tokens.role("small"),
            tokens.role("value"),
        );
        self.hold(window);
        let shown = self.shown(window);
        // It is not there to tell that the pointer left it.
        self.over &= shown.block.button.is_some();
        let needed = self.needed(&shown, window);
        if needed != self.high {
            self.high = needed;
            let fit = self.started.fit.clone();
            // Not while this window is drawn: Windows answers at once, and asks it things.
            window.defer(cx, move |window, cx| fit(needed, window, cx));
        }

        // For a screen reader, and for whoever looks for the window.
        let name = shown.sentence.plain();
        if name != self.name {
            window.set_window_title(&name);
            self.name = name;
        }

        let latest = self.source.latest();
        let snapshot = self.held.as_ref().or(latest.as_ref()).map(Arc::as_ref);
        let verdict = now::verdict(snapshot);
        let links = now::links(snapshot);
        let (role, thick) = SIZES[shown.size];
        let words = tokens.role(role);
        let light = (!now::outlined(&verdict) && verdict.state == VerdictState::Finding)
            .then_some((palette.lit, thick));
        let sentence = shown.sentence.paragraphs.iter().enumerate();
        // The words that lead somewhere, counted over the paragraphs.
        let mut leads = self.word_focus.iter().enumerate();
        let sentence = sentence.map(|(at, spans)| {
            let (ranges, actions) = clicks(spans, links);
            let said: String = spans.iter().map(|span| span.text.as_str()).collect();
            let spans = lit_paragraph(spans, words.strong, palette.rule_strong, light);
            let mut stops = Vec::new();
            for (range, action) in ranges.iter().zip(&actions) {
                let Some((place, focus)) = leads.next() else {
                    break;
                };
                let heard = said.get(range.clone()).unwrap_or_default();
                let heard = heard_link(&self.texts, heard, *action);
                let action = *action;
                let press = cx.listener(move |this, _: &gpui_kit::ClickEvent, window, cx| {
                    this.carry_out(action, None, window, cx);
                });
                let (layout, range) = (spans.layout().clone(), range.clone());
                stops.push(stops::word(
                    place, focus, layout, range, heard, &palette, press,
                ));
            }
            let view = cx.weak_entity();
            let spans = InteractiveText::new(("quick-sentence", at), spans).on_click(
                ranges,
                move |which, window, cx| {
                    let _ = view.update(cx, |this, cx| {
                        this.carry_out(actions[which], None, window, cx);
                    });
                },
            );
            div().relative().w_full().child(spans).children(stops)
        });
        let sentence: Vec<_> = sentence.collect();
        let block = &shown.block;
        let state = block.state.clone().map(|state| {
            text(small)
                .id("quick-state")
                .a11y_words(state.clone())
                .font_weight(small.strong)
                .mb(px(4.))
                .child(state)
        });
        let progress = block.progress.map(|(count, needed)| {
            let number = |count: u32| tasklumen_i18n::Value::Number(f64::from(count));
            let args = [("count", number(count)), ("needed", number(needed))];
            let label = self.texts.text("checking-progress", &args);
            let label = label.unwrap_or_default();
            text(body)
                .id("quick-progress")
                .a11y_words(label.clone())
                .mt(px(NOTE))
                .text_color(palette.ink_2)
                .child(label)
        });
        let button = block.button.as_ref();
        let button = button.map(|button| self.button(button, &palette, body, cx));
        let note = block.note.clone().map(|note| {
            text(small)
                .id("quick-note")
                .debug_selector(|| "quick-note".to_owned())
                .a11y_words(note.clone())
                .w_full()
                .mt(px(NOTE))
                .text_color(palette.ink_2)
                .child(note)
        });
        let event = shown.event.map(|(at, line)| {
            let line = link("quick-event", line, body, &palette);
            line.mt(px(GAP))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.leave(Goes::Event(at), window, cx);
                }))
        });
        let also = (!shown.also.is_empty()).then(|| {
            let found = shown.also.iter().flat_map(|one| one.paragraphs.iter());
            let heard: Vec<_> = shown.also.iter().map(Sentence::plain).collect();
            text(body)
                .id("quick-also")
                .a11y_words(heard.join(" "))
                .w_full()
                .mt(px(GAP))
                .text_color(palette.ink_2)
                .children(found.map(|spans| paragraph(spans, body.strong, palette.rule_strong)))
        });
        // The readings go on while the sentence is held.
        let readings = now::readings(latest.as_deref(), &self.texts);
        let readings = h_flex()
            .id("quick-readings")
            .debug_selector(|| "quick-readings".to_owned())
            .w_full()
            .h(px(READINGS + 2.))
            .mt(px(GAP))
            .border_y_1()
            .border_color(palette.rule)
            .items_center()
            .children(readings.into_iter().zip(COLUMNS).enumerate().map(
                |(at, (reading, wide))| {
                    v_flex()
                        .id(("quick-reading", at))
                        .measures(&reading)
                        .flex_none()
                        .w(px(wide))
                        .child(text(small).text_color(palette.ink_2).child(reading.name))
                        .child(text(value).font_weight(value.strong).child(reading.value))
                },
            ));
        let open = self.texts.text("tray-open", &[]).unwrap_or_default();
        let open = link("quick-open", open, body, &palette).on_click(cx.listener(
            |this, _, window, cx| {
                this.leave(Goes::Open, window, cx);
            },
        ));
        let main = shown.block.button.clone();
        let aloud = self.aloud();
        div()
            .id("quick")
            .debug_selector(|| "quick".to_owned())
            .role(Role::Group)
            .aria_label(self.name.clone())
            .a11y_synthetic_children(move |tree| told_aloud(tree, aloud.into()))
            .key_context(QUICK)
            .track_focus(&self.focus)
            .on_action(|_: &crate::Cancel, window, _| window.remove_window())
            .on_action(cx.listener(move |this, _: &crate::Confirm, window, cx| {
                // Enter on a link is for the link.
                let is_main = this.focus.is_focused(window) || this.button_focus.is_focused(window);
                match main.as_ref().filter(|_| is_main) {
                    Some(button) => this.press(button, window, cx),
                    None => cx.propagate(),
                }
            }))
            .on_action(cx.listener(|_, _: &NextStop, window, cx| {
                window.focus_next(cx);
                cx.notify();
            }))
            .on_action(cx.listener(|_, _: &PreviousStop, window, cx| {
                window.focus_prev(cx);
                cx.notify();
            }))
            .size_full()
            .overflow_y_scroll()
            .bg(palette.raise)
            .border(px(BORDER))
            .border_color(palette.rule_strong)
            .when(self.started.is_round, |window| window.rounded(px(8.)))
            .text_color(palette.ink)
            .child(
                v_flex()
                    .w_full()
                    .items_s()
                    .text_start()
                    .px(px(SIDE))
                    .pt(px(TOP))
                    .children(state)
                    .child(
                        v_flex()
                            .id("quick-words")
                            .debug_selector(|| "quick-words".to_owned())
                            .a11y_title(self.name.clone())
                            .w_full()
                            .font_family(words.family)
                            .font_weight(words.weight)
                            .text_size(words.size)
                            .line_height(words.line)
                            .children(sentence),
                    )
                    .children(progress)
                    .children(button)
                    .children(note)
                    .children(event)
                    .children(also)
                    .child(readings)
                    .child(
                        h_flex()
                            .id("quick-end")
                            .debug_selector(|| "quick-end".to_owned())
                            .w_full()
                            .h(px(LINK))
                            .child(open),
                    ),
            )
    }
}

impl MainView {
    /// Opens what the small window at the tray led to.
    pub fn go(&mut self, goes: Goes, window: &mut Window, cx: &mut Context<Self>) {
        match goes {
            Goes::Open => {}
            Goes::To(to) => self.open_at(to, window, cx),
            Goes::Event(at) => self.open_look_back(1, Some(at), window, cx),
            Goes::Record => self.record_minute(cx),
        }
        cx.notify();
    }
}

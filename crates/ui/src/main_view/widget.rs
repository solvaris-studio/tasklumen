//! The floating widget (`system-surfaces.md` 2.5): what slows the PC down and the five readings, in a
//! small window that stays on top. A click opens Tasklumen, and whoever drags it moves it.

use super::{
    begin, lit_paragraph,
    now_page::{height, text},
    performance::tube,
};
use crate::{
    now::{self, Reading},
    performance::standing,
    theme::{Palette, Tokens, TypeRole},
};
use gpui_kit::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement as _, Pixels, Point, Render, Styled as _, Task,
    TextRun, Window,
    component::{ActiveTheme as _, h_flex, v_flex},
    div, font,
    prelude::FluentBuilder as _,
    px,
};
use std::{rc::Rc, sync::Arc};
use tasklumen_core::{
    model::{Consumer, Demand, ProbeSource, SignalId, SignalSet, Snapshot, Surface},
    rules::{Standing, VerdictState},
};
use tasklumen_i18n::{Sentence, Texts};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WidgetSize {
    /// Five tubes and a few words.
    Small,
    /// The sentence over five tubes.
    Medium,
    /// The sentence over the five readings.
    Large,
}

impl WidgetSize {
    pub const ALL: [Self; 3] = [Self::Small, Self::Medium, Self::Large];
}

const BORDER: f32 = 1.;
const SIDE: f32 = 16.;
/// Above the sentence, and below each part.
const TOP: f32 = 12.;
const GAP: f32 = 14.;
/// More below the sentence if the line of the light lies under its last line.
const LIGHT: f32 = 6.;
const THICK: f32 = 3.;
const ROLE: &str = "sentence-18";

const SMALL_HIGH: f32 = 40.;
const SMALL_SIDE: f32 = 14.;
/// From the tubes to the words.
const SMALL_GAP: f32 = 20.;
const MEDIUM: f32 = 304.;
const LARGE: f32 = 400.;
/// Width, height and the space between two tubes.
const SMALL_TUBE: [f32; 3] = [6., 22., 12.];
const MEDIUM_TUBE: [f32; 3] = [8., 24., 16.];
const LARGE_TUBE: [f32; 3] = [6., 34., 10.];
/// The width of each reading of the large one: processor, memory, disk, network and graphics.
const COLUMNS: [f32; 5] = [84., 78., 54., 84., 66.];
/// The pointer moved so far with the button down: the user drags, and does not click.
const DRAG: f32 = 4.;

/// What the readings need. The sentence asks for nothing: the rules run anyway.
const SIGNALS: [SignalId; 7] = [
    SignalId::CpuTotal,
    SignalId::MemTotal,
    SignalId::MemAvailable,
    SignalId::DiskActive,
    SignalId::NicRx,
    SignalId::NicTx,
    SignalId::GpuLoad,
];

type Does = Rc<dyn Fn(&mut Window, &mut App)>;
type Fits = Rc<dyn Fn(f32, f32, &mut Window, &mut App)>;

/// What the app does for this window.
pub struct WidgetStarted {
    pub size: WidgetSize,
    /// Brings the main window.
    pub open: Does,
    /// Moves this window with the pointer, until the button is up.
    pub drag: Does,
    /// Shows the menu at the pointer.
    pub menu: Does,
    /// Gives the window this width and height, and keeps the corner where it stands.
    pub fit: Fits,
    /// Windows 11 rounds the corners of a window.
    pub is_round: bool,
}

pub struct Widget {
    source: Arc<dyn ProbeSource>,
    texts: Arc<Texts>,
    started: WidgetStarted,
    size: WidgetSize,
    /// What it shows now. It is drawn again only when this changes.
    face: Face,
    /// Where the button went down.
    pressed: Option<Point<Pixels>>,
    /// The size and the name that the window has.
    fits: (f32, f32),
    name: String,
    _news: Task<()>,
}

/// What one size shows of a snapshot, and no more.
#[derive(Clone, Debug, PartialEq)]
enum Face {
    Small {
        words: String,
        tubes: [Option<u16>; 5],
        lit: Option<usize>,
    },
    Medium {
        sentence: Sentence,
        is_lit: bool,
        tubes: [Option<u16>; 5],
    },
    Large {
        sentence: Sentence,
        is_lit: bool,
        tubes: [Option<u16>; 5],
        /// The names and the values.
        readings: Box<[(String, String); 5]>,
    },
}

impl Face {
    fn new(size: WidgetSize, snapshot: Option<&Snapshot>, texts: &Texts) -> Self {
        let verdict = now::verdict(snapshot);
        let is_lit = verdict.state == VerdictState::Finding && !now::outlined(&verdict);
        let readings = now::readings(snapshot, texts);
        let tubes = |[_, high, _]: [f32; 3]| readings.each_ref().map(|one| filled(one, high));
        match size {
            WidgetSize::Small => Self::Small {
                // Without the name of the app: there is no room for it.
                words: now::short(snapshot, texts).pop().unwrap_or_default(),
                tubes: tubes(SMALL_TUBE),
                lit: snapshot.filter(|_| is_lit).and_then(to_blame),
            },
            WidgetSize::Medium => Self::Medium {
                sentence: now::sentence(snapshot, texts),
                is_lit,
                tubes: tubes(MEDIUM_TUBE),
            },
            WidgetSize::Large => Self::Large {
                sentence: now::sentence(snapshot, texts),
                is_lit,
                tubes: tubes(LARGE_TUBE),
                readings: Box::new(readings.map(|one| (one.name, one.value))),
            },
        }
    }
}

fn demand(is_visible: bool) -> Demand {
    if is_visible {
        Demand {
            surface: Surface::Visible,
            signals: SignalSet::of(&SIGNALS),
            ..Demand::none()
        }
    } else {
        Demand::none()
    }
}

/// How many pixels of a tube of this height are full.
fn filled(reading: &Reading, high: f32) -> Option<u16> {
    reading
        .fill
        .map(|fill| ((high - 4.) * fill.clamp(0., 1.)).round() as u16)
}

/// The reading that a rule reports: only its tube carries the light.
fn to_blame(snapshot: &Snapshot) -> Option<usize> {
    now::behind(Some(snapshot))
        .iter()
        .position(|view| view.is_some_and(|view| standing(snapshot, view) == Some(Standing::Over)))
}

impl Widget {
    pub fn new(
        source: Arc<dyn ProbeSource>,
        texts: Arc<Texts>,
        started: WidgetStarted,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        begin(&texts, window, cx);
        let news = source.subscribe(Consumer::Widget);
        let news = cx.spawn(async move |this, cx| {
            while news.recv().await.is_ok() {
                if this.update(cx, |this, cx| this.look(cx)).is_err() {
                    break;
                }
            }
        });
        source.set_demand(Consumer::Widget, demand(true));
        // It makes room for a film or a game, and then nothing is read for it.
        let hidden = source.clone();
        window
            .observe_window_visibility(move |visibility, _, _| {
                hidden.set_demand(Consumer::Widget, demand(visibility.is_visible()));
            })
            .detach();
        let seen = source.clone();
        cx.on_release(move |_, _| seen.set_demand(Consumer::Widget, Demand::none()))
            .detach();
        let size = started.size;
        Self {
            face: Face::new(size, source.latest().as_deref(), &texts),
            source,
            texts,
            started,
            size,
            pressed: None,
            fits: (0., 0.),
            name: String::new(),
            _news: news,
        }
    }

    pub fn size(&self) -> WidgetSize {
        self.size
    }

    pub fn set_size(&mut self, size: WidgetSize, cx: &mut Context<Self>) {
        if self.size != size {
            self.size = size;
            self.look(cx);
        }
    }

    /// The few words of the small one, and which tube carries the light.
    #[cfg(test)]
    pub(super) fn small(&self) -> Option<(String, Option<usize>)> {
        match &self.face {
            Face::Small { words, lit, .. } => Some((words.clone(), *lit)),
            _ => None,
        }
    }

    /// Draws again only if something on it looks different now.
    pub(super) fn look(&mut self, cx: &mut Context<Self>) {
        let face = Face::new(self.size, self.source.latest().as_deref(), &self.texts);
        if face != self.face {
            self.face = face;
            cx.notify();
        }
    }

    /// How large the window has to be for what it shows.
    fn needed(&self, window: &Window) -> (f32, f32) {
        let tokens = Tokens::get();
        let words = |sentence: &Sentence, is_lit: bool, wide: f32| {
            let inner = wide - 2. * (SIDE + BORDER);
            let light = if is_lit && ends_lit(sentence) {
                LIGHT
            } else {
                0.
            };
            height(window, sentence, tokens.role(ROLE), inner) + light
        };
        let below = |[_, high, _]: [f32; 3]| TOP + GAP + high + GAP + 2. * BORDER;
        match &self.face {
            Face::Small { words, .. } => {
                let [tube, _, between] = SMALL_TUBE;
                let tubes = 5. * tube + 4. * between;
                let words = width_of(window, words, tokens.role("body"));
                let wide = 2. * (SMALL_SIDE + BORDER) + tubes + SMALL_GAP + words;
                (wide.ceil(), SMALL_HIGH)
            }
            Face::Medium {
                sentence, is_lit, ..
            } => (
                MEDIUM,
                (words(sentence, *is_lit, MEDIUM) + below(MEDIUM_TUBE)).ceil(),
            ),
            Face::Large {
                sentence, is_lit, ..
            } => (
                LARGE,
                (words(sentence, *is_lit, LARGE) + below(LARGE_TUBE)).ceil(),
            ),
        }
    }

    /// The sentence, and the readings without their tubes: for a screen reader, and for whoever looks
    /// for the window.
    fn title(&self) -> String {
        let snapshot = self.source.latest();
        let mut title = now::sentence(snapshot.as_deref(), &self.texts).plain();
        for one in now::readings(snapshot.as_deref(), &self.texts) {
            title.push_str(&format!(" {} {}.", one.name, one.value));
        }
        title
    }

    fn down(&mut self, event: &MouseDownEvent, _: &mut Window, _: &mut Context<Self>) {
        self.pressed = Some(event.position);
    }

    fn moved(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(from) = self.pressed else {
            return;
        };
        if event.pressed_button != Some(MouseButton::Left) {
            self.pressed = None;
            return;
        }
        let way = event.position - from;
        if f32::from(way.x).abs().max(f32::from(way.y).abs()) >= DRAG {
            // From here on Windows moves it, and the button comes up there.
            self.pressed = None;
            (self.started.drag.clone())(window, cx);
        }
    }

    fn up(&mut self, _: &MouseUpEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.pressed.take().is_some() {
            (self.started.open.clone())(window, cx);
        }
    }
}

/// Whether the light lies under the end of the sentence.
fn ends_lit(sentence: &Sentence) -> bool {
    let last = sentence.paragraphs.last().and_then(|spans| {
        let mut spans = spans.iter().rev();
        spans.find(|span| span.text.chars().any(char::is_alphanumeric))
    });
    last.is_some_and(|span| span.lit)
}

fn width_of(window: &Window, words: &str, role: TypeRole) -> f32 {
    let run = TextRun {
        len: words.len(),
        font: gpui_kit::Font {
            weight: role.weight,
            ..font(role.family)
        },
        color: gpui_kit::black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window
        .text_system()
        .shape_line(words.to_owned().into(), role.size, &[run], None);
    f32::from(line.width)
}

fn tubes(
    full: &[Option<u16>; 5],
    lit: Option<usize>,
    [wide, high, between]: [f32; 3],
    palette: &Palette,
) -> impl IntoElement + use<> {
    let tubes = full.iter().enumerate().map(|(at, full)| {
        let fill = full.map(|full| f32::from(full) / (high - 4.));
        tube(fill, lit == Some(at), wide, high, palette)
    });
    h_flex()
        .debug_selector(|| "widget-tubes".to_owned())
        .flex_none()
        .gap(px(between))
        .children(tubes.collect::<Vec<_>>())
}

fn sentence_view(sentence: &Sentence, is_lit: bool, palette: &Palette) -> impl IntoElement + use<> {
    let words = Tokens::get().role(ROLE);
    let light = is_lit.then_some((palette.lit, THICK));
    let paragraphs = sentence.paragraphs.iter();
    let paragraphs: Vec<_> = paragraphs
        .map(|spans| lit_paragraph(spans, words.strong, palette.rule_strong, light))
        .collect();
    v_flex()
        .debug_selector(|| "widget-words".to_owned())
        .w_full()
        .font_family(words.family)
        .font_weight(words.weight)
        .text_size(words.size)
        .line_height(words.line)
        .children(paragraphs)
        .when(is_lit && ends_lit(sentence), |view| view.pb(px(LIGHT)))
}

impl Render for Widget {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Tokens::get().system(cx.theme().mode.is_dark()).clone();
        let tokens = Tokens::get();
        let (body, small, value) = (
            tokens.role("body"),
            tokens.role("small"),
            tokens.role("value"),
        );
        let needed = self.needed(window);
        if needed != self.fits {
            self.fits = needed;
            let fit = self.started.fit.clone();
            // Not while this window is drawn: Windows answers at once, and asks it things.
            window.defer(cx, move |window, cx| fit(needed.0, needed.1, window, cx));
        }
        let name = self.title();
        if name != self.name {
            window.set_window_title(&name);
            self.name = name;
        }
        let inside: AnyElement = match &self.face {
            Face::Small {
                words,
                tubes: full,
                lit,
            } => h_flex()
                .size_full()
                .px(px(SMALL_SIDE))
                .gap(px(SMALL_GAP))
                .child(tubes(full, *lit, SMALL_TUBE, &palette))
                .child(text(body).flex_none().child(words.clone()))
                .into_any_element(),
            Face::Medium {
                sentence,
                is_lit,
                tubes: full,
            } => v_flex()
                .w_full()
                .px(px(SIDE))
                .pt(px(TOP))
                .gap(px(GAP))
                .child(sentence_view(sentence, *is_lit, &palette))
                .child(tubes(full, None, MEDIUM_TUBE, &palette))
                .into_any_element(),
            Face::Large {
                sentence,
                is_lit,
                tubes: full,
                readings,
            } => {
                let [wide, high, between] = LARGE_TUBE;
                let columns = readings.iter().zip(full).zip(COLUMNS);
                let columns = columns.map(|(((name, reading), full), column)| {
                    let fill = full.map(|full| f32::from(full) / (high - 4.));
                    h_flex()
                        .flex_none()
                        .w(px(column))
                        .gap(px(between))
                        .child(tube(fill, false, wide, high, &palette))
                        .child(
                            v_flex()
                                .child(text(small).text_color(palette.ink_2).child(name.clone()))
                                .child(
                                    text(value).font_weight(value.strong).child(reading.clone()),
                                ),
                        )
                });
                let columns: Vec<_> = columns.collect();
                v_flex()
                    .w_full()
                    .px(px(SIDE))
                    .pt(px(TOP))
                    .gap(px(GAP))
                    .child(sentence_view(sentence, *is_lit, &palette))
                    .child(
                        h_flex()
                            .debug_selector(|| "widget-tubes".to_owned())
                            .h(px(high))
                            .children(columns),
                    )
                    .into_any_element()
            }
        };
        div()
            .id("widget")
            .debug_selector(|| "widget".to_owned())
            .size_full()
            .overflow_hidden()
            .cursor_pointer()
            .bg(palette.raise)
            .border(px(BORDER))
            .border_color(palette.rule_strong)
            .when(self.started.is_round, |window| window.rounded(px(8.)))
            .text_color(palette.ink)
            .on_mouse_down(MouseButton::Left, cx.listener(Self::down))
            .on_mouse_move(cx.listener(Self::moved))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::up))
            .on_mouse_up(
                MouseButton::Right,
                cx.listener(|this, _, window, cx| (this.started.menu.clone())(window, cx)),
            )
            .child(inside)
    }
}

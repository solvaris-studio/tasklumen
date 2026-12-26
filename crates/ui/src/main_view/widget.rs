//! The floating widget (`system-surfaces.md` 2.5): what slows the PC down and the five readings, in a
//! small window that stays on top. A click opens Tasklumen, and whoever drags it moves it.

use super::{
    begin,
    grid::Reads as _,
    heard::Heard as _,
    lit_paragraph,
    now_page::{height, text},
    performance::tube,
};
use crate::direction::{Sides as _, h_flex};
use crate::{
    now::{self, Reading},
    performance::standing,
    theme::{self, Palette, Tokens, TypeRole},
};
use gpui_kit::{
    AnyElement, App, AppContext as _, Bounds, Context, Entity, InteractiveElement as _,
    IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _,
    Pixels, Point, Render, Role, StatefulInteractiveElement as _, Styled as _, Task, TextRun,
    Window, accesskit,
    base::{Placement, TooltipOverlay, TooltipRequest},
    component::{ActiveTheme as _, ElementExt as _, tooltip::Tooltip, v_flex},
    div, font,
    prelude::FluentBuilder as _,
    px,
};
use std::{cell::RefCell, rc::Rc, sync::Arc};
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
/// Where the tubes are in the window.
type Places = Rc<RefCell<[Bounds<Pixels>; 5]>>;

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
    /// A screen reader finds the readings here, so they have to be those of now.
    has_reader: bool,
    /// The tube under the pointer, what the hint says or said last, and the hint itself.
    over: Option<usize>,
    told: Option<String>,
    hints: Entity<TooltipOverlay>,
    places: Places,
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
        let (hidden, this) = (source.clone(), cx.weak_entity());
        window
            .observe_window_visibility(move |visibility, _, cx| {
                hidden.set_demand(Consumer::Widget, demand(visibility.is_visible()));
                let _ = this.update(cx, |this, cx| this.no_hint(cx));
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
            has_reader: false,
            over: None,
            told: None,
            hints: cx.new(|_| TooltipOverlay::new()),
            places: Places::default(),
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

    /// What the hint at the pointer says.
    #[cfg(test)]
    pub(super) fn told(&self) -> Option<&str> {
        self.told.as_deref()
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
        // A hint that is going keeps its last words.
        let told = self.hint().or_else(|| self.told.clone());
        let is_old = self.has_reader && self.title() != self.name;
        if face != self.face || told != self.told || is_old {
            self.face = face;
            self.told = told;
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

    /// What the tube under the pointer is, in the two sizes without names: its name and its value now.
    fn hint(&self) -> Option<String> {
        let at = self.over.filter(|_| self.size != WidgetSize::Large)?;
        let snapshot = self.source.latest();
        let readings = now::readings(snapshot.as_deref(), &self.texts);
        let one = readings.get(at)?;
        Some(format!("{} {}", one.name, one.value))
    }

    /// The pointer came to a tube, or left it. The words come after a moment, outside this window,
    /// which has no room for them.
    fn point_at(
        &mut self,
        tube: usize,
        is_over: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !is_over {
            if self.over == Some(tube) {
                self.over = None;
                self.hints
                    .update(cx, |hints, cx| hints.request_hide(window, cx));
            }
            return;
        }
        self.over = Some(tube);
        self.told = self.hint();
        let (Some(mut place), Some(_)) = (self.places.borrow().get(tube).copied(), &self.told)
        else {
            return;
        };
        // At the tube, but beside the whole widget: above the tubes is the sentence.
        place.origin.y = px(0.);
        place.size.height = window.viewport_size().height;
        let this = cx.weak_entity();
        let hint = TooltipRequest::new(place, move |window, cx| {
            let told = this.upgrade().and_then(|this| this.read(cx).told.clone());
            let words = move |_: &mut Window, _: &mut App| {
                div()
                    .debug_selector(|| "widget-hint".to_owned())
                    .child(told.clone().unwrap_or_default())
            };
            super::shapes::flat(Tooltip::element(words), cx).build(window, cx)
        });
        let hint = hint.with_placement(Placement::Bottom);
        self.hints
            .update(cx, |hints, cx| hints.request_show(hint, window, cx));
    }

    /// The user does something else with the widget, or it is not there.
    fn no_hint(&mut self, cx: &mut Context<Self>) {
        self.over = None;
        self.hints.update(cx, |hints, cx| hints.hide(cx));
    }

    fn down(&mut self, event: &MouseDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.no_hint(cx);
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

/// Tells what is at the pointer when it comes to a tube or leaves it.
type Points = Rc<dyn Fn(usize, bool, &mut Window, &mut App)>;

/// The tubes, each with the room around it up to the middle between two, where the pointer finds it.
fn tubes(
    readings: &[Reading; 5],
    full: &[Option<u16>; 5],
    lit: Option<usize>,
    [wide, high, between]: [f32; 3],
    palette: &Palette,
    places: &Places,
    points: &Points,
) -> impl IntoElement + use<> {
    let tubes = full
        .iter()
        .zip(readings)
        .enumerate()
        .map(|(at, (full, reading))| {
            let fill = full.map(|full| f32::from(full) / (high - 4.));
            let (places, points) = (places.clone(), points.clone());
            div()
                .id(("widget-tube", at))
                .debug_selector(move || format!("widget-tube-{at}"))
                .measures(reading)
                .flex_none()
                .mx(px(-between / 2.))
                .px(px(between / 2.))
                .on_hover(move |is_over, window, cx| points(at, *is_over, window, cx))
                .on_prepaint(move |bounds, _, _| {
                    if let Some(place) = places.borrow_mut().get_mut(at) {
                        *place = bounds;
                    }
                })
                .child(tube(fill, lit == Some(at), wide, high, palette))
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
        .id("widget-words")
        .debug_selector(|| "widget-words".to_owned())
        .a11y_words(sentence.plain())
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
        let palette = Tokens::get().now(cx.theme().mode.is_dark());
        theme::dress(&palette, cx);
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
        let this = cx.weak_entity();
        let points: Points = Rc::new(move |tube, is_over, window, cx| {
            let _ = this.update(cx, |this, cx| this.point_at(tube, is_over, window, cx));
        });
        let places = self.places.clone();
        self.has_reader = window.is_a11y_active();
        let latest = self.source.latest();
        let heard = now::readings(latest.as_deref(), &self.texts);
        let inside: AnyElement = match &self.face {
            Face::Small {
                words,
                tubes: full,
                lit,
            } => h_flex()
                .size_full()
                .px(px(SMALL_SIDE))
                .gap(px(SMALL_GAP))
                .child(tubes(
                    &heard, full, *lit, SMALL_TUBE, &palette, &places, &points,
                ))
                .child(
                    text(body)
                        .id("widget-words")
                        // There is no room for the whole sentence, but it can be heard.
                        .a11y_words(now::sentence(latest.as_deref(), &self.texts).plain())
                        .flex_none()
                        .child(words.clone()),
                )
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
                .child(tubes(
                    &heard,
                    full,
                    None,
                    MEDIUM_TUBE,
                    &palette,
                    &places,
                    &points,
                ))
                .into_any_element(),
            Face::Large {
                sentence,
                is_lit,
                tubes: full,
                readings,
            } => {
                let [wide, high, between] = LARGE_TUBE;
                let columns = readings
                    .iter()
                    .zip(full)
                    .zip(COLUMNS)
                    .zip(&heard)
                    .enumerate();
                let columns = columns.map(|(at, ((((name, reading), full), column), heard))| {
                    let fill = full.map(|full| f32::from(full) / (high - 4.));
                    h_flex()
                        .id(("widget-reading", at))
                        .measures(heard)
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
            .role(Role::Button)
            .aria_label(self.texts.text("tray-open", &[]).unwrap_or_default())
            .on_a11y_action(accesskit::Action::Click, {
                let open = self.started.open.clone();
                move |_, window, cx| open(window, cx)
            })
            .size_full()
            .overflow_hidden()
            .cursor_pointer()
            .bg(palette.raise)
            .border(px(BORDER))
            .border_color(palette.rule_strong)
            .when(self.started.is_round, |window| {
                window.rounded(super::shapes::clip_radius(8.))
            })
            .text_color(palette.ink)
            .text_start()
            .on_mouse_down(MouseButton::Left, cx.listener(Self::down))
            .on_mouse_move(cx.listener(Self::moved))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::up))
            .on_mouse_up(
                MouseButton::Right,
                cx.listener(|this, _, window, cx| {
                    this.no_hint(cx);
                    (this.started.menu.clone())(window, cx);
                }),
            )
            .child(inside)
            .child(self.hints.clone())
    }
}

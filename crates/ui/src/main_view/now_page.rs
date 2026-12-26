//! The page Now (`system.md` 7 to 9): the sentence, the block of words, the picture beside it and the
//! five readings. What has no room leaves in a fixed order; the sentence, the reason and the button
//! always stay.

use super::{
    MainView,
    evidence::{self, Line, Place, Table},
    grid::Reads as _,
    heard::Heard as _,
    lit_paragraph,
    marked::Marked,
    pages::list_width,
    paragraph,
    shapes::{self, Drawn as _, Shapes as _},
    stops::{self, Stop as _},
    title_bar,
};
use crate::direction::{Sides as _, h_flex};
use crate::{
    now::{self, Block, Button, Chart, Said},
    processes::Measure,
    theme::{Palette, Tokens, TypeRole},
};
use gpui_kit::{
    AnyElement, ClickEvent, Context, Font, InteractiveElement as _, InteractiveText, IntoElement,
    ParentElement as _, Role, ScrollStrategy, StatefulInteractiveElement as _, Styled as _,
    TextRun, Window, component::v_flex, div, font, px,
};
use tasklumen_core::history::UserMark;
use tasklumen_core::model::{GroupId, Page, PageRef, PerfView, RowRef, Snapshot};
use tasklumen_core::rules::{ActionId, Verdict, VerdictState};
use tasklumen_i18n::{Sentence, Span, Texts, Value};

/// The margins of the page at both sides.
const SIDE: f32 = 40.;
/// The steps of the sentence, with the thickness of the line of the light (`system.md` 7.2, 8.1).
const SIZES: [(&str, f32); 7] = [
    ("sentence-56", 6.),
    ("sentence-48", 6.),
    ("sentence-40", 5.),
    ("sentence-36", 4.),
    ("sentence-32", 4.),
    ("sentence-28", 4.),
    ("sentence-24", 4.),
];
/// The sentence has at most this many lines.
const LINES: usize = 3;
/// The least height of the columns of a picture, and of those of the last hour.
const PLOT: f32 = 56.;
const HOUR: f32 = 72.;
/// What the last hour has above and under its columns: its heading, the distance and the times.
const HOUR_AROUND: f32 = 74.;
/// Between two columns of the last minute, at least and at most.
const PITCH: (f32, f32) = (3., 8.);

pub(super) fn text(role: TypeRole) -> gpui_kit::Div {
    div()
        .font_family(role.family)
        .font_weight(role.weight)
        .text_size(role.size)
        .line_height(role.line)
}

/// How many lines a paragraph takes in this width.
pub(super) fn lines(window: &Window, spans: &[Span], role: TypeRole, width: f32) -> usize {
    let words: String = spans.iter().map(|span| span.text.as_str()).collect();
    let runs: Vec<TextRun> = spans
        .iter()
        .map(|span| TextRun {
            len: span.text.len(),
            font: Font {
                weight: if span.lit || span.res || span.app || span.strong {
                    role.strong
                } else {
                    role.weight
                },
                ..font(role.family)
            },
            color: gpui_kit::black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        })
        .collect();
    let wrapped =
        window
            .text_system()
            .shape_text(words.into(), role.size, &runs, Some(px(width)), None);
    wrapped.map_or(1, |wrapped| {
        let lines = wrapped.iter().map(|line| line.wrap_boundaries().len() + 1);
        lines.sum::<usize>().max(1)
    })
}

/// How high a text of several paragraphs is.
pub(super) fn height(window: &Window, sentence: &Sentence, role: TypeRole, width: f32) -> f32 {
    let paragraphs = sentence.paragraphs.iter();
    let lines: usize = paragraphs
        .map(|spans| lines(window, spans, role, width))
        .sum();
    lines as f32 * f32::from(role.line)
}

pub(super) fn plain(words: &str) -> Sentence {
    Sentence {
        paragraphs: vec![vec![Span {
            text: words.to_owned(),
            ..Span::default()
        }]],
    }
}

/// The distances of the page in a layer of this size (`system.md` 5.4, 7.1 and 7.4).
#[derive(Clone, Copy, Debug)]
struct Space {
    /// The width of the text, and the height of the layer.
    width: f32,
    height: f32,
    narrow: bool,
    /// Narrow or low: smaller distances, and the readings without their second line.
    dense: bool,
    top: f32,
    /// Between the parts, and under the last one.
    gap: f32,
    bottom: f32,
    /// The first step of the sentence that is tried.
    first: usize,
}

impl Space {
    fn of(window: &Window) -> Self {
        let size = window.viewport_size();
        let layer = f32::from(size.width) - list_width(window);
        let height = f32::from(size.height) - title_bar::HEIGHT;
        let (narrow, low, tiny) = (layer < 760., height < 600., height < 470.);
        let dense = narrow || low;
        Self {
            width: layer - 2. * SIDE,
            height,
            narrow,
            dense,
            top: if tiny {
                16.
            } else if low {
                24.
            } else {
                40.
            },
            gap: if dense { 14. } else { 24. },
            bottom: if dense { 16. } else { 40. },
            first: if narrow || tiny {
                3
            } else if low {
                2
            } else {
                0
            },
        }
    }

    /// The width of the block of words beside a picture, or alone.
    fn block(self, beside: bool) -> f32 {
        if !beside {
            return self.width.min(600.);
        }
        let part = if self.narrow {
            self.width * 0.52
        } else {
            self.width / 2. - 16.
        };
        part.clamp(264., 420.).floor()
    }

    /// Between the block of words and the picture.
    fn beside(self) -> f32 {
        if self.narrow { 20. } else { 40. }
    }
}

/// What of the page is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Shape {
    /// The step of the sentence, from [`SIZES`].
    size: usize,
    /// The quiet link, and the line "how sure".
    link: bool,
    sure: bool,
    picture: bool,
}

/// The shapes in the order in which they are tried (`system.md` 7.3). `sizes` goes from the largest
/// to the smallest and has at least one.
fn shapes(sizes: &[usize]) -> Vec<Shape> {
    let whole = |size| Shape {
        size,
        link: true,
        sure: true,
        picture: true,
    };
    let mut all: Vec<Shape> = sizes
        .iter()
        .flat_map(|size| {
            let whole = whole(*size);
            [
                whole,
                Shape {
                    link: false,
                    ..whole
                },
            ]
        })
        .collect();
    let least = Shape {
        link: false,
        ..whole(sizes.last().copied().unwrap_or(SIZES.len() - 1))
    };
    for (sure, picture) in [(false, true), (true, false), (false, false)] {
        all.push(Shape {
            sure,
            picture,
            ..least
        });
    }
    all
}

/// The steps in which a sentence with these numbers of lines can stand: at most three lines, and the
/// largest one only if the next does not save a line. If none is left, the smallest of all.
fn sizes(first: usize, lines: impl Fn(usize) -> usize) -> Vec<usize> {
    let last = SIZES.len() - 1;
    let mut sizes: Vec<usize> = (first..last).filter(|size| lines(*size) <= LINES).collect();
    if sizes.starts_with(&[0, 1]) && lines(1) < lines(0) {
        sizes.remove(0);
    }
    if sizes.is_empty() {
        sizes.push(last);
    }
    sizes
}

impl MainView {
    pub(super) fn now_page(
        &self,
        snapshot: Option<&Snapshot>,
        palette: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let tokens = Tokens::get();
        let (lead, body, small, value) = (
            tokens.role("lead"),
            tokens.role("body"),
            tokens.role("small"),
            tokens.role("value-l"),
        );
        let verdict = now::verdict(snapshot);
        let calm = verdict.state == VerdictState::Calm;
        let outlined = now::outlined(&verdict);
        let sentence = now::sentence(snapshot, &self.texts);
        let mut block = now::block(snapshot, &self.texts);
        if self.paused {
            crate::speed::stands_still(&mut block, &verdict, &self.texts);
        }
        if let Some(said) = &self.said {
            said.put_into(&mut block, snapshot, &self.texts);
        }
        self.minute.put_into(&mut block, &self.texts);
        let links = now::links(snapshot);
        let space = Space::of(window);
        let line = |role: TypeRole| f32::from(role.line);

        // At the first start there is one thing to know, in the place of the other findings.
        let news = self.first_run();
        // The other findings. Calm shows them in the place of the reason.
        let also = !block.also.is_empty()
            && !calm
            && verdict.state != VerdictState::Checking
            && news.is_none();
        let also_word = self.texts.text("also", &[]).unwrap_or_default();
        let also_x = title_bar::measure(window, &also_word, body).ceil() + 12.;
        let also_height = if also {
            let findings = block.also.iter();
            let heights = findings.map(|one| height(window, one, body, space.width - also_x));
            space.gap + heights.sum::<f32>()
        } else {
            0.
        };
        let strip_top = if space.dense { 8. } else { 16. };
        let detail = if space.dense { 0. } else { line(small) };
        let strip_height = 1. + strip_top + line(small) + line(value) + detail;
        // What stands under the block of words and the picture.
        let news_height = news.as_ref().map_or(0., |news| {
            space.gap + Self::first_run_height(news, space.width, window)
        });
        let below = also_height + news_height + space.gap + strip_height + space.bottom;

        // The picture needs room beside the words; the last hour stands under them.
        let room = space.width - space.block(true) - space.beside();
        let chart = (!calm)
            .then(|| fitting(snapshot, &self.texts, room, window))
            .flatten();
        let labels = match &chart {
            Some((Chart::Columns(_), _)) => 6. + line(value) + 2. * line(small),
            _ => 6. + line(value),
        };
        let left = |size: usize| {
            let role = tokens.role(SIZES[size].0);
            let words = height(window, &sentence, role, space.width);
            space.height - space.top - words - space.gap - below
        };
        // How high the columns are in this shape, or nothing if it does not fit.
        let plot = |shape: &Shape| {
            let beside = chart.is_some() && shape.picture;
            let words = self.block_height(&block, calm, space, beside, *shape, window);
            let left = left(shape.size);
            let (free, least) = if beside {
                (left - labels, PLOT)
            } else if calm && shape.picture {
                (left - words - space.gap - HOUR_AROUND, HOUR)
            } else {
                (0., 0.)
            };
            (words <= left && free >= least).then_some(free.floor())
        };
        let steps = sizes(space.first, |size| {
            let role = tokens.role(SIZES[size].0);
            let paragraphs = sentence.paragraphs.iter();
            paragraphs
                .map(|spans| lines(window, spans, role, space.width))
                .sum()
        });
        let found = shapes(&steps)
            .into_iter()
            .find_map(|shape| plot(&shape).map(|plot| (shape, plot)));
        // Not even the least fits: everything but the picture is there, and the page scrolls.
        let (shape, plot) = found.unwrap_or((
            Shape {
                size: steps[steps.len() - 1],
                link: true,
                sure: true,
                picture: false,
            },
            0.,
        ));

        let (role, thick) = SIZES[shape.size];
        let words = tokens.role(role);
        // Early or ended, there is no light.
        let light =
            (!outlined && verdict.state == VerdictState::Finding).then_some((palette.lit, thick));
        let hour = snapshot
            .filter(|_| calm && shape.picture)
            .and_then(|now| self.now_hour(now, plot, palette, window, cx));
        let chart = chart.filter(|_| shape.picture);
        let beside = chart.is_some();
        let table = self.open_table(
            &verdict,
            &block,
            space,
            beside,
            shape,
            |size| height(window, &sentence, tokens.role(size), space.width),
            window,
        );

        let strip = h_flex()
            .id("now-strip")
            .debug_selector(|| "now-strip".to_owned())
            .w_full()
            .items_start()
            .mt(px(space.gap))
            .pt(px(strip_top))
            .border_t_1()
            .border_color(palette.rule)
            .gap(px(16.))
            .children(
                now::readings(snapshot, &self.texts)
                    .into_iter()
                    .zip(now::behind(snapshot))
                    .enumerate()
                    .map(|(at, (reading, device))| {
                        let tube = div()
                            .w(px(6.))
                            .h(px(36.))
                            .flex()
                            .flex_col()
                            .justify_end()
                            .bg(palette.slot)
                            .border_1()
                            .border_color(palette.slot_edge)
                            .children(reading.fill.map(|fill| {
                                div()
                                    .w_full()
                                    .h(px((34. * fill.clamp(0., 1.)).max(1.)))
                                    .capped(palette.column, palette)
                            }));
                        let cell = h_flex()
                            .id(("now-reading", at))
                            .debug_selector(|| format!("now-reading-{at}"))
                            .measures(&reading);
                        let detail = reading.detail.filter(|_| !space.dense);
                        let cell = cell
                            .flex_1()
                            .items_start()
                            // The ground under the pointer is wider than the words, which stay.
                            .mx(px(-8.))
                            .px(px(8.))
                            .my(px(-4.))
                            .py(px(4.))
                            .rounded(px(4.))
                            .gap(px(10.))
                            .child(tube)
                            .child(
                                v_flex()
                                    .child(
                                        text(small).text_color(palette.ink_2).child(reading.name),
                                    )
                                    .child(text(value).child(reading.value))
                                    .children(detail.map(|detail| {
                                        text(small).text_color(palette.ink_3).child(detail)
                                    })),
                            );
                        match device {
                            None => cell,
                            Some(device) => cell
                                .cursor_pointer()
                                .pointed(Some(palette.well), palette)
                                .stop(palette)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.carry_out_now(now::to_device(device), None, window, cx);
                                })),
                        }
                    }),
            );
        let also_links = now::also_links(snapshot);
        let also = also.then(|| {
            h_flex()
                .items_start()
                .mt(px(space.gap))
                .child(
                    text(body)
                        .flex_none()
                        .w(px(also_x))
                        .font_weight(body.strong)
                        .child(also_word),
                )
                .child(v_flex().flex_1().min_w_0().child(self.other_findings(
                    &block,
                    &also_links,
                    body,
                    palette,
                    cx,
                )))
        });

        let news = news.map(|news| {
            div()
                .w_full()
                .mt(px(space.gap))
                .child(Self::first_run_block(news, palette, cx))
        });
        // The words of the sentence that lead somewhere, counted over its paragraphs.
        let mut stop = 0;
        let heading = sentence.plain();
        let page = div()
            .id("now")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.page_scroll)
            .child(
                v_flex()
                    .min_h(px(space.height - 1.))
                    .items_s()
                    .text_start()
                    .pt(px(space.top))
                    .px(px(SIDE))
                    .pb(px(space.bottom))
                    .text_color(palette.ink)
                    .child(
                        v_flex()
                            .id("now-heading")
                            .a11y_title(heading)
                            .w_full()
                            .items_s()
                            .font_family(words.family)
                            .font_weight(words.weight)
                            .text_size(words.size)
                            .line_height(words.line)
                            .children(sentence.paragraphs.iter().enumerate().map(|(at, spans)| {
                                let words =
                                    lit_paragraph(spans, words.strong, palette.rule_strong, light);
                                let found = clicks(spans, links);
                                let id = ("now-sentence", at);
                                self.words_that_lead(
                                    id, words, spans, found, &mut stop, palette, cx,
                                )
                            })),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .items_start()
                            .mt(px(space.gap))
                            .gap(px(space.beside()))
                            .child(self.block_of_words(
                                &block,
                                calm,
                                &also_links,
                                space,
                                beside,
                                shape,
                                table,
                                palette,
                                lead,
                                cx,
                            ))
                            .children(chart.map(|(chart, least)| {
                                let name = now::heard_picture(snapshot, &self.texts);
                                self.picture(chart, name, plot, least, room, outlined, palette, cx)
                            })),
                    )
                    .children(hour.map(|hour| div().w_full().mt(px(space.gap)).child(hour)))
                    .child(div().flex_grow(1.))
                    .children(also)
                    .children(news)
                    .child(strip),
            );
        div()
            .relative()
            .size_full()
            .child(page)
            .children(self.history_question(palette, cx))
    }

    /// A paragraph in which some words lead somewhere: links for the pointer, stops for the Tab key.
    /// `stop` counts them over the paragraphs.
    #[allow(clippy::too_many_arguments)]
    fn words_that_lead(
        &self,
        id: (&'static str, usize),
        words: Marked,
        spans: &[Span],
        (ranges, actions): (Vec<std::ops::Range<usize>>, Vec<ActionId>),
        stop: &mut usize,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> gpui_kit::Div {
        let said: String = spans.iter().map(|span| span.text.as_str()).collect();
        let stops = ranges.iter().zip(&actions).map(|(range, action)| {
            let heard = said.get(range.clone()).unwrap_or_default();
            let heard = heard_link(&self.texts, heard, *action);
            let (action, place) = (*action, *stop);
            *stop += 1;
            let press = cx.listener(move |this, _: &ClickEvent, window, cx| {
                // The word has no place of its own, so nothing that lies over it takes the press.
                if !this.asks() && this.palette.is_none() {
                    this.carry_out_now(action, None, window, cx);
                }
            });
            let focus = self.word_focus.get(place)?;
            let layout = words.layout().clone();
            Some(stops::word(
                place,
                focus,
                layout,
                range.clone(),
                heard,
                palette,
                press,
            ))
        });
        let stops: Vec<_> = stops.flatten().collect();
        let view = cx.weak_entity();
        let words = words.interactive(|words| {
            InteractiveText::new(id, words).on_click(ranges, move |which, window, cx| {
                // The window can be gone, and then there is nothing to open.
                let _ = view.update(cx, |this, cx| {
                    this.carry_out_now(actions[which], None, window, cx);
                });
            })
        });
        div()
            .relative()
            .w_full()
            .debug_selector(|| format!("{}-{}", id.0, id.1))
            .child(words)
            .children(stops)
    }

    /// The picture, whose columns open their app. It is one stop of the Tab key: the arrows go from
    /// column to column, and Enter opens the app.
    #[allow(clippy::too_many_arguments)]
    fn picture(
        &self,
        chart: Chart,
        name: String,
        plot: f32,
        least: f32,
        room: f32,
        outlined: bool,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> AnyElement {
        let apps: Vec<GroupId> = match &chart {
            Chart::Columns(bars) => bars.iter().filter_map(|bar| bar.app).collect(),
            Chart::Series { .. } => Vec::new(),
        };
        let last = apps.len().saturating_sub(1);
        let chosen = apps.get(self.picture_at.min(last)).copied();
        let press = |app, column: gpui_kit::Div| {
            // Around the column and its words, which stand at the edge.
            let around = div().absolute().top(px(-4.)).bottom(px(-4.));
            let around = around.inset_s(px(-6.)).inset_e(px(6.));
            let frame = (chosen == Some(app)).then(|| stops::frame(&self.picture_focus, palette));
            let name = format!(
                "now-column-{}",
                apps.iter().position(|one| *one == app).unwrap_or(0)
            );
            column
                .id(gpui_kit::SharedString::from(name.clone()))
                .debug_selector(|| name)
                .relative()
                .cursor_pointer()
                .hover(|style| style.underline())
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.carry_out_now(now::to_app(app), None, window, cx);
                }))
                .children(frame.map(|frame| around.child(frame)))
                .into_any_element()
        };
        // For the screen reader every column is an item with one text (`system.md` 15). A reading
        // over time is one item, and its name says all of it.
        let (role, heard): (Role, Vec<String>) = match &chart {
            Chart::Columns(bars) => {
                let heard = bars.iter().map(|bar| bar.heard.clone());
                (Role::Figure, heard.collect())
            }
            Chart::Series { .. } => (Role::Image, Vec::new()),
        };
        let drawn = picture(chart, plot, least, room, outlined, palette, press);
        let picture = div()
            .id("now-picture")
            .debug_selector(|| "now-picture".to_owned())
            .role(role)
            .aria_label(name)
            .a11y_synthetic_children(move |tree| {
                for (at, words) in heard.into_iter().enumerate() {
                    let mut column = gpui_kit::accesskit::Node::new(Role::ListItem);
                    column.set_label(words);
                    tree.push_child(tree.synthetic_node_id(("column", at)), column);
                }
            })
            .flex_1()
            .min_w_0()
            .child(drawn);
        let Some(chosen) = chosen else {
            return picture.into_any_element();
        };
        picture
            .track_focus(&self.picture_focus)
            .key_context(super::COLUMNS)
            .on_action(cx.listener(move |this, _: &crate::Up, _, cx| {
                this.column_by(stops::PREVIOUS, last, cx);
            }))
            .on_action(cx.listener(move |this, _: &crate::Down, _, cx| {
                this.column_by(stops::NEXT, last, cx);
            }))
            .on_action(cx.listener(move |this, _: &crate::First, _, cx| {
                this.column_by(stops::FIRST, last, cx);
            }))
            .on_action(cx.listener(move |this, _: &crate::Last, _, cx| {
                this.column_by(stops::LAST, last, cx);
            }))
            // A click of the pointer is for the column that it hits.
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                if event.is_keyboard() {
                    this.carry_out_now(now::to_app(chosen), None, window, cx);
                }
            }))
            .into_any_element()
    }

    /// The less important findings, each on its own line.
    fn other_findings(
        &self,
        block: &Block,
        links: &[now::Links],
        body: TypeRole,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> gpui_kit::Div {
        let (mut stop, mut line) = (stops::ALSO, 0);
        let findings = block.also.iter().zip(links);
        let findings = findings.map(|(finding, links)| {
            let paragraphs = finding.paragraphs.iter().map(|spans| {
                let words = paragraph(spans, body.strong, palette.rule_strong);
                let id = ("now-also", line);
                line += 1;
                let found = clicks(spans, *links);
                self.words_that_lead(id, words, spans, found, &mut stop, palette, cx)
            });
            let paragraphs: Vec<_> = paragraphs.collect();
            text(body).text_color(palette.ink_2).children(paragraphs)
        });
        v_flex().w_full().children(findings.collect::<Vec<_>>())
    }

    /// Carries out a button, a link or a word of the page. `app` is the one that the label named.
    pub(super) fn carry_out_now(
        &mut self,
        action: ActionId,
        app: Option<GroupId>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            ActionId::AskToClose | ActionId::AskToReopen => self.ask_from_now(app),
            ActionId::OpenPage(to) => self.open_at(to, window, cx),
            ActionId::OpenSettings(link) => cx.open_url(link.uri()),
            ActionId::CoolingHelp => self.said = Some(Said::CoolingTips),
            ActionId::StillSlow => {
                self.actions.user_marked(UserMark::StillSlow);
                self.show_what_follows();
            }
            ActionId::RecordMinute => self.record_minute(cx),
            // It is not shown: `now::block`.
            ActionId::AboutService => {}
        }
        cx.notify();
    }

    /// Asks this app to close. The page stays, and says under the button what came of it.
    fn ask_from_now(&mut self, app: Option<GroupId>) {
        let (source, actions) = (self.source.as_ref(), self.actions.as_ref());
        if let Some(said) = now::ask_to_close(app, source, actions, &self.texts) {
            self.said = Some(said);
        }
        self.show_what_follows();
    }

    /// Opens a page where the finding is: sorted by what it is about, or with its app selected.
    pub(super) fn open_at(&mut self, to: PageRef, window: &mut Window, cx: &mut Context<Self>) {
        match (to.page, to.select) {
            // The map is a part of the page of the memory.
            (Page::MemoryMap, _) => {
                self.open_page(Page::Performance(PerfView::Memory), window, cx);
            }
            (Page::Processes, Some(RowRef::App(app))) => self.show_app(app, window, cx),
            (Page::Details, Some(RowRef::Process(id))) => self.show_process(id, window, cx),
            (Page::Processes, _) => {
                if !self.table.filter.is_empty() {
                    self.search
                        .update(cx, |search, cx| search.clean(window, cx));
                    self.filter(String::new(), cx);
                }
                let mut measures = Measure::ALL.into_iter();
                if let Some(by) = measures.find(|one| Some(one.column()) == to.sort) {
                    self.table.sort = Some(by);
                }
                self.open_page(Page::Processes, window, cx);
                self.select(None);
                self.scroll.scroll_to_item(0, ScrollStrategy::Top);
            }
            (page, _) => self.open_page(page, window, cx),
        }
    }

    /// The table of what was measured, if it is open. `words`: how high the sentence is.
    #[allow(clippy::too_many_arguments)]
    fn open_table(
        &self,
        verdict: &Verdict,
        block: &Block,
        space: Space,
        beside: bool,
        shape: Shape,
        words: impl Fn(&str) -> f32,
        window: &Window,
    ) -> Option<Table> {
        let found = now::measured(verdict).filter(|found| self.evidence == Some(found.rule))?;
        // Without its line there is nothing that could close it.
        if block.state.is_none() && !shape.sure {
            return None;
        }
        let begins = space.top + words(SIZES[shape.size].0) + space.gap;
        let line = if block.state.is_some() {
            0.
        } else {
            self.reason_height(block, space, beside, window) + Gaps::of(space).sure
        };
        let high = self.block_height(block, false, space, beside, shape, window);
        let place = evidence::Space {
            block: space.block(beside),
            // The page begins with a line of one pixel.
            end: space.width + SIDE - 1.,
            under_line: space.height - begins - line,
            under_block: space.height - begins - high,
        };
        let rows = found.evidence.iter().map(|one| self.texts.evidence(one));
        Some(Table::of(rows.collect(), &self.texts, place, window))
    }

    fn reason_height(&self, block: &Block, space: Space, beside: bool, window: &Window) -> f32 {
        let role = if space.dense { "body" } else { "lead" };
        let role = Tokens::get().role(role);
        block.reason.as_ref().map_or(0., |reason| {
            height(window, reason, role, space.block(beside))
        })
    }

    /// How high the block of words is in this shape. It counts what [`Self::block_of_words`] draws.
    fn block_height(
        &self,
        block: &Block,
        calm: bool,
        space: Space,
        beside: bool,
        shape: Shape,
        window: &Window,
    ) -> f32 {
        let tokens = Tokens::get();
        let (lead, body, small) = (
            tokens.role("lead"),
            tokens.role("body"),
            tokens.role("small"),
        );
        let gaps = Gaps::of(space);
        let width = space.block(beside);
        let line = |role: TypeRole| f32::from(role.line);
        let mut high = 0.;
        let beside_chevron = width - if block.opens { evidence::CHEVRON } else { 0. };
        if let Some(state) = &block.state {
            high += height(window, &plain(state), body, beside_chevron) + 8.;
        }
        high += self.reason_height(block, space, beside, window);
        if calm {
            for note in &block.also {
                high += height(window, note, body, width) + 8.;
            }
        }
        if let Some(sure) = block.sure.as_ref().filter(|_| shape.sure) {
            high += gaps.sure + height(window, &plain(sure), body, beside_chevron);
        }
        if block.progress.is_some() {
            high += line(lead) + 12. + 6.;
        }
        if block.button.is_some() {
            high += gaps.button + 36.;
        }
        if let Some(note) = &block.note {
            high += gaps.note + height(window, &plain(note), small, width);
        }
        if block.second.is_some() && shape.link {
            high += gaps.link + 32.;
        }
        high
    }

    #[allow(clippy::too_many_arguments)]
    fn block_of_words(
        &self,
        block: &Block,
        calm: bool,
        also_links: &[now::Links],
        space: Space,
        beside: bool,
        shape: Shape,
        table: Option<Table>,
        palette: &Palette,
        lead: TypeRole,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let tokens = Tokens::get();
        let (body, small) = (tokens.role("body"), tokens.role("small"));
        let gaps = Gaps::of(space);
        let is_open = table.is_some();
        let (mut beside_line, below) = match table {
            Some(table) if table.place == Place::Below => (None, Some(table)),
            table => (table, None),
        };
        let mut words = v_flex().flex_none().items_s().w(px(space.block(beside)));
        if let Some(state) = &block.state {
            let line = Line {
                words: state.clone(),
                strong: true,
                opens: block.opens,
                is_open,
                table: beside_line.take(),
            };
            let line = self.measured_line(line, palette, cx);
            words = words.child(div().w_full().mb(px(8.)).child(line));
        }
        if let Some(reason) = &block.reason {
            // Without room for "how sure", it is the tooltip of the reason.
            let sure = block.sure.clone().filter(|_| !shape.sure);
            let reason = text(if space.dense { body } else { lead })
                .id("now-reason")
                .w_full()
                .children(
                    reason
                        .paragraphs
                        .iter()
                        .map(|spans| paragraph(spans, lead.strong, palette.rule_strong)),
                );
            words = words.child(match sure {
                Some(sure) => {
                    reason.tooltip(move |window, cx| shapes::tip(sure.clone(), window, cx))
                }
                None => reason,
            });
        }
        if calm {
            let notes = self.other_findings(block, also_links, body, palette, cx);
            let between = if block.also.is_empty() { 0. } else { 8. };
            words = words.child(notes.gap(px(between)).mb(px(between)));
        }
        if let Some(sure) = block.sure.as_ref().filter(|_| shape.sure) {
            let line = Line {
                words: sure.clone(),
                strong: false,
                opens: block.opens,
                is_open,
                table: beside_line.take(),
            };
            let line = self.measured_line(line, palette, cx);
            words = words.child(div().w_full().mt(px(gaps.sure)).child(line));
        }
        if let Some((count, needed)) = block.progress {
            let number = |count: u32| Value::Number(f64::from(count));
            let args = [("count", number(count)), ("needed", number(needed))];
            let label = self.texts.text("checking-progress", &args);
            words = words
                .child(text(lead).child(label.unwrap_or_default()))
                .child(
                    h_flex()
                        .mt(px(12.))
                        .gap(px(4.))
                        .children((0..needed.min(20)).map(|step| {
                            div()
                                .w(px(24.))
                                .h(px(6.))
                                .border_1()
                                .border_color(palette.control_edge)
                                .bg(if step < count {
                                    palette.ink_2
                                } else {
                                    palette.layer
                                })
                        })),
                );
        }
        if let Some(button) = &block.button {
            let Button { action, app, .. } = *button;
            let face = div()
                .id(does("now-button", button))
                .face(!button.outlined, palette)
                .pointed_button(None, palette);
            words = words.child(
                face.debug_selector(|| "now-button".to_owned())
                    .role(Role::Button)
                    .aria_label(button.label.clone())
                    .mt(px(gaps.button))
                    .h(px(36.))
                    .max_w_full()
                    .px(px(16.))
                    .flex()
                    .reading()
                    .items_center()
                    .rounded(px(4.))
                    .font_family(body.family)
                    .text_size(body.size)
                    .font_weight(body.strong)
                    .cursor_pointer()
                    .track_focus(&self.now_focus[0])
                    .stop(palette)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if action != ActionId::StillSlow {
                            this.actions.user_marked(UserMark::ActionUsed);
                        }
                        this.carry_out_now(action, app, window, cx);
                    }))
                    .child(div().min_w_0().truncate().child(button.label.clone())),
            );
        }
        if let Some(note) = &block.note {
            words = words.child(
                text(small)
                    .mt(px(gaps.note))
                    .text_color(palette.ink_2)
                    .child(note.clone()),
            );
        }
        if let Some(second) = block.second.as_ref().filter(|_| shape.link) {
            let Button { action, app, .. } = *second;
            words = words.child(
                text(body)
                    .id(does("now-link", second))
                    .debug_selector(|| "now-link".to_owned())
                    .role(Role::Link)
                    .aria_label(second.label.clone())
                    .cursor_pointer()
                    .hover(|style| style.text_color(palette.pointed_ink()).underline())
                    .track_focus(&self.now_focus[1])
                    .stop(palette)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.carry_out_now(action, app, window, cx);
                    }))
                    .mt(px(gaps.link))
                    .h(px(32.))
                    .flex()
                    .reading()
                    .items_center()
                    .text_color(palette.ink_2)
                    .child(second.label.clone()),
            );
        }
        words.children(below.map(|table| self.evidence_below(table, palette, cx)))
    }
}

/// A button that does something else is another one, also in the same place: a press that began on
/// "Ask Northwind Browser to close" does not end on the app that the next reading names.
fn does(place: &str, button: &Button) -> gpui_kit::ElementId {
    gpui_kit::ElementId::Name(format!("{place} {:?} {:?}", button.action, button.app).into())
}

/// What the screen reader says of words that lead to a page: "memory, show in Performance".
pub(super) fn heard_link(texts: &Texts, words: &str, action: ActionId) -> String {
    let ActionId::OpenPage(to) = action else {
        return words.to_owned();
    };
    let page = super::pages::word_of(to.page).and_then(|id| texts.text(id, &[]));
    let Some(page) = page else {
        return words.to_owned();
    };
    let args = [
        ("words", Value::Text(words.trim().to_owned())),
        ("page", Value::Text(page)),
    ];
    let heard = texts.text("a11y-show-in", &args);
    heard.unwrap_or_else(|| words.to_owned())
}

/// The words of a paragraph that lead somewhere, and where: the name of the app to the app, the word
/// for the resource to its page (`system.md` 9).
pub(super) fn clicks(
    spans: &[Span],
    (app, resource): (Option<ActionId>, Option<ActionId>),
) -> (Vec<std::ops::Range<usize>>, Vec<ActionId>) {
    let mut end = 0;
    let found = spans.iter().filter_map(|span| {
        let start = end;
        end += span.text.len();
        let action = if span.app {
            app
        } else if span.res {
            resource
        } else {
            None
        };
        action.map(|action| (start..end, action))
    });
    found.unzip()
}

/// The distances above the parts of the block of words (`system.md` 7.4).
#[derive(Clone, Copy, Debug)]
struct Gaps {
    sure: f32,
    button: f32,
    note: f32,
    link: f32,
}

impl Gaps {
    fn of(space: Space) -> Self {
        let (sure, button, note, link) = if space.dense {
            (4., 12., 6., 2.)
        } else {
            (8., 24., 8., 8.)
        };
        Self {
            sure,
            button,
            note,
            link,
        }
    }
}

/// The picture with as many columns as have room with their words, and the width that one needs.
/// Apps without a column of their own join the bundle, so the labels still add up (`system.md` 8.2).
fn fitting(
    snapshot: Option<&Snapshot>,
    texts: &tasklumen_i18n::Texts,
    room: f32,
    window: &Window,
) -> Option<(Chart, f32)> {
    let tokens = Tokens::get();
    let (small, value) = (tokens.role("small"), tokens.role("value-l"));
    let strong = TypeRole {
        weight: value.strong,
        ..value
    };
    for named in (1..=now::NAMED).rev() {
        let chart = now::chart(snapshot, texts, named)?;
        let least = match &chart {
            Chart::Columns(bars) => {
                let words = bars.iter().map(|bar| {
                    let names = bar.name.split_whitespace();
                    let name = names
                        .map(|word| title_bar::measure(window, word, small).min(140.))
                        .fold(0., f32::max);
                    name.max(title_bar::measure(window, &bar.value, strong))
                });
                // 12 to the next column, and room for the space after a word that fills the width.
                let least = words.fold(0., f32::max).ceil() + 16.;
                let least = least.max(64.);
                (least * bars.len() as f32 <= room).then_some(least)
            }
            Chart::Series { values, .. } => {
                let least = values.len() as f32 * PITCH.0 + 4.;
                return (least <= room).then_some((chart, least));
            }
        };
        if let Some(least) = least {
            return Some((chart, least));
        }
    }
    None
}

/// The columns of the apps, or one reading over the last minute, on a common ground line
/// (`system.md` 8.2 and 8.3). `least` is what one column needs for its words, and `press` makes the
/// column of an app something to press.
#[allow(clippy::too_many_arguments)]
fn picture(
    chart: Chart,
    plot: f32,
    least: f32,
    room: f32,
    outlined: bool,
    palette: &Palette,
    press: impl Fn(GroupId, gpui_kit::Div) -> AnyElement,
) -> AnyElement {
    let tokens = Tokens::get();
    let (small, value) = (tokens.role("small"), tokens.role("value-l"));
    let fill = |lit: bool, hollow: bool| {
        let column = div().w(px(9.));
        if hollow && palette.contrast.is_some() {
            // The other quiet columns are outlines there, so what is free has only its cap.
            column.capped(palette.column, palette)
        } else if hollow || outlined {
            column.border_1().border_color(if lit {
                palette.ink_2
            } else {
                palette.control_edge
            })
        } else if lit {
            column
                .bg(palette.lit)
                .border_e(px(2.))
                .border_color(palette.lit_edge)
        } else {
            column.quiet(palette.column, palette)
        }
    };
    match chart {
        Chart::Columns(bars) => h_flex()
            .items_start()
            .children(bars.into_iter().enumerate().map(|(at, bar)| {
                let height = (plot * bar.height).max(1.);
                let column = v_flex()
                    .flex_1()
                    .min_w(px(least))
                    .max_w(px(least.max(112.)))
                    .child(
                        div()
                            .h(px(plot))
                            .flex()
                            .flex_col()
                            .justify_end()
                            // Over its own words, which begin at the right in Hebrew.
                            .items_s()
                            .border_b_1()
                            .border_color(palette.rule_strong)
                            .child(
                                fill(bar.lit, bar.hollow)
                                    .h(px(height))
                                    .debug_selector(|| format!("now-bar-{at}")),
                            ),
                    )
                    .child(
                        text(value)
                            .mt(px(6.))
                            .font_weight(if bar.lit { value.strong } else { value.weight })
                            .text_color(palette.ink)
                            .whitespace_nowrap()
                            .child(bar.value),
                    )
                    .child(
                        text(small)
                            .pe(px(12.))
                            .line_clamp(2)
                            .text_ellipsis()
                            .text_color(palette.ink_2)
                            .child(bar.name),
                    );
                match bar.app {
                    Some(app) => press(app, column),
                    None => column.into_any_element(),
                }
            }))
            .into_any_element(),
        Chart::Series { values, limit, now } => {
            let last = values.len().saturating_sub(1);
            let pitch = ((room - 6.) / last.max(1) as f32).floor();
            let wide = pitch.clamp(PITCH.0, PITCH.1) - 2.;
            let columns = gpui_kit::component::h_flex()
                .h(px(plot))
                .items_end()
                .gap(px(wide))
                .border_b_1()
                .border_color(palette.rule_strong)
                .children(values.into_iter().enumerate().map(|(at, share)| {
                    let newest = at == last;
                    match share {
                        Some(share) => {
                            let column = if newest {
                                fill(true, false).w(px(6.))
                            } else {
                                div().w(px(2.)).capped(palette.column, palette)
                            };
                            column.h(px((plot * share).max(1.)))
                        }
                        None => div().w(px(2.)),
                    }
                }));
            let line = limit.map(|(at, words)| {
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom(px(plot * at))
                    .border_t_1()
                    .border_color(palette.ink_2)
                    .child(
                        text(small)
                            .absolute()
                            .bottom(px(3.))
                            .left_0()
                            .px(px(4.))
                            .bg(palette.layer)
                            .text_color(palette.ink_2)
                            .child(words),
                    )
            });
            v_flex()
                .items_end()
                .child(div().relative().child(columns).children(line))
                .child(text(value).mt(px(6.)).font_weight(value.strong).child(now))
                .into_any_element()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Shape, shapes, sizes};

    #[test]
    fn the_largest_size_with_three_lines_is_tried_first() {
        // Two lines in every size.
        assert_eq!(sizes(0, |_| 2), [0, 1, 2, 3, 4, 5]);
        assert_eq!(sizes(3, |_| 2), [3, 4, 5]);
        // 48 saves a line against 56; four lines are too many; the smallest is for what never fits.
        assert_eq!(sizes(0, |size| if size == 0 { 3 } else { 2 })[0], 1);
        assert_eq!(sizes(0, |size| if size < 3 { 4 } else { 3 }), [3, 4, 5]);
        assert_eq!(sizes(0, |_| 4), [6]);
    }

    #[test]
    fn the_link_leaves_first_then_how_sure_then_the_picture() {
        let shape = |size, link, sure, picture| Shape {
            size,
            link,
            sure,
            picture,
        };
        let order = [
            shape(4, true, true, true),
            shape(4, false, true, true),
            shape(5, true, true, true),
            shape(5, false, true, true),
            shape(5, false, false, true),
            shape(5, false, true, false),
            shape(5, false, false, false),
        ];
        assert_eq!(shapes(&[4, 5]), order);
    }
}

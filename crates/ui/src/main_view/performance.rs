//! The page Performance (`system.md` 11): the devices at the start, the sentence of the open one, its
//! charts over the last minute, and what belongs to it.

use super::{
    MainView,
    grid::Reads as _,
    pages::M,
    paragraph,
    shapes::{self, Drawn as _, Shapes as _, tip},
    stops::{FIRST, LAST, NEXT, PREVIOUS, Stop as _, frame},
    title_bar::measure,
};
use crate::direction::{Sides as _, h_flex};
use crate::{
    Down, First, Last, Up,
    performance::{self, Busy, Chart, Cores, Entry, Fact, Map},
    theme::{Palette, Tokens, TypeRole},
};
use gpui_kit::{
    AnyElement, Context, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, Role,
    Stateful, StatefulInteractiveElement as _, Styled as _, Window,
    accesskit::{Node, Toggled},
    component::v_flex,
    div,
    prelude::FluentBuilder as _,
    px, rgb,
};
use tasklumen_core::model::{Page, PerfView, Section, Snapshot};

/// The list of devices: its start, width, and the least gap after it (`system.md` 11.1).
const LIST_X: f32 = M - 12.;
const LIST: f32 = 176.;
const GAP: f32 = 24.;
/// From the end of the chart block to the end of the layer.
const END: f32 = 41.;
/// The column of this second with its ruler, at 100% text size.
const RULER: f32 = 56.;
/// Between the two halves below the charts.
const HALVES: f32 = 40.;
const MAP_HEIGHT: f32 = 186.;

fn words(role: TypeRole) -> gpui_kit::Div {
    div()
        .font_family(role.family)
        .font_weight(role.weight)
        .text_size(role.size)
        .line_height(role.line)
}

/// The two colours of two series in one chart (`system.md` 3.6). In a contrast theme only their
/// shapes differ.
fn series(palette: &Palette) -> [Hsla; 2] {
    if palette.contrast.is_some() {
        [palette.ink; 2]
    } else if palette.dark {
        [rgb(0x5B9BDC).into(), rgb(0xC9588F).into()]
    } else {
        [rgb(0x2A6FB0).into(), rgb(0xA83A74).into()]
    }
}

/// Where the parts of the page stand in a layer of this width.
#[derive(Clone, Copy, Debug)]
struct Layout {
    /// The chart block: where it starts, and its width.
    start: f32,
    width: f32,
    /// One column of a second, with its gap.
    pitch: f32,
}

impl Layout {
    /// The chart block is a whole number of pixels per second; what is left over widens the gap
    /// after the list (`system.md` 11.1).
    fn of(layer: f32) -> Self {
        let end = layer - END;
        let free = (end - LIST_X - LIST - GAP).max(RULER + 120.);
        let pitch = ((free - RULER) / performance::SECONDS as f32)
            .floor()
            .max(2.);
        let width = pitch * performance::SECONDS as f32 + RULER;
        Self {
            start: (end - width).max(LIST_X + LIST + GAP),
            width,
            pitch,
        }
    }

    /// One of the two halves below the charts, or the whole width if a half would be too narrow.
    fn half(self) -> Option<f32> {
        let half = ((self.width - HALVES) / 2.).floor();
        (half >= 240.).then_some(half)
    }
}

impl MainView {
    pub(super) fn performance_page(
        &self,
        view: PerfView,
        snapshot: Option<&Snapshot>,
        palette: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tokens = Tokens::get();
        let (title, body) = (tokens.role("title"), tokens.role("body"));
        let statics = self.source.statics();
        let texts = &self.texts;
        let layer = f32::from(window.viewport_size().width) - super::pages::list_width(window);
        let layout = Layout::of(layer);

        let entries = performance::entries(snapshot, &statics, texts);
        // A device that is gone closes its page: the processor is always there.
        let view = if entries.iter().any(|entry| entry.view == view) {
            view
        } else {
            PerfView::Cpu
        };
        let head = performance::head(view, snapshot, &statics, texts);
        let sentence = v_flex()
            .id("performance-heading")
            .a11y_title(head.plain())
            .pt(px(24.))
            .ps(px(M))
            .pe(px(40.))
            .font_family(title.family)
            .font_weight(title.weight)
            .text_size(title.size)
            .line_height(title.line)
            .text_color(palette.ink)
            .children(
                head.paragraphs
                    .iter()
                    .map(|spans| div().child(paragraph(spans, title.strong, palette.ink_3))),
            );

        // For the screen reader the devices are a list with one chosen entry (`system.md` 15).
        let list = v_flex()
            .id("devices")
            .role(Role::ListBox)
            .aria_label(texts.text("a11y-devices", &[]).unwrap_or_default())
            .aria_size_of_set(entries.len())
            .w(px(LIST))
            .flex_none()
            .gap(px(4.))
            .key_context(super::PAGES)
            .track_focus(&self.devices_focus)
            .on_action(cx.listener(|this, _: &Up, window, cx| this.device_by(PREVIOUS, window, cx)))
            .on_action(cx.listener(|this, _: &Down, window, cx| this.device_by(NEXT, window, cx)))
            .on_action(cx.listener(|this, _: &First, window, cx| this.device_by(FIRST, window, cx)))
            .on_action(cx.listener(|this, _: &Last, window, cx| this.device_by(LAST, window, cx)))
            .children(
                entries.iter().enumerate().map(|(at, entry)| {
                    self.entry(entry, at, entry.view == view, palette, body, cx)
                }),
            );

        let charts = performance::charts(view, snapshot, self.recent(), texts);
        let lit = entries.iter().any(|entry| entry.view == view && entry.lit);
        let mut block = v_flex()
            .w(px(layout.width))
            .flex_none()
            .child(self.ranges(palette));
        for (at, chart) in charts.iter().enumerate() {
            block = block.child(
                chart_view(chart, at, layout, lit, palette, &self.texts, window)
                    .mt(px(if at == 0 { 0. } else { 26. })),
            );
        }
        block = block.child(self.below(view, snapshot, layout, palette, window, cx));

        div()
            .id("performance")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.page_scroll)
            .child(
                v_flex().w_full().pb(px(32.)).child(sentence).child(
                    h_flex()
                        .items_start()
                        .pt(px(12.))
                        .ps(px(LIST_X))
                        .child(list)
                        .child(div().flex_none().w(px(layout.start - LIST_X - LIST)))
                        .child(block),
                ),
            )
            .into_any_element()
    }

    /// One device in the list: the tube, the name and the reading.
    fn entry(
        &self,
        entry: &Entry,
        at: usize,
        open: bool,
        palette: &Palette,
        body: TypeRole,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let value = Tokens::get().role("value");
        let view = entry.view;
        let id: gpui_kit::SharedString = format!("device-{view:?}").into();
        let place = h_flex()
            .id(id)
            .role(Role::ListBoxOption)
            .aria_label(entry.heard.clone())
            .aria_selected(open)
            // From 0 as well.
            .aria_position_in_set(at);
        // The list keeps the focus, and the reader names the device that is open in it.
        let place = if open {
            place.aria_active_descendant()
        } else {
            place
        };
        place
            .min_h(px(52.))
            .py(px(6.))
            .ps(px(12.))
            .pe(px(8.))
            .gap(px(12.))
            .rounded(px(4.))
            .cursor_pointer()
            .relative()
            .open_page(open, palette)
            .children(
                (open && palette.contrast.is_some()).then(|| shapes::bar(18., palette.accent)),
            )
            .pointed(Some(palette.well), palette)
            .child(tube(entry.fill, entry.lit, 8., 34., palette))
            .child(
                v_flex()
                    .min_w_0()
                    .child(
                        words(body)
                            .font_weight(if open { body.strong } else { body.weight })
                            .text_color(palette.ink)
                            .child(entry.name.clone()),
                    )
                    .children(entry.reading.lines().map(|line| {
                        words(value)
                            .text_color(palette.ink_2)
                            .whitespace_nowrap()
                            .child(line.to_owned())
                    })),
            )
            .children(open.then(|| frame(&self.devices_focus, palette)))
            .on_click(cx.listener(move |this, _, window, cx| this.open_device(view, window, cx)))
            .into_any_element()
    }

    /// The range of time. Only the last minute is kept yet; the longer ones come with the history.
    fn ranges(&self, palette: &Palette) -> impl IntoElement + use<> {
        let small = Tokens::get().role("small");
        let later = self.texts.text("range-later", &[]).unwrap_or_default();
        let ids = [
            "range-minute",
            "range-ten-minutes",
            "range-hour",
            "range-day",
        ];
        let name = self.texts.text("a11y-range", &[]).unwrap_or_default();
        h_flex()
            .id("ranges")
            .role(Role::RadioGroup)
            .aria_label(name)
            .aria_size_of_set(ids.len())
            .h(px(32.))
            .mb(px(28.))
            .gap(px(4.))
            .children(ids.into_iter().enumerate().map(|(at, id)| {
                let label = self.texts.text(id, &[]).unwrap_or_default();
                let chip = words(small)
                    .id(id)
                    .role(Role::RadioButton)
                    .aria_label(label.clone())
                    .aria_toggled(Toggled::from(at == 0))
                    .aria_position_in_set(at)
                    .h(px(24.))
                    .px(px(10.))
                    .flex()
                    .reading()
                    .items_center()
                    .rounded(px(4.));
                if at == 0 {
                    let palette = palette.chosen(true);
                    chip.bg(palette.well)
                        .text_color(palette.ink)
                        .font_weight(small.strong)
                        .child(label)
                        .into_any_element()
                } else {
                    let later = later.clone();
                    chip.aria_disabled(true)
                        .aria_description(later.clone())
                        .text_color(palette.ink_off)
                        .child(label)
                        .tooltip(move |window, cx| tip(later.clone(), window, cx))
                        .into_any_element()
                }
            }))
    }

    /// What belongs to the device, under its charts (`system.md` 11.3).
    fn below(
        &self,
        view: PerfView,
        snapshot: Option<&Snapshot>,
        layout: Layout,
        palette: &Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let statics = self.source.statics();
        let texts = &self.texts;
        let facts = performance::facts(view, snapshot, &statics, texts);
        let name = snapshot.map(|now| performance::name(view, now, &statics, texts));
        let name = name.unwrap_or_default();
        let busiest = performance::busiest(view, snapshot, texts, 3);
        let half = layout.half();
        let side = half.unwrap_or(layout.width);
        let start: AnyElement = match view {
            PerfView::Cpu => v_flex()
                .gap(px(24.))
                .children(
                    performance::cores(snapshot, &statics, self.recent(), texts)
                        .map(|cores| cores_view(&cores, side, palette, texts)),
                )
                .child(self.busiest(view, busiest, side, palette, cx))
                .into_any_element(),
            PerfView::Memory => {
                let map = performance::map(snapshot, texts, layout.width, MAP_HEIGHT);
                return v_flex()
                    .mt(px(32.))
                    .gap(px(32.))
                    .children(map.map(|map| map_view(&map, layout.width, palette, texts, window)))
                    .child(facts_view(
                        &facts,
                        name,
                        layout.width,
                        palette,
                        half.is_some(),
                    ))
                    .into_any_element();
            }
            _ => self
                .busiest(view, busiest, side, palette, cx)
                .into_any_element(),
        };
        let end = facts_view(&facts, name, side, palette, false);
        let halves = match half {
            Some(_) => h_flex()
                .items_start()
                .gap(px(HALVES))
                .child(div().w(px(side)).flex_none().child(start))
                .child(div().w(px(side)).flex_none().child(end))
                .into_any_element(),
            None => v_flex()
                .gap(px(22.))
                .child(start)
                .child(end)
                .into_any_element(),
        };
        div().mt(px(32.)).child(halves).into_any_element()
    }

    /// "Busiest right now": three apps with bars that compare them with each other.
    fn busiest(
        &self,
        view: PerfView,
        busiest: Result<Vec<Busy>, tasklumen_core::model::Why>,
        width: f32,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let tokens = Tokens::get();
        let (body, small, value) = (
            tokens.role("body"),
            tokens.role("small"),
            tokens.role("value"),
        );
        let texts = &self.texts;
        let heading = texts.text("performance-busiest", &[]).unwrap_or_default();
        let link = texts
            .text("performance-show-processes", &[])
            .unwrap_or_default();
        let measure = performance::measure(view);
        let head = h_flex()
            .justify_between()
            .pb(px(6.))
            .child(words(body).font_weight(body.strong).child(heading.clone()))
            .child(
                words(small)
                    .id("show-in-processes")
                    .role(Role::Link)
                    .aria_label(link.clone())
                    .text_color(palette.accent)
                    .cursor_pointer()
                    .hover(|style| style.underline())
                    .child(link)
                    .stop(palette)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.table.sort = Some(measure);
                        this.open_page(Page::Processes, window, cx);
                    })),
            );
        let rows: Vec<AnyElement> = match busiest {
            Ok(rows) => rows
                .into_iter()
                .enumerate()
                .map(|(at, row)| {
                    h_flex()
                        .id(("busy", at))
                        .role(Role::ListItem)
                        .aria_label(row.heard)
                        .min_h(px(28.))
                        .gap(px(12.))
                        .child(
                            words(body)
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .child(row.name),
                        )
                        .child(
                            // The bar grows from the start.
                            h_flex().w(px((width * 0.22).floor())).flex_none().child(
                                div()
                                    .h(px(8.))
                                    .w(px((width * 0.22 * row.share).max(1.).floor()))
                                    .quiet(palette.column, palette),
                            ),
                        )
                        .child(
                            words(value)
                                .w(px(72.))
                                .flex_none()
                                .text_right()
                                .child(row.value),
                        )
                        .into_any_element()
                })
                .collect(),
            Err(why) => {
                let sentence = if why == tasklumen_core::model::Why::NeedsService {
                    texts.text("performance-network-service", &[])
                } else {
                    Some(performance::why(texts, why))
                };
                let sentence = sentence.unwrap_or_default();
                vec![
                    words(small)
                        .id("busy-why")
                        .role(Role::ListItem)
                        .aria_label(sentence.clone())
                        .text_color(palette.ink_2)
                        .child(sentence)
                        .into_any_element(),
                ]
            }
        };
        let rows = v_flex()
            .id("busiest")
            .role(Role::List)
            .aria_label(heading)
            .w_full()
            .children(rows);
        v_flex().w(px(width)).child(head).child(rows)
    }
}

/// The tube of a reading: a frame, and the fill 2 px inside it (`system.md` 11.2).
pub(super) fn tube(
    fill: Option<f32>,
    lit: bool,
    width: f32,
    height: f32,
    palette: &Palette,
) -> AnyElement {
    let inside = height - 4.;
    let filled = fill.map(|fill| (inside * fill).round());
    div()
        .w(px(width))
        .h(px(height))
        .flex_none()
        .border_1()
        .border_color(palette.control_edge)
        .p(px(1.))
        .flex()
        .flex_col()
        .justify_end()
        .children(filled.filter(|height| *height > 0.).map(|height| {
            let fill = div().w_full().h(px(height));
            if lit {
                fill.bg(palette.lit)
            } else {
                fill.capped(palette.column, palette)
            }
        }))
        .into_any_element()
}

/// One chart over the last minute, with the column of this second beside its ruler. For the screen
/// reader it is one item with one text (`system.md` 15).
fn chart_view(
    chart: &Chart,
    at: usize,
    layout: Layout,
    lit: bool,
    palette: &Palette,
    texts: &tasklumen_i18n::Texts,
    window: &Window,
) -> Stateful<gpui_kit::Div> {
    let tokens = Tokens::get();
    let (small, scale, value) = (
        tokens.role("small"),
        tokens.role("scale"),
        tokens.role("value"),
    );
    let (height, pitch) = (chart.height, layout.pitch);
    let plot = layout.width - RULER;
    let colours = series(palette);
    let two = chart.lines.len() > 1;
    let y = |at: f32| height - (height * at).round();

    let mut area = div().relative().w(px(layout.width)).h(px(height));
    // The grid at every numeral but zero. A contrast theme has none: its lines would be as strong as
    // the columns.
    let grid = chart.ticks.iter().skip(1);
    for (at, _) in grid.filter(|_| palette.contrast.is_none()) {
        area = area.child(
            div()
                .absolute()
                .left_0()
                .top(px(y(*at)))
                .w(px(plot))
                .h(px(1.))
                .bg(palette.rule),
        );
    }
    // The columns: one series with bodies and a cap, two with caps only.
    for (index, line) in chart.lines.iter().enumerate() {
        for (second, value) in line.values.iter().enumerate() {
            let left = second as f32 * pitch;
            let wide = (pitch - 2.).max(1.);
            match value {
                Some(value) => {
                    let top = y(*value);
                    if two {
                        let cap = div()
                            .absolute()
                            .top(px((top - 3.).max(0.)))
                            .h(px(3.))
                            .bg(colours[index]);
                        area = if index == 0 {
                            area.child(cap.left(px(left)).w(px(wide)))
                        } else {
                            // The second series is split, so that it differs by its shape too.
                            let third = (wide / 3.).max(1.);
                            area.child(cap.left(px(left)).w(px(third))).child(
                                div()
                                    .absolute()
                                    .top(px((top - 3.).max(0.)))
                                    .h(px(3.))
                                    .bg(colours[index])
                                    .left(px(left + wide - third))
                                    .w(px(third)),
                            )
                        };
                    } else {
                        area = area
                            .child(
                                div()
                                    .absolute()
                                    .left(px(left))
                                    .w(px(wide))
                                    .top(px(top))
                                    .h(px(height - top))
                                    .bg(palette.tile_2),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .left(px(left))
                                    .w(px(wide))
                                    .top(px((top - 2.).max(0.)))
                                    .h(px(2.))
                                    .bg(palette.cap()),
                            );
                    }
                }
                // No reading in this second: a line on the ground, never a column at zero.
                None if index == 0 => {
                    area = area.child(
                        div()
                            .absolute()
                            .left(px(left))
                            .w(px(wide))
                            .top(px(height - 1.))
                            .h(px(1.))
                            .bg(palette.column_2),
                    );
                }
                None => {}
            }
        }
    }
    // The ground.
    area = area.child(
        div()
            .absolute()
            .left_0()
            .top(px(height - 1.))
            .w(px(plot))
            .h(px(1.))
            .bg(palette.ink_2),
    );
    // The line of the rules, with its words 1 px above it, or above the plot if a column under them
    // is higher than the line or the top leaves no room (`system.md` 11.2).
    if let Some((at, limit)) = &chart.limit {
        let top = y(*at);
        let line = f32::from(small.line);
        let reach = ((limit.chars().count() as f32 * 6.6 + 12.) / pitch).ceil() as usize;
        let covered = chart.lines.iter().any(|series| {
            let values = series.values.iter().take(reach);
            values.flatten().any(|value| value > at)
        });
        let words_top = if covered || top < line + 1. {
            -(line + 1.)
        } else {
            top - line - 1.
        };
        area = area
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top(px(top))
                    .w(px(plot))
                    .h(px(1.))
                    .bg(palette.ink),
            )
            .child(
                words(small)
                    .absolute()
                    .left(px(4.))
                    .top(px(words_top))
                    .px(px(4.))
                    .bg(palette.layer)
                    .text_color(palette.ink)
                    .child(limit.clone()),
            );
    }
    // The column of this second, and the ruler.
    let tube_x = plot + 6.;
    if two {
        for (index, line) in chart.lines.iter().enumerate() {
            area = area.child(
                div()
                    .absolute()
                    .left(px(tube_x - 4. + index as f32 * 9.))
                    .top_0()
                    .child(tube(line.now, false, 8., height, palette)),
            );
        }
    } else if let Some(line) = chart.lines.first() {
        area = area.child(
            div()
                .absolute()
                .left(px(tube_x))
                .top_0()
                .child(tube(line.now, lit, 12., height, palette)),
        );
    }
    let half = chart.ticks.get(1).map_or(0., |tick| tick.0 / 2.);
    for (at, _) in chart.ticks.iter().skip(1) {
        area = area.child(
            div()
                .absolute()
                .left(px(tube_x + 14.))
                .top(px(y(at - half)))
                .w(px(3.))
                .h(px(1.))
                .bg(palette.ink_2),
        );
    }
    area = area.child(
        words(scale)
            .absolute()
            .right_0()
            .top(px(-(f32::from(scale.line) + 6.)))
            .text_color(palette.ink_2)
            .child(chart.unit),
    );
    for (at, numeral) in &chart.ticks {
        let top = y(*at);
        area = area
            .child(
                div()
                    .absolute()
                    .left(px(tube_x + 14.))
                    .top(px(top.min(height - 1.)))
                    .w(px(6.))
                    .h(px(1.))
                    .bg(palette.ink_2),
            )
            .child(
                words(scale)
                    .absolute()
                    .right_0()
                    .top(px({
                        let line = f32::from(scale.line);
                        (top - line / 2.).clamp(-line / 2., height - line)
                    }))
                    .text_color(palette.ink_2)
                    .whitespace_nowrap()
                    .child(numeral.clone()),
            );
    }

    let mut chart_box = v_flex().w(px(layout.width));
    if let Some(heading) = &chart.heading {
        chart_box = chart_box.child(
            words(tokens.role("body"))
                .font_weight(tokens.role("body").strong)
                .pb(px(8.))
                .child(heading.clone()),
        );
    }
    // The names of the two series are words, so they follow the direction. Time does not.
    if two {
        chart_box = chart_box.child(h_flex().gap(px(24.)).pb(px(12.)).children(
            chart.lines.iter().enumerate().map(|(index, line)| {
                h_flex()
                    .gap(px(6.))
                    .child(div().w(px(12.)).h(px(3.)).bg(colours[index]))
                    .child(
                        words(small)
                            .text_color(palette.ink_2)
                            .child(line.name.clone().unwrap_or_default()),
                    )
                    .child(words(value).child(line.reading.clone()))
            }),
        ));
    }
    let ago = texts
        .text(
            "now-ago",
            &[("seconds", tasklumen_i18n::Value::Number(60.))],
        )
        .unwrap_or_default();
    let now = texts.text("now-now", &[]).unwrap_or_default();
    // Lowest, average and highest stand in the middle, or on a line of their own without room there.
    let stat = chart.stat.clone().unwrap_or_default();
    let room = layout.width - RULER - 24. - measure(window, &ago, small);
    let (middle, under) = if measure(window, &stat, small) <= room {
        (stat, None)
    } else {
        (String::new(), Some(stat))
    };
    // Under the time: a minute ago at the left, now at the right, in every language.
    let foot = gpui_kit::component::h_flex()
        .pt(px(4.))
        .gap(px(12.))
        .child(words(small).text_color(palette.ink_2).child(ago))
        .child(
            words(small)
                .flex_1()
                .text_center()
                .text_color(palette.ink_2)
                .child(middle),
        )
        .child(
            words(small)
                .w(px(RULER))
                .font_weight(small.strong)
                .child(now),
        );
    chart_box
        .id(("chart", at))
        .role(Role::Image)
        .aria_label(chart.heard.clone())
        .child(area)
        .child(foot)
        .children(under.map(|stat| words(small).text_color(palette.ink_2).child(stat)))
}

/// The cores: one pair of columns for each core, with the highest load of the minute above each.
fn cores_view(
    cores: &Cores,
    width: f32,
    palette: &Palette,
    texts: &tasklumen_i18n::Texts,
) -> AnyElement {
    let tokens = Tokens::get();
    let (body, small, scale) = (
        tokens.role("body"),
        tokens.role("small"),
        tokens.role("scale"),
    );
    const HIGH: f32 = 56.;
    let count = cores.loads.len().div_ceil(cores.threads).max(1);
    let pitch = (width / count as f32).floor().min(56.);
    let column = if cores.loads.len() > 32 {
        4.
    } else {
        ((pitch - 14.) / 2.).floor().max(8.).min(pitch - 2.)
    };
    let numbered = cores.loads.len() <= 32;
    let groups = cores
        .loads
        .chunks(cores.threads)
        .zip(&cores.heard)
        .enumerate()
        .map(|(core, (loads, heard))| {
            let columns = gpui_kit::component::h_flex()
                .gap(px(2.))
                .items_end()
                .h(px(HIGH))
                .children(loads.iter().map(|(now, high)| {
                    let fill = (HIGH * now).round();
                    let mark = (HIGH * high).round();
                    div()
                        .relative()
                        .w(px(column))
                        .h(px(HIGH))
                        .when(palette.contrast.is_none(), |column| {
                            column.border_t_1().border_color(palette.rule)
                        })
                        .child(
                            div()
                                .absolute()
                                .bottom_0()
                                .left_0()
                                .w_full()
                                .h(px(fill))
                                .quiet(palette.column, palette),
                        )
                        .child(
                            div()
                                .absolute()
                                .left_0()
                                .w_full()
                                .bottom(px(mark))
                                .h(px(2.))
                                .bg(palette.ink_2),
                        )
                        .child(
                            div()
                                .absolute()
                                .left_0()
                                .w_full()
                                .bottom_0()
                                .h(px(1.))
                                .bg(palette.ink_2),
                        )
                }));
            v_flex()
                .id(("core", core))
                .role(Role::ListItem)
                .aria_label(heard.clone())
                .w(px(pitch))
                .child(columns)
                .children(numbered.then(|| {
                    // Under its columns, which count from the left in every language.
                    words(scale)
                        .text_left()
                        .text_color(palette.ink_2)
                        .child(core.to_string())
                }))
        });
    let note = texts
        .text("performance-cores-note", &[])
        .unwrap_or_default();
    v_flex()
        .w(px(width))
        .gap(px(8.))
        .child(
            h_flex()
                .justify_between()
                .child(
                    words(body)
                        .font_weight(body.strong)
                        .child(cores.heading.clone()),
                )
                .child(
                    words(scale)
                        .text_color(palette.ink_2)
                        .child(texts.units().percent(100., 0)),
                ),
        )
        .child(
            gpui_kit::component::h_flex()
                .id("cores")
                .role(Role::List)
                .aria_label(cores.heading.clone())
                .flex_wrap()
                .gap_y(px(8.))
                .children(groups),
        )
        .child(words(small).text_color(palette.ink_2).child(note))
        .into_any_element()
}

/// The facts: names in `ink-2`, values, a rule between rows. In two columns where every row fits.
/// For the screen reader they are one list with the name of the device.
fn facts_view(
    facts: &[Fact],
    device: String,
    width: f32,
    palette: &Palette,
    two: bool,
) -> AnyElement {
    let tokens = Tokens::get();
    let (body, value) = (tokens.role("body"), tokens.role("value"));
    let row = |at: usize, fact: &Fact, first: bool| {
        let line = h_flex()
            .id(("fact", at))
            .role(Role::ListItem)
            .aria_label(fact.heard.clone())
            .min_h(px(26.))
            .justify_between()
            .gap(px(16.))
            .child(
                words(body)
                    .text_color(palette.ink_2)
                    .child(fact.name.clone()),
            )
            .child(
                words(value)
                    .text_color(if fact.why.is_some() {
                        palette.ink_2
                    } else {
                        palette.ink
                    })
                    .child(fact.value.clone()),
            );
        let line = if first {
            line
        } else {
            line.border_t_1().border_color(palette.rule)
        };
        match &fact.why {
            Some(why) => {
                let why = why.clone();
                line.tooltip(move |window, cx| tip(why.clone(), window, cx))
                    .into_any_element()
            }
            None => line.into_any_element(),
        }
    };
    let list = |columns: gpui_kit::Div| {
        columns
            .id("facts")
            .role(Role::List)
            .aria_label(device)
            .into_any_element()
    };
    // The first row of a column has no rule above it.
    let column = |width: f32, from: usize, facts: &[Fact]| {
        let rows = facts.iter().enumerate();
        v_flex()
            .w(px(width))
            .children(rows.map(|(at, fact)| row(from + at, fact, at == 0)))
    };
    if two {
        let half = ((width - HALVES) / 2.).floor();
        let split = facts.len().div_ceil(2);
        let (left, right) = facts.split_at(split);
        list(
            h_flex()
                .items_start()
                .gap(px(HALVES))
                .child(column(half, 0, left))
                .child(column(half, split, right)),
        )
    } else {
        list(column(width, 0, facts))
    }
}

/// The memory map: its width is the whole memory (`system.md` 11.4). For the screen reader it is a
/// list, also of the tiles that are too small for their words.
fn map_view(
    map: &Map,
    width: f32,
    palette: &Palette,
    texts: &tasklumen_i18n::Texts,
    window: &Window,
) -> AnyElement {
    let tokens = Tokens::get();
    let (small, value, scale) = (
        tokens.role("small"),
        tokens.role("value"),
        tokens.role("scale"),
    );
    let fill = |section: Section| match section {
        Section::App => palette.tile_1,
        Section::Background => palette.tile_2,
        Section::Windows => palette.tile_3,
    };
    // The name and sum of each group over its start, or after the one before if that is longer than
    // its group: they never lie on each other.
    let mut from = 0.;
    let mut heads = div()
        .relative()
        .w(px(width))
        .h(px(f32::from(small.line) + f32::from(value.line) + 6.));
    for group in &map.groups {
        if group.w < 1. {
            continue;
        }
        let left = group.x.max(from);
        let long = measure(window, &group.name, small).max(measure(window, &group.value, value));
        from = left + long + 12.;
        heads = heads.child(
            v_flex()
                .absolute()
                .inset_s(px(left))
                .top_0()
                .max_w(px((width - left).max(0.)))
                .overflow_hidden()
                .child(
                    words(small)
                        .text_color(palette.ink_2)
                        .whitespace_nowrap()
                        .child(group.name.clone()),
                )
                .child(words(value).whitespace_nowrap().child(group.value.clone())),
        );
    }
    if from + measure(window, &map.free.1, small) <= width {
        heads = heads.child(
            v_flex().absolute().inset_e(px(0.)).top_0().items_e().child(
                words(small)
                    .text_color(palette.ink_2)
                    .child(map.free.1.clone()),
            ),
        );
    }
    let mut area = div()
        .relative()
        .w(px(width))
        .h(px(MAP_HEIGHT))
        .child(
            div()
                .absolute()
                .inset_s(px(0.))
                .top_0()
                .w(px(map.free.0))
                .h_full()
                .bg(palette.ink_3),
        )
        .child(
            div()
                .absolute()
                .inset_s(px(map.free.0))
                .top_0()
                .inset_e(px(0.))
                .h_full()
                .border_1()
                .border_color(palette.rule),
        );
    for group in &map.groups {
        for tile in &group.tiles {
            let at = tile.at;
            // The line between tiles is the ground showing through.
            let (w, h) = ((at.w - 1.).max(0.), (at.h - 1.).max(0.));
            if w < 1. || h < 1. {
                continue;
            }
            let mut face = v_flex()
                .absolute()
                .inset_s(px(at.x.round()))
                .top(px(at.y.round()))
                .w(px(w.round()))
                .h(px(h.round()))
                .p(px(7.))
                .overflow_hidden()
                .bg(fill(group.section));
            // In a contrast theme the lit tile is filled, and its words have the colour of the ground.
            let ink = match palette.contrast.filter(|_| tile.lit) {
                Some(colors) => colors.window,
                None => palette.ink,
            };
            if tile.lit && palette.contrast.is_some() {
                face = face.bg(palette.lit);
            } else if tile.lit {
                face = face.border_2().border_color(palette.lit);
            }
            // Words in a tile, the first that fits, never cut (`system.md` 11.4): name and value,
            // the name alone, nothing. A name may take two lines. No words under 34 px.
            let (inside_w, inside_h) = (w - 14., h - 14.);
            let wide = |text: &str| text.chars().count() as f32 * 6.6;
            let lines = if wide(&tile.name) <= inside_w {
                1.
            } else if wide(&tile.name) <= inside_w * 1.7 {
                2.
            } else {
                0.
            };
            let (name_h, value_h) = (lines * f32::from(small.line), f32::from(value.line));
            if w >= 34. && lines > 0. && name_h <= inside_h {
                let name = words(small).text_color(ink).child(tile.name.clone());
                face = face.child(if lines == 1. {
                    name.whitespace_nowrap()
                } else {
                    name
                });
                if name_h + value_h <= inside_h && wide(&tile.value) * 1.1 <= inside_w {
                    face = face.child(
                        words(value)
                            .text_color(ink)
                            .whitespace_nowrap()
                            .child(tile.value.clone()),
                    );
                }
            }
            area = area.child(face);
        }
    }
    if palette.contrast.is_some() {
        // Between the tiles the ground shows through. At the top and the start there is none.
        area = area.child(
            div()
                .absolute()
                .inset_s(px(0.))
                .top_0()
                .w(px(map.free.0))
                .h_full()
                .border_t(px(1.))
                .border_s(px(1.))
                .border_color(palette.ink_3),
        );
    }
    // The scale under it, a tick for each step and a numeral at every fourth.
    let mut ruler = div()
        .relative()
        .w(px(width))
        .h(px(7. + f32::from(scale.line) + 2.));
    ruler = ruler.child(
        div()
            .absolute()
            .inset_s(px(0.))
            .top_0()
            .w(px(width))
            .h(px(1.))
            .bg(palette.ink_2),
    );
    for (x, numeral) in &map.ticks {
        let long = numeral.is_some();
        ruler = ruler.child(
            div()
                .absolute()
                .inset_s(px(x.round().min(width - 1.)))
                .top_0()
                .w(px(1.))
                .h(px(if long { 7. } else { 4. }))
                .bg(palette.ink_2),
        );
        if let Some(numeral) = numeral {
            ruler = ruler.child(
                words(scale)
                    .absolute()
                    .inset_s(px((x - 12.).clamp(0., width - 40.)))
                    .top(px(9.))
                    .text_color(palette.ink_2)
                    .whitespace_nowrap()
                    .child(numeral.clone()),
            );
        }
    }
    let heard = map.heard.clone();
    v_flex()
        .id("memory-map")
        .role(Role::List)
        .aria_label(texts.text("performance-map", &[]).unwrap_or_default())
        .a11y_synthetic_children(move |tree| {
            for (at, words) in heard.into_iter().enumerate() {
                let mut part = Node::new(Role::ListItem);
                part.set_label(words);
                tree.push_child(tree.synthetic_node_id(("part", at)), part);
            }
        })
        .w(px(width))
        .gap(px(6.))
        .child(heads)
        .child(area)
        .child(ruler)
        .into_any_element()
}

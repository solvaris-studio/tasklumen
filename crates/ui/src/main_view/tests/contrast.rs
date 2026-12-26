//! A contrast theme of Windows on the screen (`system.md` 3.4): every colour is one of Windows, and a
//! state is a shape instead of a shade.

use super::{draw, now::now_after, open_in, quick_view, run_until, sim, widget};
use crate::{
    NoAdmin, NoReplacement, NoUpdates, Page, WidgetSize, app_history,
    main_view::MainView,
    processes,
    theme::{SHOWN, SystemColors, Tokens, ratio},
};
use gpui_kit::{
    Bounds, Corners, DevicePixels, Entity, Font, FontId, FontMetrics, FontRun, GlyphId,
    HeadlessAppContext, Hsla, LineLayout, Modifiers, NoopTextSystem, Pixels, PlatformTextSystem,
    Point, Quad, RenderGlyphParams, Result, ScaledPixels, Size, TestAppContext, TextRenderingMode,
    VisualTestContext, component::ActiveTheme as _, point, px,
};
use std::{borrow::Cow, sync::Arc};
use tasklumen_core::{
    history::{MemStore, NoFile},
    model::{Mono, PerfView, ProbeSource as _},
    sim::{SimProbe, Story},
};
use tasklumen_i18n::Texts;

/// The letters of the library's tests have no size, so nothing of a word is painted. Here each is a
/// small box on the line.
struct Letters;

impl PlatformTextSystem for Letters {
    fn add_fonts(&self, fonts: Vec<Cow<'static, [u8]>>) -> Result<()> {
        NoopTextSystem.add_fonts(fonts)
    }
    fn all_font_names(&self) -> Vec<String> {
        NoopTextSystem.all_font_names()
    }
    fn font_id(&self, font: &Font) -> Result<FontId> {
        NoopTextSystem.font_id(font)
    }
    fn font_metrics(&self, font: FontId) -> FontMetrics {
        NoopTextSystem.font_metrics(font)
    }
    fn typographic_bounds(&self, font: FontId, glyph: GlyphId) -> Result<Bounds<f32>> {
        NoopTextSystem.typographic_bounds(font, glyph)
    }
    fn advance(&self, font: FontId, glyph: GlyphId) -> Result<Size<f32>> {
        NoopTextSystem.advance(font, glyph)
    }
    fn glyph_for_char(&self, font: FontId, letter: char) -> Option<GlyphId> {
        NoopTextSystem.glyph_for_char(font, letter)
    }
    fn glyph_raster_bounds(&self, _: &RenderGlyphParams) -> Result<Bounds<DevicePixels>> {
        Ok(Bounds {
            origin: point(DevicePixels(1), DevicePixels(-8)),
            size: gpui_kit::size(DevicePixels(6), DevicePixels(8)),
        })
    }
    fn rasterize_glyph(
        &self,
        _: &RenderGlyphParams,
        place: Bounds<DevicePixels>,
    ) -> Result<(Size<DevicePixels>, Vec<u8>)> {
        Ok((place.size, vec![255; 6 * 8]))
    }
    fn layout_line(&self, text: &str, size: Pixels, runs: &[FontRun]) -> LineLayout {
        NoopTextSystem.layout_line(text, size, runs)
    }
    fn recommended_rendering_mode(&self, font: FontId, size: Pixels) -> TextRenderingMode {
        NoopTextSystem.recommended_rendering_mode(font, size)
    }
}

/// Comes before everything else in a test that looks at words. The test gets an app that paints letters,
/// and icons too: the app of the library's tests has no files for them.
pub(super) fn with_letters(cx: &mut TestAppContext) {
    let app = HeadlessAppContext::with_asset_source(Arc::new(Letters), Arc::new(crate::Assets));
    let tasks = app.background_executor.dispatcher().as_test().unwrap();
    let tasks = tasks.clone();
    cx.app = app.app.clone();
    cx.background_executor = app.background_executor.clone();
    cx.foreground_executor = app.foreground_executor.clone();
    cx.dispatcher = tasks.clone();
    // The app ends when this is dropped, and what still waits may hold parts of it.
    cx.on_quit(move || {
        drop(app);
        tasks.drain_tasks();
    });
}

/// The window with all that it can show: a PC without enough memory, and 30 days in its history.
pub(super) fn full(
    texts: Texts,
    cx: &mut TestAppContext,
) -> (Arc<SimProbe>, Entity<MainView>, &mut VisualTestContext) {
    with_letters(cx);
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::MemoryPressure);
    run_until(&source, 40);
    let history = Arc::new(NoFile::with_past(MemStore::with_past(source.past())));
    let (admin, replacement, updates) = (
        Arc::new(NoAdmin),
        Arc::new(NoReplacement),
        Arc::new(NoUpdates),
    );
    let texts = Arc::new(texts);
    let (view, cx, _) = open_in(
        texts,
        source.clone(),
        history,
        admin,
        replacement,
        updates,
        cx,
    );
    cx.simulate_resize(gpui_kit::size(px(1120.), px(760.)));
    draw(cx);
    (source, view, cx)
}

/// The colours of the two contrast themes that the tokens show as examples.
pub(super) fn examples() -> impl Iterator<Item = SystemColors> {
    let contrasts = &Tokens::get().contrasts;
    contrasts.iter().filter_map(|palette| palette.contrast)
}

/// Turns the contrast theme on or off, as Windows does while the window is open.
pub(super) fn show(colors: Option<SystemColors>, cx: &mut VisualTestContext) {
    SHOWN.set(colors);
    // The first frame changes the colours of the library, the second one has them.
    for _ in 0..2 {
        // What scrolls is otherwise drawn on layers of its own, which `painted_quads` leaves out.
        cx.update(|window, _| window.set_scroll_layers(false));
        draw(cx);
    }
}

/// Opens a page, and the PC answers what it asks.
pub(super) fn go_to(
    page: Page,
    source: &SimProbe,
    view: &Entity<MainView>,
    cx: &mut VisualTestContext,
) {
    cx.update(|window, cx| view.update(cx, |view, cx| view.open_page(page, window, cx)));
    go_on(source, view, cx);
}

/// A few seconds pass.
fn go_on(source: &SimProbe, view: &Entity<MainView>, cx: &mut VisualTestContext) {
    let now = source.latest().unwrap().at.0;
    for second in 1..=3 {
        source.pump(Mono(now + second * 1000));
    }
    view.update(cx, |view, _| view.take_answers());
    for _ in 0..2 {
        draw(cx);
    }
}

pub(super) fn place(what: &'static str, cx: &mut VisualTestContext) -> Bounds<Pixels> {
    cx.debug_bounds(what).unwrap_or_else(|| panic!("no {what}"))
}

/// The pointer comes to the middle of it.
pub(super) fn point_at(what: &'static str, cx: &mut VisualTestContext) {
    let middle = place(what, cx).center();
    cx.simulate_mouse_move(middle, None, Modifiers::default());
    draw(cx);
}

fn click(what: &'static str, cx: &mut VisualTestContext) {
    let middle = place(what, cx).center();
    cx.simulate_click(middle, Modifiers::default());
    draw(cx);
}

/// Chooses the app in the first row of Processes, which is always in view.
pub(super) fn choose_an_app(view: &Entity<MainView>, cx: &mut VisualTestContext) {
    view.update(cx, |view, cx| {
        let snapshot = view.latest();
        let table = processes::table(snapshot.as_deref(), &view.table, &view.texts).unwrap();
        view.table.selected = table.rows.iter().find_map(|row| row.id);
        assert!(view.table.selected.is_some());
        cx.notify();
    });
    draw(cx);
}

pub(super) fn quads(cx: &mut VisualTestContext) -> Vec<Quad> {
    cx.update(|window, _| window.painted_quads())
}

/// The ground of a quad, if it has one.
pub(super) fn ground(quad: &Quad) -> Option<Hsla> {
    quad.background.as_solid().filter(|colour| colour.a > 0.)
}

/// If this piece of a shape is painted here. The library paints a square line as four strips, each a
/// ground with the place of the whole and a mask.
pub(super) fn covers(quad: &Quad, at: Point<ScaledPixels>) -> bool {
    quad.bounds.contains(&at) && quad.content_mask.bounds.contains(&at)
}

/// The line around a shape, if this is a piece of it, and how thick it is.
fn line_and_width(quad: &Quad) -> Option<(Hsla, f32)> {
    let widths = &quad.border_widths;
    let widths = [widths.top, widths.right, widths.bottom, widths.left];
    let thick = widths.into_iter().fold(0_f32, |a, b| a.max(b.0));
    if thick > 0. {
        return Some((quad.border_color, thick)).filter(|(colour, _)| colour.a > 0.);
    }
    let is_strip = quad.corner_radii == Corners::default() && !covers(quad, quad.bounds.center());
    let strip = quad.bounds.intersect(&quad.content_mask.bounds).size;
    let colour = ground(quad).filter(|_| is_strip)?;
    Some((colour, strip.width.0.min(strip.height.0)))
}

pub(super) fn line(quad: &Quad) -> Option<Hsla> {
    line_and_width(quad).map(|(colour, _)| colour)
}

/// The lines around exactly this place: the colour of each, and how thick it is.
pub(super) fn lines_around(what: &'static str, cx: &mut VisualTestContext) -> Vec<(Hsla, f32)> {
    let place = place(what, cx);
    let scale = cx.update(|window, _| window.scale_factor());
    let near = |a: ScaledPixels, b: Pixels| (a.0 / scale - f32::from(b)).abs() <= 2.;
    let is_there = |quad: &Quad| {
        let at = quad.bounds;
        near(at.origin.x, place.origin.x)
            && near(at.origin.y, place.origin.y)
            && near(at.size.width, place.size.width)
            && near(at.size.height, place.size.height)
    };
    let lines = quads(cx).into_iter().filter(is_there);
    let lines = lines.filter_map(|quad| line_and_width(&quad));
    lines
        .map(|(colour, thick)| (colour, thick / scale))
        .collect()
}

fn colours_of(colors: &SystemColors) -> [Hsla; 8] {
    [
        colors.window,
        colors.window_text,
        colors.gray_text,
        colors.hot_light,
        colors.highlight,
        colors.highlight_text,
        colors.button_face,
        colors.button_text,
    ]
}

/// A gap: the button that empties the field of Find comes from the library, which paints its icon in the
/// colour of the text, a tenth seen through. It can be read, but it is not quite a colour of Windows.
fn icon_of_the_library(colors: &SystemColors) -> Hsla {
    colors.window_text.opacity(0.9)
}

/// Where something can be seen, by a line of `painted_primitives`: its own place comes after `skip`
/// others, and what clips it follows.
fn seen(line: &str, skip: usize) -> Bounds<ScaledPixels> {
    let (from, _) = line.match_indices(" bounds: Bounds").nth(skip).unwrap();
    let mut numbers = line[from..]
        .split(|letter: char| !letter.is_ascii_digit() && !['.', '-'].contains(&letter))
        .filter_map(|part| part.parse().ok())
        .map(ScaledPixels);
    let mut bounds = || {
        let mut next = || numbers.next().unwrap();
        Bounds {
            origin: point(next(), next()),
            size: gpui_kit::size(next(), next()),
        }
    };
    let (place, clip) = (bounds(), bounds());
    place.intersect(&clip)
}

/// Where the last frame has icons. A letter is a smaller box.
fn icons(cx: &mut VisualTestContext) -> Vec<Bounds<ScaledPixels>> {
    let painted = cx.update(|window, _| window.painted_primitives());
    let sprites = painted
        .iter()
        .filter(|line| line.contains("MonochromeSprite"));
    // The place in the atlas comes first.
    sprites
        .map(|line| seen(line, 1))
        .filter(|place| place.size.width.0 > 8. && place.size.height.0 > 8.)
        .collect()
}

/// Each letter and each icon of the last frame stands out from what was painted under it.
pub(super) fn words_can_be_read(colors: &SystemColors, what: &str, cx: &mut VisualTestContext) {
    let known = colours_of(colors).map(|colour| (format!("{colour:?}"), colour));
    let icon = icon_of_the_library(colors);
    let known: Vec<_> = known
        .into_iter()
        .chain([(format!("{icon:?}"), icon)])
        .collect();
    let colour_in = |text: &str| {
        let mut known = known.iter();
        known.find(|(name, _)| text.contains(name)).map(|it| it.1)
    };
    let (mut grounds, mut words) = (Vec::new(), Vec::new());
    for line in cx.update(|window, _| window.painted_primitives()) {
        // What overlaps is painted in the order of this number.
        let (order, line) = line.split_once(' ').unwrap();
        let order: u32 = order.parse().unwrap();
        if line.starts_with("Quad") {
            let ground = line.split("background: ").nth(1).unwrap();
            let ground = ground.split("border_color").next().unwrap();
            if let Some(colour) = colour_in(ground) {
                grounds.push((order, seen(line, 0), colour));
            }
        } else if line.starts_with("MonochromeSprite") || line.starts_with("SubpixelSprite") {
            // The place in the atlas comes first.
            let place = seen(line, 1);
            if place.size.width.0 > 0. && place.size.height.0 > 0. {
                let colour = colour_in(line).unwrap_or_else(|| panic!("{what}: {line}"));
                words.push((order, place, colour));
            }
        }
    }
    assert!(words.len() > 5, "{what}: {} letters", words.len());
    for (order, place, colour) in words {
        let middle = place.center();
        let under = grounds
            .iter()
            // Of what has the same number, letters come after grounds.
            .filter(|(earlier, ground, _)| *earlier <= order && ground.contains(&middle));
        let ground = under.max_by_key(|(earlier, ..)| *earlier);
        let ground = ground.map_or(colors.window, |(.., colour)| *colour);
        let ratio = ratio(colour, ground);
        assert!(
            ratio >= 3.,
            "{what}: {ratio:.1} of {colour:?} on {ground:?} at {place:?}"
        );
    }
}

/// No ground, line or letter of the last frame has a colour that is not one of Windows, and every
/// letter can be read.
pub(super) fn has_only_colours_of_windows(
    colors: &SystemColors,
    what: &str,
    cx: &mut VisualTestContext,
) {
    words_can_be_read(colors, what, cx);
    let known = colours_of(colors);
    let quads = quads(cx);
    assert!(quads.len() > 10, "{what}: {} shapes", quads.len());
    for quad in &quads {
        assert!(
            quad.background.as_solid().is_some(),
            "{what}: a ground of several colours at {:?}",
            quad.bounds
        );
        for colour in ground(quad).into_iter().chain(line(quad)) {
            // The veil over the page, under what waits for an answer, is the window seen through.
            let is_veil = colour == colors.window.opacity(colour.a);
            assert!(
                known.contains(&colour) || is_veil,
                "{what}: {colour:?} at {:?}",
                quad.bounds
            );
        }
    }
    let icon = icon_of_the_library(colors);
    let known = known.into_iter().chain([icon]);
    let known: Vec<_> = known.map(|colour| format!("{colour:?}")).collect();
    for sprite in cx.update(|window, _| window.painted_sprites()) {
        // The icons of apps are pictures and keep their colours.
        if !sprite.starts_with("polychrome") {
            assert!(
                known.iter().any(|colour| sprite.contains(colour)),
                "{what}: {sprite}"
            );
        }
    }
}

const PAGES: [Page; 12] = [
    Page::Now,
    Page::Processes,
    Page::Performance(PerfView::Cpu),
    Page::Performance(PerfView::Memory),
    Page::AppHistory,
    Page::Startup,
    Page::Users,
    Page::Details,
    Page::Services,
    Page::MemoryMap,
    Page::Ports,
    Page::Settings,
];

/// The pages that have more to show with a history: without it the test would see an empty page.
fn is_full(page: Page, view: &Entity<MainView>, cx: &mut VisualTestContext) -> bool {
    view.read_with(cx, |view, _| match page {
        Page::AppHistory => {
            let shown = app_history::page(&view.app_history, true, 0, &view.texts);
            shown.rows.len() > 5
        }
        Page::LookBack => view.shown_look_back().is_some(),
        _ => true,
    })
}

#[gpui_kit::test]
fn every_page_takes_every_colour_from_windows(cx: &mut TestAppContext) {
    let (source, view, cx) = full(Texts::english(), cx);
    let snapshot = source.latest().unwrap();
    // A disk and an adapter have two lines in one chart.
    let devices = [
        PerfView::Disk(snapshot.disks.get().unwrap()[0].id),
        PerfView::Nic(snapshot.nics.get().unwrap()[0].id),
        PerfView::Gpu(snapshot.gpus.get().unwrap()[0].id),
    ]
    .map(Page::Performance);
    for colors in examples() {
        show(Some(colors), cx);
        for page in PAGES.into_iter().chain(devices).chain([Page::LookBack]) {
            go_to(page, &source, &view, cx);
            assert!(is_full(page, &view, cx), "{page:?} is empty");
            has_only_colours_of_windows(&colors, &format!("{page:?}"), cx);
        }
        // A port that Windows itself always has open.
        cx.update(|window, cx| {
            view.update(cx, |view, cx| view.find_at_once("135", window, cx));
        });
        draw(cx);
        let is_found = (0..5).any(|_| {
            go_on(&source, &view, cx);
            let found = view.read_with(cx, |view, _| view.shown_find().table);
            found.is_some_and(|table| !table.rows.is_empty())
        });
        assert!(is_found);
        has_only_colours_of_windows(&colors, "who uses a port", cx);
    }
    SHOWN.set(None);
}

#[gpui_kit::test]
fn what_lies_over_a_page_takes_every_colour_from_windows(cx: &mut TestAppContext) {
    let (source, view, cx) = full(Texts::english(), cx);
    for colors in examples() {
        show(Some(colors), cx);
        go_to(Page::Processes, &source, &view, cx);
        choose_an_app(&view, cx);
        has_only_colours_of_windows(&colors, "a chosen row", cx);
        click("end", cx);
        assert!(view.read_with(cx, |view, _| view.question.is_some()));
        has_only_colours_of_windows(&colors, "a question", cx);
        for button in ["q-cancel", "q-end"] {
            point_at(button, cx);
            has_only_colours_of_windows(&colors, button, cx);
        }
        cx.simulate_keystrokes("escape");
        draw(cx);
        cx.simulate_keystrokes("shift-f10 down");
        draw(cx);
        has_only_colours_of_windows(&colors, "the menu", cx);
        cx.simulate_keystrokes("escape");
        draw(cx);
        cx.simulate_keystrokes("ctrl-k");
        draw(cx);
        has_only_colours_of_windows(&colors, "the palette of commands", cx);
        cx.simulate_keystrokes("escape");
        draw(cx);
    }
    SHOWN.set(None);
}

#[gpui_kit::test]
fn all_of_settings_takes_every_colour_from_windows(cx: &mut TestAppContext) {
    let (source, view, cx) = full(Texts::english(), cx);
    cx.simulate_resize(gpui_kit::size(px(1120.), px(3200.)));
    for colors in examples() {
        show(Some(colors), cx);
        go_to(Page::Settings, &source, &view, cx);
        has_only_colours_of_windows(&colors, "all of Settings", cx);
        point_at("settings-all", cx);
        // Its icon is red in our own themes. Without the icon this would check only the words.
        let scale = cx.update(|window, _| window.scale_factor());
        let button = place("settings-all", cx).scale(scale);
        let icons = icons(cx);
        assert!(
            icons.iter().any(|icon| button.contains(&icon.center())),
            "{icons:?} on {button:?}"
        );
        has_only_colours_of_windows(&colors, "the pointer on a button that deletes", cx);
    }
    SHOWN.set(None);
}

#[gpui_kit::test]
fn the_window_at_the_icon_takes_every_colour_from_windows(cx: &mut TestAppContext) {
    with_letters(cx);
    let (_, _, cx, _) = quick_view::after(Story::MemoryPressure, 40, cx);
    for colors in examples() {
        show(Some(colors), cx);
        has_only_colours_of_windows(&colors, "the quick view", cx);
        point_at("quick-button", cx);
        has_only_colours_of_windows(&colors, "the pointer on its button", cx);
    }
    SHOWN.set(None);
}

#[gpui_kit::test]
fn the_widget_takes_every_colour_from_windows(cx: &mut TestAppContext) {
    with_letters(cx);
    widget::start(cx);
    let source = sim(Story::MemoryPressure);
    run_until(&source, 40);
    let (_, cx, _) = widget::open(source, WidgetSize::Medium, cx);
    for colors in examples() {
        show(Some(colors), cx);
        has_only_colours_of_windows(&colors, "the widget", cx);
    }
    SHOWN.set(None);
}

/// How wide and how high a quad is, in pixels of the design.
fn size(quad: &Quad, scale: f32) -> (f32, f32) {
    let size = quad.bounds.size;
    (size.width.0 / scale, size.height.0 / scale)
}

/// The rows that are filled with highlight.
fn filled_rows(colors: &SystemColors, cx: &mut VisualTestContext) -> Vec<Bounds<ScaledPixels>> {
    let scale = cx.update(|window, _| window.scale_factor());
    let is_filled = |quad: &Quad| {
        let (wide, high) = size(quad, scale);
        let is_row = wide > 600. && (20. ..60.).contains(&high);
        is_row && ground(quad) == Some(colors.highlight) && covers(quad, quad.bounds.center())
    };
    let quads = quads(cx).into_iter().filter(is_filled);
    let mut rows: Vec<_> = quads.map(|quad| quad.bounds).collect();
    // A shape with lines is painted in pieces, each with the place of the whole.
    rows.dedup();
    rows
}

/// One row is filled. What lies on it has the text of highlight, such as its bar and the lines.
pub(super) fn chosen_row(
    colors: &SystemColors,
    cx: &mut VisualTestContext,
) -> Bounds<ScaledPixels> {
    let rows = filled_rows(colors, cx);
    assert_eq!(rows.len(), 1, "{rows:?}");
    let row = rows[0];
    let inside: Vec<_> = quads(cx)
        .into_iter()
        .filter(|quad| row.contains(&quad.bounds.center()) && quad.bounds != row)
        .collect();
    let colours = inside
        .iter()
        .flat_map(|quad| ground(quad).into_iter().chain(line(quad)));
    let mut shapes = 0;
    for colour in colours {
        assert!(
            [colors.highlight, colors.highlight_text].contains(&colour),
            "{colour:?}"
        );
        shapes += 1;
    }
    assert!(shapes >= 1, "{shapes}");
    words_can_be_read(colors, "the chosen row", cx);
    row
}

#[gpui_kit::test]
fn the_chosen_row_is_filled_with_highlight(cx: &mut TestAppContext) {
    let (source, view, cx) = full(Texts::english(), cx);
    let colors = examples().next().unwrap();
    show(Some(colors), cx);
    go_to(Page::Processes, &source, &view, cx);
    assert!(filled_rows(&colors, cx).is_empty());
    choose_an_app(&view, cx);
    chosen_row(&colors, cx);
    let scale = cx.update(|window, _| window.scale_factor());
    // Every other table.
    for page in [Page::Details, Page::Services, Page::Startup, Page::Users] {
        go_to(page, &source, &view, cx);
        if page == Page::Users {
            // A person is chosen there from the start.
            chosen_row(&colors, cx);
            break;
        }
        assert!(filled_rows(&colors, cx).is_empty(), "{page:?}");
        let at = (240_u16..700).step_by(20).find_map(|y| {
            let at = point(px(500.), px(f32::from(y)));
            cx.simulate_click(at, Modifiers::default());
            draw(cx);
            (!filled_rows(&colors, cx).is_empty()).then_some(at)
        });
        let at = at.unwrap_or_else(|| panic!("no row of {page:?} is filled"));
        assert!(chosen_row(&colors, cx).contains(&at.scale(scale)));
    }
    SHOWN.set(None);
}

/// The columns of the picture beside the sentence: where each is, and the colour in its middle.
/// Each piece of a shape with lines has a mask that says where it is painted.
fn picture(cx: &mut VisualTestContext) -> Vec<(Bounds<ScaledPixels>, Option<Hsla>)> {
    let place: Bounds<Pixels> = cx.debug_bounds("now-picture").unwrap();
    let scale = cx.update(|window, _| window.scale_factor());
    let place = place.scale(scale);
    let mut columns = Vec::new();
    for quad in quads(cx) {
        let (wide, high) = size(&quad, scale);
        let middle = quad.bounds.center();
        if !place.contains(&middle) || !(8. ..10.).contains(&wide) || high < 3. {
            continue;
        }
        let at = columns
            .iter()
            .position(|(bounds, _)| *bounds == quad.bounds);
        let at = at.unwrap_or_else(|| {
            columns.push((quad.bounds, None));
            columns.len() - 1
        });
        if covers(&quad, middle)
            && let Some(colour) = ground(&quad)
        {
            columns[at].1 = Some(colour);
        }
    }
    columns
}

#[gpui_kit::test]
fn quiet_columns_are_outlines_and_the_lit_one_is_solid(cx: &mut TestAppContext) {
    let (_, _, cx) = now_after(Story::MemoryPressure, 40, cx);
    let colors = examples().next().unwrap();
    show(Some(colors), cx);
    let columns = picture(cx);
    let of = |colour: Option<Hsla>, columns: &[(Bounds<ScaledPixels>, Option<Hsla>)]| {
        columns
            .iter()
            .filter(|(_, middle)| *middle == colour)
            .count()
    };
    assert_eq!(of(Some(colors.window_text), &columns), 1, "{columns:?}");
    assert_eq!(of(None, &columns), columns.len() - 1, "{columns:?}");
    assert!(columns.len() >= 4, "{columns:?}");
    // What is free has only the line at its top, so that it differs from what is in use.
    let quads = quads(cx);
    let has_sides = |place: &Bounds<ScaledPixels>| {
        let side = point(place.left() + ScaledPixels(0.5), place.center().y);
        let mut pieces = quads.iter().filter(|quad| quad.bounds == *place);
        pieces.any(|quad| covers(quad, side))
    };
    let quiet = columns.iter().filter(|(_, middle)| middle.is_none());
    let free = quiet.filter(|(place, _)| !has_sides(place)).count();
    assert_eq!(free, 1, "{columns:?}");
    // Our own themes fill them, except the column of what is free.
    show(None, cx);
    let light = Tokens::get().system(false);
    let filled = picture(cx);
    assert_eq!(filled.len(), columns.len(), "{filled:?}");
    assert_eq!(of(Some(light.lit), &filled), 1, "{filled:?}");
    assert_eq!(of(None, &filled), 1, "{filled:?}");
}

/// The text fields, the scroll bars and the tooltips come from the library (`system.md` 3.7).
#[gpui_kit::test]
fn the_library_takes_the_colours_of_the_window(cx: &mut TestAppContext) {
    let (_, _, cx) = now_after(Story::Calm, 5, cx);
    let light = Tokens::get().system(false);
    let is_ours = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let theme = cx.theme();
            assert_eq!(theme.popover, light.raise);
            assert_eq!(theme.foreground, light.ink);
            assert_eq!(theme.muted_foreground, light.ink_2);
            assert!(theme.shadow);
        });
    };
    is_ours(cx);
    for colors in examples() {
        show(Some(colors), cx);
        cx.update(|_, cx| {
            let theme = cx.theme();
            assert_eq!(theme.popover, colors.window);
            assert_eq!(theme.popover_foreground, colors.window_text);
            assert_eq!(theme.border, colors.window_text);
            assert_eq!(theme.caret, colors.window_text);
            assert_eq!(theme.primary, colors.highlight);
            assert_eq!(theme.primary_foreground, colors.highlight_text);
            assert_eq!(theme.button, colors.button_face);
            assert_eq!(theme.button_foreground, colors.button_text);
            assert!(!theme.shadow);
            // The library draws selected words in the colour that they have.
            let selected = ratio(theme.foreground, theme.selection);
            assert!(selected >= 4.5, "{selected:.2}");
            assert_ne!(theme.selection, theme.background);
        });
    }
    show(None, cx);
    is_ours(cx);
}

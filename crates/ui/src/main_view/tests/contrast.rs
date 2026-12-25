//! A contrast theme of Windows on the screen (`system.md` 3.4): every colour is one of Windows, and a
//! state is a shape instead of a shade.

use super::{draw, now::now_after};
use crate::{
    Page,
    main_view::MainView,
    processes,
    theme::{SHOWN, SystemColors, Tokens, ratio},
};
use gpui_kit::{
    Bounds, Entity, Hsla, Pixels, Quad, ScaledPixels, TestAppContext, VisualTestContext,
    component::ActiveTheme as _,
};
use tasklumen_core::{model::PerfView, sim::Story};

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

fn go_to(view: &Entity<MainView>, page: Page, cx: &mut VisualTestContext) {
    cx.update(|window, cx| view.update(cx, |view, cx| view.open_page(page, window, cx)));
    draw(cx);
}

/// Chooses the app in the first row of Processes, which is always in view.
fn choose_an_app(view: &Entity<MainView>, cx: &mut VisualTestContext) {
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
fn ground(quad: &Quad) -> Option<Hsla> {
    quad.background.as_solid().filter(|colour| colour.a > 0.)
}

/// The line around a quad, if it has one.
pub(super) fn line(quad: &Quad) -> Option<Hsla> {
    let widths = &quad.border_widths;
    let is_wide = [widths.top, widths.right, widths.bottom, widths.left]
        .iter()
        .any(|width| width.0 > 0.);
    Some(quad.border_color).filter(|colour| is_wide && colour.a > 0.)
}

/// No ground, line or letter of the last frame has a colour that is not one of Windows.
pub(super) fn has_only_colours_of_windows(
    colors: &SystemColors,
    what: &str,
    cx: &mut VisualTestContext,
) {
    let known = [
        colors.window,
        colors.window_text,
        colors.gray_text,
        colors.hot_light,
        colors.highlight,
        colors.highlight_text,
        colors.button_face,
        colors.button_text,
    ];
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
    let known = known.map(|colour| format!("{colour:?}"));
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

#[gpui_kit::test]
fn every_page_takes_every_colour_from_windows(cx: &mut TestAppContext) {
    let (_, view, cx) = now_after(Story::MemoryPressure, 40, cx);
    for colors in examples() {
        show(Some(colors), cx);
        for page in PAGES.into_iter().chain([Page::LookBack]) {
            go_to(&view, page, cx);
            has_only_colours_of_windows(&colors, &format!("{page:?}"), cx);
        }
        go_to(&view, Page::Processes, cx);
        choose_an_app(&view, cx);
        has_only_colours_of_windows(&colors, "a chosen row", cx);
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

/// How wide and how high a quad is, in pixels of the design.
fn size(quad: &Quad, scale: f32) -> (f32, f32) {
    let size = quad.bounds.size;
    (size.width.0 / scale, size.height.0 / scale)
}

#[gpui_kit::test]
fn the_chosen_row_is_filled_with_highlight(cx: &mut TestAppContext) {
    let (_, view, cx) = now_after(Story::MemoryPressure, 40, cx);
    let colors = examples().next().unwrap();
    show(Some(colors), cx);
    go_to(&view, Page::Processes, cx);
    let scale = cx.update(|window, _| window.scale_factor());
    let filled = |cx: &mut VisualTestContext| -> Vec<Bounds<ScaledPixels>> {
        let is_filled = |quad: &Quad| {
            let (wide, high) = size(quad, scale);
            let is_row = wide > 600. && (20. ..60.).contains(&high);
            is_row && ground(quad) == Some(colors.highlight)
        };
        let quads = quads(cx).into_iter().filter(is_filled);
        let mut rows: Vec<_> = quads.map(|quad| quad.bounds).collect();
        // A shape with lines is painted in pieces, each with the place of the whole.
        rows.dedup();
        rows
    };
    assert!(filled(cx).is_empty());
    choose_an_app(&view, cx);
    let rows = filled(cx);
    assert_eq!(rows.len(), 1, "{rows:?}");
    // What lies on it has the text of highlight: its bar, the ruler of memory and the lines.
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
    assert!(shapes >= 2, "{shapes}");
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
        if quad.content_mask.bounds.contains(&middle)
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

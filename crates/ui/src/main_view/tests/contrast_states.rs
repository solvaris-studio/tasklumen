//! A state is a shape in a contrast theme (`system.md` 3.4). Each shade of our own themes is the colour
//! of the window there, which is a colour of Windows too: a state that went back to a shade would pass
//! where only the colours are checked. These tests look for the shape itself.

use super::{
    contrast::{
        choose_an_app, chosen_row, covers, examples, full, go_to, ground, line, lines_around,
        place, point_at, quads, show, words_can_be_read,
    },
    draw,
};
use crate::{
    Page,
    startup_apps::{self, Page as Startup},
    theme::SystemColors,
};
use gpui_kit::{
    Bounds, Hsla, Modifiers, MouseButton, Pixels, ScaledPixels, TestAppContext, VisualTestContext,
    base::LayoutDirection, point, px, size,
};
use tasklumen_i18n::Texts;

/// What is filled with highlight, each place once.
fn filled(colors: &SystemColors, cx: &mut VisualTestContext) -> Vec<Bounds<ScaledPixels>> {
    let mut places = Vec::new();
    for quad in quads(cx) {
        let is_filled =
            ground(&quad) == Some(colors.highlight) && covers(&quad, quad.bounds.center());
        if is_filled && !places.contains(&quad.bounds) {
            places.push(quad.bounds);
        }
    }
    places
}

fn scale(cx: &mut VisualTestContext) -> f32 {
    cx.update(|window, _| window.scale_factor())
}

/// The grounds and the lines of all that lies in this place.
fn inside(place: Bounds<Pixels>, cx: &mut VisualTestContext) -> (Vec<Hsla>, Vec<Hsla>) {
    let place = place.scale(scale(cx));
    let is_inside = |at: &Bounds<ScaledPixels>| {
        at.left().0 >= place.left().0 - 1.
            && at.right().0 <= place.right().0 + 1.
            && at.top().0 >= place.top().0 - 1.
            && at.bottom().0 <= place.bottom().0 + 1.
    };
    let quads = quads(cx).into_iter().filter(|quad| is_inside(&quad.bounds));
    let quads: Vec<_> = quads.collect();
    (
        quads.iter().filter_map(ground).collect(),
        quads.iter().filter_map(line).collect(),
    )
}

#[gpui_kit::test]
fn the_open_page_has_a_frame_of_highlight(cx: &mut TestAppContext) {
    let (source, view, cx) = full(Texts::english(), cx);
    let entries = [
        ("nav-now", Page::Now),
        ("nav-processes", Page::Processes),
        ("nav-settings", Page::Settings),
    ];
    for colors in examples() {
        show(Some(colors), cx);
        for (open, page) in entries {
            go_to(page, &source, &view, cx);
            for (entry, _) in entries {
                let lines = lines_around(entry, cx);
                let has_frame = lines.contains(&(colors.highlight, 2.));
                assert_eq!(has_frame, entry == open, "{page:?}, {entry}: {lines:?}");
            }
        }
    }
    show(None, cx);
}

#[gpui_kit::test]
fn the_chosen_range_is_filled_with_highlight(cx: &mut TestAppContext) {
    let (source, view, cx) = full(Texts::english(), cx);
    for colors in examples() {
        show(Some(colors), cx);
        go_to(Page::AppHistory, &source, &view, cx);
        let mut places = Vec::new();
        for days in [1, 30] {
            view.update(cx, |view, cx| view.choose_range(days, cx));
            draw(cx);
            let filled = filled(&colors, cx);
            assert_eq!(filled.len(), 1, "{days} days: {filled:?}");
            assert!(filled[0].size.width.0 < 200. * scale(cx), "{filled:?}");
            words_can_be_read(&colors, "the ranges", cx);
            places.push(filled[0]);
        }
        assert_ne!(places[0], places[1]);
    }
    show(None, cx);
}

#[gpui_kit::test]
fn a_row_under_the_pointer_has_a_frame_and_a_button_is_filled(cx: &mut TestAppContext) {
    let (source, view, cx) = full(Texts::english(), cx);
    let nowhere = point(px(700.), px(16.));
    for colors in examples() {
        show(Some(colors), cx);
        go_to(Page::Processes, &source, &view, cx);
        let scale = scale(cx);
        let framed_rows = |cx: &mut VisualTestContext| {
            let mut rows: Vec<_> = quads(cx)
                .into_iter()
                .filter(|quad| line(quad) == Some(colors.highlight))
                .map(|quad| quad.bounds)
                .filter(|place| place.size.width.0 > 600. * scale)
                .collect();
            rows.dedup();
            rows
        };
        cx.simulate_mouse_move(nowhere, None, Modifiers::default());
        draw(cx);
        assert!(framed_rows(cx).is_empty());
        let at = point(px(500.), px(400.));
        cx.simulate_mouse_move(at, None, Modifiers::default());
        draw(cx);
        let rows = framed_rows(cx);
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert!(rows[0].contains(&at.scale(scale)));

        // A second button: it is filled only under the pointer.
        let button = place("find", cx);
        assert!(!inside(button, cx).0.contains(&colors.highlight));
        point_at("find", cx);
        let (grounds, lines) = inside(button, cx);
        assert!(grounds.contains(&colors.highlight), "{grounds:?}");
        assert!(lines.contains(&colors.highlight_text), "{lines:?}");
        words_can_be_read(&colors, "a button under the pointer", cx);

        // The main button is always filled. A line inside its edge says that the pointer is there.
        go_to(Page::Now, &source, &view, cx);
        cx.simulate_mouse_move(nowhere, None, Modifiers::default());
        draw(cx);
        let button = place("now-button", cx);
        let (grounds, lines) = inside(button, cx);
        assert!(grounds.contains(&colors.highlight), "{grounds:?}");
        assert!(lines.is_empty(), "{lines:?}");
        point_at("now-button", cx);
        let (grounds, lines) = inside(button, cx);
        assert!(grounds.contains(&colors.highlight), "{grounds:?}");
        assert!(lines.contains(&colors.highlight_text), "{lines:?}");
    }
    show(None, cx);
}

/// Nothing else draws the window here: the field itself has to ask for it.
#[gpui_kit::test]
fn the_line_of_a_field_follows_the_pointer(cx: &mut TestAppContext) {
    let (_, _, cx) = full(Texts::english(), cx);
    let field = place("search-field", cx).center();
    for colors in examples() {
        show(Some(colors), cx);
        for (at, colour) in [
            (field, colors.highlight),
            (point(px(700.), px(400.)), colors.window_text),
            (field, colors.highlight),
        ] {
            cx.simulate_mouse_move(at, None, Modifiers::default());
            let lines = lines_around("search-field", cx);
            assert!(lines.contains(&(colour, 1.)), "{at:?}: {lines:?}");
        }
    }
    show(None, cx);
}

/// How many frames the window asks for by itself, until it asks for none.
fn more_frames(cx: &mut VisualTestContext) -> usize {
    for frames in 0..5 {
        if cx.update(|window, cx| window.simulate_next_frame(cx)) == 0 {
            return frames;
        }
        cx.run_until_parked();
    }
    panic!("the window draws for ever");
}

/// The library takes the ground from where the pointer is now, and the colour of the words from the
/// frame before. A menu that opens under the pointer needs one more frame, and only in a contrast
/// theme, where the words change too.
#[gpui_kit::test]
fn what_opens_under_a_still_pointer_can_be_read_after_one_more_frame(cx: &mut TestAppContext) {
    let (source, view, cx) = full(Texts::english(), cx);
    go_to(Page::Processes, &source, &view, cx);
    let none = Modifiers::default();
    for colors in examples().map(Some).chain([None]) {
        show(colors, cx);
        let scale = scale(cx);
        let mut under = 0;
        // So low in the window that the menu has to move up.
        for y in [500., 530., 560., 590., 620., 650.] {
            let at = point(px(1040.), px(y));
            cx.simulate_mouse_move(at, None, none);
            draw(cx);
            assert_eq!(more_frames(cx), 0, "before the menu, at {y}");
            cx.simulate_mouse_down(at, MouseButton::Right, none);
            cx.simulate_mouse_up(at, MouseButton::Right, none);
            assert!(view.read_with(cx, |view, _| view.menu.is_some()), "at {y}");
            let frames = more_frames(cx);
            match colors {
                Some(colors) => {
                    let is_entry = |place: &Bounds<ScaledPixels>| {
                        place.size.width.0 < 600. * scale && place.contains(&at.scale(scale))
                    };
                    let is_under = filled(&colors, cx).iter().any(is_entry);
                    assert_eq!(frames, usize::from(is_under), "at {y}");
                    under += frames;
                    words_can_be_read(&colors, "the menu", cx);
                }
                None => assert_eq!(frames, 0, "our own theme, at {y}"),
            }
            cx.simulate_keystrokes("escape");
            draw(cx);
        }
        assert!(colors.is_none() || under >= 2, "{under} entries");
    }
}

/// The buttons of the window have the same need when a change of its size brings one of them under the
/// pointer. After a change of size the library's window for tests says that the pointer is in the corner,
/// where the button that closes the window stands in Hebrew.
#[gpui_kit::test]
fn a_button_of_the_window_under_a_still_pointer_can_be_read(cx: &mut TestAppContext) {
    let (_, _, cx) = full(Texts::hebrew(), cx);
    let corner = point(px(0.), px(0.));
    let mut wide = 1120.;
    for colors in examples().map(Some).chain([None]) {
        show(colors, cx);
        cx.simulate_mouse_move(point(px(700.), px(400.)), None, Modifiers::default());
        draw(cx);
        assert_eq!(more_frames(cx), 0, "before the change of size");
        wide += 8.;
        cx.simulate_resize(size(px(wide), px(760.)));
        let frames = more_frames(cx);
        assert_eq!(frames, usize::from(colors.is_some()));
        let button = place("close", cx);
        assert!(button.contains(&corner), "{button:?}");
        if let Some(colors) = colors {
            let (grounds, _) = inside(button, cx);
            assert!(grounds.contains(&colors.highlight), "{grounds:?}");
            words_can_be_read(&colors, "a button of the window", cx);
        }
    }
    cx.update(|_, cx| crate::direction::set(LayoutDirection::Ltr, cx));
}

/// The entry that the keyboard chose is filled already. The pointer on it must not take its frame.
#[gpui_kit::test]
fn the_chosen_entry_of_a_menu_keeps_its_frame_under_the_pointer(cx: &mut TestAppContext) {
    let (source, view, cx) = full(Texts::english(), cx);
    let none = Modifiers::default();
    for colors in examples() {
        show(Some(colors), cx);
        go_to(Page::Processes, &source, &view, cx);
        let scale = scale(cx);
        // The menu opens below the pointer, which stands on its corner and on no entry.
        let at = point(px(500.), px(300.));
        cx.simulate_mouse_move(at, None, none);
        cx.simulate_mouse_down(at, MouseButton::Right, none);
        cx.simulate_mouse_up(at, MouseButton::Right, none);
        draw(cx);
        assert!(view.read_with(cx, |view, _| view.menu.is_some()));
        let before = filled(&colors, cx);
        cx.simulate_keystrokes("down");
        draw(cx);
        let mut entries = filled(&colors, cx);
        entries.retain(|place| !before.contains(place));
        assert_eq!(entries.len(), 1, "{entries:?}");
        let entry = entries[0];
        let frame = |cx: &mut VisualTestContext| -> Vec<_> {
            let quads = quads(cx).into_iter();
            let quads = quads.filter(|quad| quad.bounds == entry);
            quads.filter_map(|quad| line(&quad)).collect()
        };
        assert!(frame(cx).contains(&colors.highlight_text));
        let middle = entry.center();
        let middle = point(px(middle.x.0 / scale), px(middle.y.0 / scale));
        cx.simulate_mouse_move(middle, None, none);
        draw(cx);
        let lines = frame(cx);
        assert!(lines.contains(&colors.highlight_text), "{lines:?}");
        assert!(!lines.contains(&colors.highlight), "{lines:?}");
        words_can_be_read(&colors, "the chosen entry under the pointer", cx);
        cx.simulate_keystrokes("escape");
        draw(cx);
    }
    show(None, cx);
}

/// The band of the sorted column has a line at each side, over the head and over the rows. As a ground it
/// would have the colour of the window, and nobody would see it.
#[gpui_kit::test]
fn the_band_of_the_sorted_column_has_a_line_at_each_side(cx: &mut TestAppContext) {
    let (source, view, cx) = full(Texts::english(), cx);
    // In Details only the head has the band.
    let pages = [(Page::Processes, 4), (Page::Users, 2), (Page::Details, 1)];
    for colors in examples() {
        show(Some(colors), cx);
        let scale = scale(cx);
        for (page, at_least) in pages {
            go_to(page, &source, &view, cx);
            // How many pieces stand above each other, by their place from the left.
            let mut lines: Vec<(f32, usize)> = Vec::new();
            for quad in quads(cx) {
                let (place, colour) = (quad.bounds, ground(&quad));
                let is_line = (place.size.width.0 / scale - 1.).abs() < 0.5
                    && (28. ..70.).contains(&(place.size.height.0 / scale))
                    && covers(&quad, place.center())
                    // The second one on the chosen row.
                    && [Some(colors.window_text), Some(colors.highlight_text)].contains(&colour);
                if !is_line {
                    continue;
                }
                let x = place.left().0;
                match lines.iter_mut().find(|(at, _)| (at - x).abs() < 1.) {
                    Some((_, pieces)) => *pieces += 1,
                    None => lines.push((x, 1)),
                }
            }
            assert_eq!(lines.len(), 2, "{page:?}: {lines:?}");
            assert_eq!(lines[0].1, lines[1].1, "{page:?}: {lines:?}");
            assert!(lines[0].1 >= at_least, "{page:?}: {lines:?}");
        }
    }
    show(None, cx);
}

#[gpui_kit::test]
fn a_switch_that_cannot_be_used_is_a_gray_outline(cx: &mut TestAppContext) {
    let (source, view, cx) = full(Texts::english(), cx);
    cx.simulate_resize(size(px(1120.), px(3200.)));
    for colors in examples() {
        show(Some(colors), cx);
        go_to(Page::Settings, &source, &view, cx);
        let switch = place("settings-instead", cx);
        let (grounds, lines) = inside(switch, cx);
        assert!(grounds.is_empty(), "{grounds:?}");
        assert!(lines.len() >= 2, "{lines:?}");
        assert!(
            lines.iter().all(|line| *line == colors.gray_text),
            "{lines:?}"
        );

        // On a chosen row gray is the text of highlight: the two still differ by their shape.
        go_to(Page::Startup, &source, &view, cx);
        let page = view.read_with(cx, |view, _| startup_apps::page(&view.startup, &view.texts));
        let Startup::Table { groups, .. } = page else {
            panic!("{page:?}");
        };
        let rows: Vec<_> = groups.into_iter().flat_map(|group| group.rows).collect();
        for is_locked in [true, false] {
            let row = rows
                .iter()
                .find(|row| row.on == Some(true) && row.locked.is_some() == is_locked);
            let row = row.unwrap_or_else(|| panic!("no app that starts, locked: {is_locked}"));
            view.update(cx, |view, cx| {
                view.startup.selected = Some(row.key.clone());
                cx.notify();
            });
            draw(cx);
            chosen_row(&colors, cx);
            let name = format!("startup-switch-{}", row.name).leak();
            let switch = place(name, cx);
            let (grounds, lines) = inside(switch, cx);
            assert_eq!(grounds.is_empty(), is_locked, "{}: {grounds:?}", row.name);
            assert_eq!(lines.is_empty(), !is_locked, "{}: {lines:?}", row.name);
        }
    }
    show(None, cx);
}

/// From right to left the bar of the chosen row stands at the right.
#[gpui_kit::test]
fn in_hebrew_the_shapes_stand_at_the_other_side(cx: &mut TestAppContext) {
    let (source, view, cx) = full(Texts::hebrew(), cx);
    assert!(crate::direction::is_rtl());
    for colors in examples() {
        show(Some(colors), cx);
        go_to(Page::Processes, &source, &view, cx);
        choose_an_app(&view, cx);
        super::contrast::has_only_colours_of_windows(&colors, "a chosen row in Hebrew", cx);
        let row = chosen_row(&colors, cx);
        let scale = scale(cx);
        let bars: Vec<_> = quads(cx)
            .into_iter()
            .filter(|quad| ground(quad) == Some(colors.highlight_text))
            .map(|quad| quad.bounds)
            .filter(|bar| row.contains(&bar.center()))
            .filter(|bar| (bar.size.width.0 / scale - 3.).abs() < 0.6)
            .collect();
        let is_at_the_right =
            |bar: &Bounds<ScaledPixels>| (bar.right().0 - row.right().0).abs() <= 1.;
        assert!(bars.iter().any(is_at_the_right), "{bars:?} on {row:?}");
    }
    show(None, cx);
    cx.update(|_, cx| crate::direction::set(LayoutDirection::Ltr, cx));
}

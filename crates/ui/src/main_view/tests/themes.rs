//! The themes in Settings (`system-surfaces.md` 2.3).

use super::{
    direction::is_mirror,
    draw,
    keyboard::{press, tab_to},
    now::now_after,
};
use crate::{
    Page,
    main_view::MainView,
    theme::{SHOWN, ThemeChoice, Tokens},
    themes::tests::{DUSK, Files},
};
use gpui_kit::{
    Entity, Hsla, Modifiers, TestAppContext, VisualTestContext, base::LayoutDirection, px, size,
};
use std::sync::Arc;
use tasklumen_core::sim::{SimProbe, Story};

fn settings(cx: &mut TestAppContext) -> (Arc<SimProbe>, Entity<MainView>, &mut VisualTestContext) {
    let (source, view, cx) = now_after(Story::Calm, 5, cx);
    cx.simulate_resize(size(px(1120.), px(900.)));
    cx.update(|window, cx| view.update(cx, |view, cx| view.open_page(Page::Settings, window, cx)));
    draw(cx);
    (source, view, cx)
}

fn chosen(view: &Entity<MainView>, cx: &mut VisualTestContext) -> ThemeChoice {
    view.read_with(cx, |view, _| view.themes.choice())
}

fn click(what: &'static str, cx: &mut VisualTestContext) {
    let bounds = cx.debug_bounds(what).unwrap_or_else(|| panic!("no {what}"));
    cx.simulate_click(bounds.center(), Modifiers::default());
    draw(cx);
    draw(cx);
}

/// Whether the page lies on this ground.
fn lies_on(ground: Hsla, cx: &mut VisualTestContext) -> bool {
    let quads = cx.update(|window, _| window.painted_quads());
    quads
        .iter()
        .any(|quad| quad.background.as_solid() == Some(ground) && quad.bounds.size.width.0 > 1000.)
}

/// In the order of the tiles, after "Same as Windows".
const BLUEPRINT: usize = 2;

#[gpui_kit::test]
fn a_click_on_a_theme_shows_it_at_once_and_windows_can_have_it_back(cx: &mut TestAppContext) {
    let (_, view, cx) = settings(cx);
    let tokens = Tokens::get();
    assert_eq!(chosen(&view, cx), ThemeChoice::Windows);
    assert!(lies_on(tokens.system(false).layer, cx));

    click("settings-theme-3", cx);
    assert_eq!(chosen(&view, cx), ThemeChoice::Own("blueprint"));
    assert!(lies_on(tokens.themes[BLUEPRINT].palette().layer, cx));
    assert!(!lies_on(tokens.system(false).layer, cx));

    click("settings-theme-0", cx);
    assert_eq!(chosen(&view, cx), ThemeChoice::Windows);
    assert!(lies_on(tokens.system(false).layer, cx));
}

#[gpui_kit::test]
fn the_arrows_choose_the_way_the_tiles_go(cx: &mut TestAppContext) {
    let (_, view, cx) = settings(cx);
    tab_to("settings-theme-0", &view, cx);
    let mut after = |key: &'static str, cx: &mut VisualTestContext| {
        press(key, cx);
        chosen(&view, cx)
    };
    assert_eq!(after("right", cx), ThemeChoice::Own("light"));
    assert_eq!(after("down", cx), ThemeChoice::Own("dark"));
    assert_eq!(after("left", cx), ThemeChoice::Own("light"));
    assert_eq!(after("up", cx), ThemeChoice::Windows);
    assert_eq!(after("up", cx), ThemeChoice::Windows);
    assert_eq!(after("end", cx), ThemeChoice::Own("overcast"));
    assert_eq!(after("home", cx), ThemeChoice::Windows);

    // From right to left, the next tile is at the left.
    cx.update(|_, cx| crate::direction::set(LayoutDirection::Rtl, cx));
    draw(cx);
    assert_eq!(after("left", cx), ThemeChoice::Own("light"));
    assert_eq!(after("right", cx), ThemeChoice::Windows);
    cx.update(|_, cx| crate::direction::set(LayoutDirection::Ltr, cx));
}

#[gpui_kit::test]
fn a_contrast_theme_of_windows_is_shown_in_place_of_the_choice(cx: &mut TestAppContext) {
    let (_, view, cx) = settings(cx);
    click("settings-theme-7", cx);
    let tokens = Tokens::get();
    let night = &tokens.contrasts[0];
    SHOWN.set(night.contrast);
    draw(cx);
    draw(cx);
    // The choice stays for the time after it.
    assert_eq!(chosen(&view, cx), ThemeChoice::Own("enamel"));
    assert!(lies_on(night.layer, cx));
    SHOWN.set(None);
    draw(cx);
    draw(cx);
    let enamel = tokens.theme("enamel").unwrap().palette().layer;
    assert!(lies_on(enamel, cx));
}

#[gpui_kit::test]
fn the_files_of_the_folder_stand_with_the_others(cx: &mut TestAppContext) {
    let (_, view, cx) = settings(cx);
    assert!(cx.debug_bounds("settings-themes-open").is_none());
    assert!(cx.debug_bounds("settings-theme-9").is_none());
    let files = Files::new(&[("dusk.json", DUSK), ("notes.json", "[]")]);
    view.update(cx, |view, cx| {
        view.themes = Arc::new(files);
        cx.notify();
    });
    draw(cx);
    assert!(cx.debug_bounds("settings-themes-open").is_some());
    assert!(cx.debug_bounds("settings-theme-refused-0").is_some());
    assert!(cx.debug_bounds("settings-theme-refused-1").is_none());
    let quiet = cx.debug_bounds("settings-theme-line").unwrap();
    click("settings-theme-9", cx);
    let ThemeChoice::Shared(dusk) = chosen(&view, cx) else {
        panic!("the theme of the file");
    };
    assert!(lies_on(dusk.theme.roles.get("layer").into(), cx));
    // Under its line, the colours that are not its own.
    let says = cx.debug_bounds("settings-theme-line").unwrap();
    assert!(says.size.height > quiet.size.height + px(20.), "{says:?}");
}

#[gpui_kit::test]
fn from_right_to_left_the_tiles_are_their_mirror(cx: &mut TestAppContext) {
    let (_, _, cx) = settings(cx);
    is_mirror(
        &[
            "settings-theme-0",
            "settings-theme-1",
            "settings-theme-5",
            "settings-theme-8",
            "settings-theme-line",
        ],
        cx,
    );
}

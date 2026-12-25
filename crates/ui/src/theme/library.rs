//! The colours of what comes from the library of components (`system.md` 3.7): the text fields with
//! their caret and selection, the scroll bars and the tooltips.

use super::{Palette, Tokens, mix, ratio};
use gpui_kit::{
    App, Global, Hsla, Window,
    component::{ActiveTheme as _, Theme, ThemeColor},
    px, transparent_black,
};

/// The palette that the library has now.
struct Dressed(Palette);

impl Global for Dressed {}

/// The library follows Windows between light and dark. That loads its own colours, so it gets ours
/// again.
pub(crate) fn follow(window: &mut Window, cx: &mut App) {
    Theme::sync_system_appearance(Some(window), cx);
    let palette = Tokens::get().now(cx.theme().mode.is_dark());
    put_on(palette, cx);
}

/// Gives the library the colours of this palette, unless it has them. Every window calls it when it
/// draws, because a contrast theme can come and go while it is open.
pub(crate) fn dress(palette: &Palette, cx: &mut App) {
    let has = cx.try_global::<Dressed>();
    if has.is_none_or(|dressed| dressed.0 != *palette) {
        put_on(palette.clone(), cx);
    }
}

fn put_on(palette: Palette, cx: &mut App) {
    Theme::update(cx, |theme| {
        colour(&mut theme.colors, &palette);
        theme.radius = px(4.);
        theme.radius_lg = px(8.);
        theme.shadow = palette.contrast.is_none();
        // Our own frames show the focus.
        theme.focus_ring = false;
    });
    cx.set_global(Dressed(palette));
}

fn colour(to: &mut ThemeColor, palette: &Palette) {
    let clear = transparent_black();
    let (primary, on_primary) = match palette.contrast {
        Some(colors) => (colors.highlight, colors.highlight_text),
        None => (palette.accent, palette.layer),
    };
    let (face, on_face) = match palette.contrast {
        Some(colors) => (colors.button_face, colors.button_text),
        None => (palette.layer, palette.ink),
    };
    let selection = selection(palette);
    let pairs: [(Hsla, &mut [&mut Hsla]); 18] = [
        (
            palette.layer,
            &mut [
                &mut to.background,
                &mut to.list,
                &mut to.list_even,
                &mut to.table,
                &mut to.table_even,
                &mut to.tab,
                &mut to.tab_active,
                &mut to.accordion,
                &mut to.danger_foreground,
                &mut to.success_foreground,
                &mut to.warning_foreground,
                &mut to.info_foreground,
                &mut to.slider_thumb,
                &mut to.switch_thumb,
            ],
        ),
        (
            palette.ink,
            &mut [
                &mut to.foreground,
                &mut to.popover_foreground,
                &mut to.group_box_foreground,
                &mut to.description_list_label_foreground,
                &mut to.sidebar_foreground,
                &mut to.sidebar_accent_foreground,
                &mut to.tab_active_foreground,
                &mut to.list_highlight_foreground,
                &mut to.table_head_foreground,
                &mut to.table_foot_foreground,
                &mut to.link,
                &mut to.caret,
                &mut to.ring,
            ],
        ),
        (
            palette.well,
            &mut [
                &mut to.muted,
                &mut to.group_box,
                &mut to.description_list_label,
                &mut to.list_head,
                &mut to.table_head,
                &mut to.table_foot,
                &mut to.tab_bar,
                &mut to.tab_bar_segmented,
                &mut to.skeleton,
            ],
        ),
        (
            palette.ink_2,
            &mut [
                &mut to.muted_foreground,
                &mut to.tab_foreground,
                &mut to.scrollbar_thumb_hover,
                &mut to.progress_bar,
                &mut to.slider_bar,
                &mut to.switch,
                &mut to.success,
                &mut to.success_hover,
                &mut to.success_active,
                &mut to.warning,
                &mut to.warning_hover,
                &mut to.warning_active,
                &mut to.info,
                &mut to.info_hover,
                &mut to.info_active,
            ],
        ),
        (
            palette.rule,
            &mut [
                &mut to.border,
                &mut to.table_row_border,
                &mut to.chart_grid,
                &mut to.status_bar_border,
                &mut to.window_border,
            ],
        ),
        (
            palette.control_edge,
            &mut [&mut to.input, &mut to.scrollbar_thumb],
        ),
        (palette.raise, &mut [&mut to.popover]),
        (palette.hover_raise, &mut [&mut to.accent]),
        (
            palette.hover,
            &mut [&mut to.list_hover, &mut to.table_hover],
        ),
        (
            selection,
            &mut [
                &mut to.selection,
                &mut to.list_active,
                &mut to.table_active,
                &mut to.drop_target,
                &mut to.sidebar_accent,
            ],
        ),
        (
            palette.accent,
            &mut [
                &mut to.link_hover,
                &mut to.link_active,
                &mut to.list_active_border,
                &mut to.table_active_border,
                &mut to.drag_border,
            ],
        ),
        (
            palette.critical,
            &mut [&mut to.danger, &mut to.danger_hover, &mut to.danger_active],
        ),
        (
            primary,
            &mut [
                &mut to.primary,
                &mut to.primary_hover,
                &mut to.primary_active,
                &mut to.sidebar_primary,
            ],
        ),
        (
            on_primary,
            &mut [
                &mut to.primary_foreground,
                &mut to.sidebar_primary_foreground,
            ],
        ),
        (palette.accent_face, &mut [&mut to.button_primary]),
        (
            face,
            &mut [
                &mut to.button,
                &mut to.button_secondary,
                &mut to.button_danger,
                &mut to.secondary,
            ],
        ),
        (
            on_face,
            &mut [
                &mut to.button_foreground,
                &mut to.button_secondary_foreground,
                &mut to.button_danger_foreground,
                &mut to.secondary_foreground,
            ],
        ),
        (
            clear,
            &mut [
                &mut to.scrollbar,
                &mut to.title_bar,
                &mut to.title_bar_border,
                &mut to.sidebar,
                &mut to.sidebar_border,
                &mut to.status_bar,
            ],
        ),
    ];
    for (colour, roles) in pairs {
        for role in roles {
            **role = colour;
        }
    }
    // An entry of a menu under the pointer is filled with highlight in a contrast theme.
    to.accent_foreground = match palette.contrast {
        Some(colors) => colors.highlight_text,
        None => palette.ink,
    };
    to.button_primary_foreground = palette.on_accent;
    to.button_primary_hover = palette.accent_face_hover;
    to.button_primary_active = palette.accent_face_press;
    for (hover, press) in [
        (&mut to.button_hover, &mut to.button_active),
        (
            &mut to.button_secondary_hover,
            &mut to.button_secondary_active,
        ),
        (&mut to.button_danger_hover, &mut to.button_danger_active),
        (&mut to.secondary_hover, &mut to.secondary_active),
    ] {
        (*hover, *press) = (palette.hover, palette.press);
    }
}

/// The ground of selected words. The library draws the words over it in the colour that they have, so
/// they must stay readable there. In a contrast theme the ground takes less of highlight until they
/// are; ours have a colour for it.
fn selection(palette: &Palette) -> Hsla {
    let Some(colors) = palette.contrast else {
        return palette.select;
    };
    (6..=100)
        .rev()
        .map(|percent| mix(palette.layer, colors.highlight, percent as f32 / 100.))
        .find(|ground| ratio(palette.ink, *ground) >= 4.5)
        .unwrap_or(palette.layer)
}

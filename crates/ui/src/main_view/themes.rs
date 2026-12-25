//! The group Theme in Settings (`system-surfaces.md` 2.3): a small picture of the window for each theme.
//! What is chosen shows at once.

use super::{
    MainView,
    pages::button,
    settings::{COLUMN, row, words},
    shapes::Shapes as _,
    stops::{self, Way},
};
use crate::direction::{self, Sides as _, h_flex};
use crate::theme::{self, Palette, Roles, ThemeChoice, Tokens};
use crate::themes::{self, Picture, Tile};
use gpui_kit::{
    AnyElement, Context, Div, Hsla, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, Window, accesskit::Toggled,
    component::v_flex, div, linear_color_stop, linear_gradient, prelude::FluentBuilder as _, px,
};

/// The picture, and a tile around it.
const WIDE: f32 = 96.;
const HIGH: f32 = 64.;
const AROUND: f32 = 4.;
const TILE: f32 = WIDE + 2. * AROUND;

impl MainView {
    pub(super) fn theme_group(
        &self,
        palette: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        if !self.themes_looked.replace(true) {
            let control = self.themes.clone();
            window.on_next_frame(move |_, _| control.look());
        }
        let tokens = Tokens::get();
        let (body, small) = (tokens.role("body"), tokens.role("small"));
        let group = themes::group(&*self.themes, palette.contrast.is_some(), &self.texts);
        let said = |text: String| words(small).text_color(palette.ink_2).child(text);

        let arrows =
            |way: Way| cx.listener(move |this, _: &crate::Up, _, cx| this.theme_by(way, cx));
        let down = cx.listener(|this, _: &crate::Down, _, cx| this.theme_by(stops::NEXT, cx));
        let first = cx.listener(|this, _: &crate::First, _, cx| this.theme_by(stops::FIRST, cx));
        let last = cx.listener(|this, _: &crate::Last, _, cx| this.theme_by(stops::LAST, cx));
        // The arrows to the sides go where the tiles go.
        let (to_right, to_left) = if direction::is_rtl() {
            (stops::PREVIOUS, stops::NEXT)
        } else {
            (stops::NEXT, stops::PREVIOUS)
        };
        let right = cx.listener(move |this, _: &crate::Open, _, cx| this.theme_by(to_right, cx));
        let left = cx.listener(move |this, _: &crate::Shut, _, cx| this.theme_by(to_left, cx));
        let count = group.tiles.len();
        let line = group.tiles[group.chosen].line.clone();
        let tiles = group.tiles.into_iter().enumerate().map(|(at, tile)| {
            let is_chosen = at == group.chosen;
            self.theme_tile(at, count, tile, is_chosen, palette, cx)
        });
        let tiles = h_flex()
            .id("settings-themes")
            .role(Role::RadioGroup)
            .aria_label(group.title.clone())
            .key_context(super::TILES)
            .track_focus(&self.themes_focus)
            .on_action(arrows(stops::PREVIOUS))
            .on_action(down)
            .on_action(first)
            .on_action(last)
            .on_action(right)
            .on_action(left)
            // The pictures begin where the words above them do.
            .ms(px(-AROUND))
            .mt(px(8.))
            .max_w(px(COLUMN + AROUND))
            .flex_wrap()
            .items_start()
            .gap_x(px(24.))
            .gap_y(px(16.))
            .children(tiles.collect::<Vec<_>>());

        let mut parts = vec![
            words(body)
                .font_weight(body.strong)
                .mt(px(12.))
                .mb(px(2.))
                .child(group.title)
                .into_any_element(),
        ];
        parts.extend(group.contrast.map(|text| said(text).into_any_element()));
        parts.push(tiles.into_any_element());
        parts.push(
            v_flex()
                .mt(px(12.))
                .mb(px(8.))
                .gap(px(4.))
                .debug_selector(|| "settings-theme-line".into())
                .when(!line.is_empty(), |lines| lines.child(said(line)))
                .children(group.notes.into_iter().map(said))
                .into_any_element(),
        );
        parts.extend(group.folder.map(|folder| {
            let open = button("settings-themes-open", folder.open, true, false, palette)
                .on_click(cx.listener(|this, _, _, _| this.themes.open_folder()));
            v_flex()
                .w_full()
                .border_t_1()
                .border_color(palette.rule)
                .child(row(&folder.row, true, open.into_any_element(), palette))
                .children(folder.refused.into_iter().enumerate().map(|(at, file)| {
                    v_flex()
                        .debug_selector(move || format!("settings-theme-refused-{at}"))
                        .ps(px(16.))
                        .pb(px(10.))
                        .child(words(body).child(file.name))
                        .child(said(file.text))
                }))
                .into_any_element()
        }));
        parts
    }

    fn theme_tile(
        &self,
        at: usize,
        count: usize,
        tile: Tile,
        is_chosen: bool,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> AnyElement {
        let small = Tokens::get().role("small");
        let picture = div()
            .relative()
            .w(px(WIDE))
            .h(px(HIGH))
            .rounded(px(4.))
            .border_1()
            .border_color(palette.control_edge)
            .overflow_hidden()
            .map(|frame| match &tile.picture {
                Picture::One(roles) => frame.child(window_of(roles, WIDE)),
                Picture::Both(light, dark) => {
                    let half = div().absolute().inset_s(px(WIDE / 2.)).top_0().size_full();
                    let half = half.overflow_hidden().child(window_of(dark, WIDE / 2.));
                    frame.child(window_of(light, WIDE)).child(half)
                }
            });
        let entry = v_flex()
            .id(("theme", at))
            .debug_selector(move || format!("settings-theme-{at}"))
            .role(Role::RadioButton)
            .aria_label(tile.name.clone())
            .aria_toggled(if is_chosen {
                Toggled::True
            } else {
                Toggled::False
            })
            .aria_position_in_set(at + 1)
            .aria_size_of_set(count)
            .when(!tile.line.is_empty(), |entry| {
                entry.aria_description(SharedString::from(tile.line.clone()))
            });
        // The group keeps the focus, and the reader names the theme that is chosen in it.
        let entry = if is_chosen {
            entry.aria_active_descendant()
        } else {
            entry
        };
        let choice = tile.choice;
        let entry = entry
            .relative()
            .w(px(TILE))
            .p(px(AROUND))
            .rounded(px(4.))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, window, cx| {
                window.focus(&this.themes_focus, cx);
                this.choose_theme(choice.clone(), cx);
            }))
            .child(picture)
            .child(
                div()
                    .w_full()
                    .h(px(3.))
                    .mt(px(4.))
                    .mb(px(5.))
                    .rounded(px(2.))
                    .when(is_chosen, |bar| bar.bg(palette.accent)),
            )
            .child(
                words(small)
                    .w_full()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .font_weight(if is_chosen {
                        small.strong
                    } else {
                        small.weight
                    })
                    .text_color(if is_chosen {
                        palette.ink
                    } else {
                        palette.ink_2
                    })
                    .child(tile.name),
            )
            .children(is_chosen.then(|| stops::frame(&self.themes_focus, palette)));
        if is_chosen {
            entry.into_any_element()
        } else {
            entry
                .pointed(Some(palette.hover), palette)
                .into_any_element()
        }
    }

    pub(super) fn choose_theme(&mut self, choice: ThemeChoice, cx: &mut Context<Self>) {
        self.themes.choose(choice);
        // As it is kept now: before the settings are read, a click changes nothing.
        theme::choose(&self.themes.choice());
        cx.refresh_windows();
    }

    /// The tiles as Settings shows them now, and the chosen one.
    pub(super) fn theme_choices(&self) -> (Vec<ThemeChoice>, usize) {
        let choice = self.themes.choice();
        let files = self.themes.files();
        let tiles = themes::tiles(&choice, files.as_deref().unwrap_or_default(), &self.texts);
        let choices: Vec<_> = tiles.into_iter().map(|tile| tile.choice).collect();
        let chosen = choices.iter().position(|one| one.is_same(&choice));
        (choices, chosen.unwrap_or(0))
    }
}

/// A window of Tasklumen in the colours of a theme, as far as it goes from the start: the list of pages,
/// the sentence, the light that turns a corner, and quiet columns.
fn window_of(roles: &Roles, wide: f32) -> Div {
    let colour = |role: &str| Hsla::from(roles.get(role));
    let at = |x: f32, y: f32, w: f32, h: f32, role: &str| {
        div()
            .absolute()
            .inset_s(px(x))
            .top(px(y))
            .w(px(w))
            .h(px(h))
            .bg(colour(role))
    };
    let columns = [(56., 16.), (63., 11.), (70., 8.), (77., 5.)];
    div()
        .absolute()
        .inset_s(px(0.))
        .top_0()
        .w(px(wide))
        .h(px(HIGH))
        .bg(linear_gradient(
            180.,
            linear_color_stop(colour("mica-a"), 0.),
            linear_color_stop(colour("mica-b"), 1.),
        ))
        .children([16., 22., 28.].map(|y| at(6., y, 10., 2., "ink-3")))
        .child(
            at(22., 10., 80., 60., "layer")
                .rounded_ts(px(3.))
                .border_t_1()
                .border_s(px(1.))
                .border_color(colour("rule")),
        )
        .child(at(34., 18., 46., 2., "ink"))
        .child(at(34., 23., 28., 2., "ink"))
        .child(at(30., 28., 34., 3., "lit"))
        .child(at(30., 28., 3., 26., "lit"))
        .child(at(33., 31., 1., 23., "lit-edge"))
        .children(columns.map(|(x, high)| at(x, HIGH - 10. - high, 3., high, "column")))
        .child(at(30., HIGH - 10., 54., 1., "rule-strong"))
}

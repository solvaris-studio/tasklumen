//! The title bar of the window (`system.md` 5.2): logo and word, the finding in a few words, the
//! search field and the caption buttons. It is a row of our own, so Windows is told which parts
//! move the window and which are its buttons. A part that moves the window is never the parent
//! of something that can be clicked: Windows would take the click.

use super::{IN_BROWSER, MainView, shapes::Shapes as _, stops::Stop as _};
use crate::direction::Sides as _;
use crate::{
    details, now, processes, spoken,
    theme::{Palette, Tokens, TypeRole},
};
use gpui_kit::{
    Context, Focusable as _, Font, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, TextRun, Window,
    WindowControlArea,
    component::{Icon, IconName, Sizable as _, input::Input},
    div, font,
    prelude::FluentBuilder as _,
    px,
};
use std::time::Duration;
use tasklumen_core::model::{Page, Snapshot};

/// The height of the bar.
pub(super) const HEIGHT: f32 = 48.;
/// The caption buttons of Windows: 46 by 48.
const BUTTON: f32 = 46.;
/// The glyphs of the caption buttons, as Windows draws them.
pub(super) const GLYPHS: &str = "Segoe MDL2 Assets";

/// The typing rests when no key came for this long.
const RESTS: Duration = Duration::from_secs(1);

impl MainView {
    /// Has the search field say how many it found, "Search processes, 4 of 312", for a screen
    /// reader. The field of the component library takes no description, and Windows gets its
    /// placeholder only while it is empty, so its name says it. It waits until the typing rests, so
    /// that not every key brings a new number.
    pub(super) fn tell_hits(&mut self, cx: &mut Context<Self>) {
        if self.table.filter.trim().is_empty() {
            self.search_rests = None;
            self.search_hits = None;
            return;
        }
        self.search_rests = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(RESTS).await;
            let _ = this.update(cx, |this, cx| {
                this.count_hits();
                cx.notify();
            });
        }));
    }

    /// Counts what the search finds now, for the name of the field.
    pub(super) fn count_hits(&mut self) {
        let snapshot = self.latest();
        self.search_hits = self.hits(snapshot.as_deref());
    }

    /// "4 of 312", what the search finds in this snapshot. On Details the field searches that page,
    /// and everywhere else Processes (`system.md` 10.7).
    pub(super) fn hits(&self, snapshot: Option<&Snapshot>) -> Option<String> {
        if self.table.filter.trim().is_empty() {
            None
        } else if self.page == Page::Details {
            details::hits(snapshot, &self.table.filter, &self.texts)
        } else {
            processes::table(snapshot, &self.table, &self.texts).map(|table| table.count)
        }
    }

    pub(super) fn title_bar(
        &self,
        snapshot: Option<&Snapshot>,
        hits: Option<String>,
        palette: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let tokens = Tokens::get();
        let (body, small) = (tokens.role("body"), tokens.role("small"));
        let width = f32::from(window.viewport_size().width);
        // The logo and the word are at least as wide as the list of pages.
        let pages = super::pages::wide_list();
        let active = window.is_window_active();
        let word_colour = if active { palette.ink } else { palette.ink_3 };

        // Logo and word move the window, like the empty stretch after the finding.
        let name = div()
            .flex()
            .reading()
            .items_center()
            .flex_none()
            .h_full()
            .min_w(px(pages))
            .ps(px(14.))
            .gap(px(12.))
            .window_control_area(WindowControlArea::Drag)
            .child(logo(now::finds(snapshot), palette))
            .child(
                div()
                    .font_family(body.family)
                    .text_size(body.size)
                    .font_weight(body.strong)
                    .text_color(word_colour)
                    .child("Tasklumen"),
            );

        // The search field: its width follows the window (`system.md` 5.2).
        let field = if width >= 1400. {
            360.
        } else if width < 800. {
            200.
        } else if width < 1000. {
            260.
        } else {
            300.
        };
        let gap = if width < 800. { 8. } else { 16. };

        let room = width - pages - field - gap - if IN_BROWSER { 0. } else { 3. * BUTTON } - 24.;
        let left = |room: f32, chip: &Option<(_, f32)>| {
            room - chip.as_ref().map_or(0., |(_, width)| width + 8.)
        };
        // The shield goes first: it cannot be turned off.
        let admin = self.admin_chip(room, palette, window, cx);
        let room = left(room, &admin);
        let minute = self.minute_chip(room, palette, window, cx);
        let room = left(room, &minute);
        // In a narrow window, a recording goes before the numbers that stand still.
        let paused = self.paused_chip(room, palette, window, cx);
        let paused = paused.filter(|(_, width)| minute.is_none() || *width <= room);
        // The finding in a few words leads to Now. It is not shown on Now, and it is never cut.
        let room = left(room, &paused) - 2. * 10.;
        let finding = (self.page != Page::Now)
            .then(|| now::short(snapshot, &self.texts))
            .and_then(|words| {
                words
                    .into_iter()
                    .find(|words| measure(window, words, body) <= room)
            })
            .map(|words| {
                div()
                    .id("finding")
                    .role(Role::Link)
                    .aria_label(words.clone())
                    .flex()
                    .reading()
                    .items_center()
                    .flex_none()
                    .h(px(32.))
                    .px(px(10.))
                    .rounded(px(4.))
                    .cursor_pointer()
                    .font_family(body.family)
                    .text_size(body.size)
                    .text_color(palette.ink_2)
                    .pointed_face(Some(palette.well), palette)
                    .child(words)
                    .stop(palette)
                    // After the page, with the search field.
                    .tab_index(1)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_page(Page::Now, window, cx);
                        cx.notify();
                    }))
            });

        let focused = self.search.read(cx).focus_handle(cx).is_focused(window);
        let empty = self.table.filter.is_empty();
        let label = |id: &str| self.texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
        let after = if empty {
            (width >= 800.).then(|| {
                div()
                    .flex_none()
                    .font_family(small.family)
                    .text_size(small.size)
                    .text_color(palette.ink_3)
                    .child("Ctrl+F")
                    .into_any_element()
            })
        } else {
            Some(
                div()
                    .flex()
                    .reading()
                    .items_center()
                    .flex_none()
                    .gap(px(4.))
                    .children(hits.map(|hits| {
                        div()
                            // For the tests. A release build leaves it out.
                            .debug_selector(|| format!("search-hits-{hits}"))
                            .font_family(small.family)
                            .text_size(small.size)
                            .text_color(palette.ink_2)
                            .child(hits)
                    }))
                    .child(
                        div()
                            .id("search-clear")
                            // For the tests. A release build leaves it out.
                            .debug_selector(|| "search-clear".into())
                            .role(Role::Button)
                            .aria_label(label("search-clear"))
                            .flex()
                            .reading()
                            .items_center()
                            .justify_center()
                            .size(px(24.))
                            .rounded(px(4.))
                            .cursor_pointer()
                            .text_color(palette.ink_2)
                            .pointed_face(Some(palette.well), palette)
                            .child(Icon::new(IconName::Close).small())
                            .stop(palette)
                            .tab_index(1)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.search.update(cx, |search, cx| {
                                    search.clean(window, cx);
                                    search.focus(window, cx);
                                });
                            })),
                    )
                    .into_any_element(),
            )
        };
        let search = div()
            .flex()
            .reading()
            .items_center()
            .flex_none()
            .w(px(field))
            .h(px(32.))
            .ps(px(10.))
            .pe(px(6.))
            .gap(px(8.))
            .rounded(px(4.))
            .id("search-field")
            .debug_selector(|| "search-field".into())
            .field(focused, palette)
            .text_color(palette.ink_2)
            .child(Icon::new(IconName::Search).small())
            .child(
                div().flex_1().min_w_0().child(
                    Input::new(&self.search)
                        .appearance(false)
                        // The Tab key comes here after the page.
                        .tab_index(1)
                        .role(Role::SearchInput)
                        .aria_label(match &self.search_hits {
                            Some(hits) => spoken::both(&self.texts, &label("search"), hits),
                            None => label("search"),
                        }),
                ),
            )
            .children(after);

        let maximized = window.is_maximized();
        div()
            .flex()
            .reading()
            .items_center()
            .w_full()
            .h(px(HEIGHT))
            .flex_none()
            .child(name)
            .children(
                [admin, minute, paused]
                    .into_iter()
                    .flatten()
                    .map(|(chip, _)| div().flex_none().pe(px(8.)).child(chip)),
            )
            .children(finding)
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(search)
            .child(
                div()
                    .w(px(gap))
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            .when(!IN_BROWSER, |bar| {
                bar.child(caption(
                    "minimise",
                    "\u{E921}",
                    WindowControlArea::Min,
                    active,
                    palette,
                ))
                .child(caption(
                    "maximise",
                    if maximized { "\u{E923}" } else { "\u{E922}" },
                    WindowControlArea::Max,
                    active,
                    palette,
                ))
                .child(caption(
                    "close",
                    "\u{E8BB}",
                    WindowControlArea::Close,
                    active,
                    palette,
                ))
            })
    }
}

/// How wide a line of text is in this role.
pub(super) fn measure(window: &Window, words: &str, role: TypeRole) -> f32 {
    let text: SharedString = words.to_owned().into();
    let run = TextRun {
        len: text.len(),
        font: Font {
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
        .shape_line(text, role.size, &[run], None);
    f32::from(line.width)
}

/// One caption button. Windows presses it: the platform is told where it is.
fn caption(
    id: &'static str,
    glyph: &'static str,
    area: WindowControlArea,
    active: bool,
    palette: &Palette,
) -> impl IntoElement + use<> {
    let close = area == WindowControlArea::Close;
    // Close is not red: red is kept for what can destroy something.
    let (hover, hover_glyph) = if close {
        (palette.ink, palette.layer)
    } else {
        (palette.well, palette.ink)
    };
    let button = div()
        .id(id)
        // For the tests. A release build leaves it out.
        .debug_selector(move || id.to_owned())
        .flex()
        .reading()
        .items_center()
        .justify_center()
        .flex_none()
        .w(px(BUTTON))
        .h(px(HEIGHT))
        .font_family(GLYPHS)
        .text_size(px(10.))
        .text_color(if active { palette.ink } else { palette.ink_3 })
        .window_control_area(area)
        .child(glyph);
    match palette.contrast {
        Some(_) => button.pointed_face(None, palette),
        None => button.hover(move |style| style.bg(hover).text_color(hover_glyph)),
    }
}

/// The logo, 20 by 20: the tile, three columns and the light that turns a corner. The light is on only
/// while the sentence names something that slows the PC down (`system.md` 17).
fn logo(is_lit: bool, palette: &Palette) -> impl IntoElement + use<> {
    const SIZE: f32 = 20.;
    let at = |x: f32, y: f32, w: f32, h: f32, colour: Hsla| {
        div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(w))
            .h(px(h))
            .bg(colour)
    };
    // Drawn on a grid of 256 (`assets/logo/app.svg`).
    let unit = SIZE / 256.;
    let tile = div()
        .relative()
        .flex_none()
        .size(px(SIZE))
        .rounded(px(40. * unit));
    if palette.contrast.is_some() {
        // One drawing in the colour of the text, on whole pixels. Without a finding the light is an
        // outline.
        let light: &[_] = if is_lit {
            &[(6., 2., 12., 2.), (10., 4., 4., 15.)]
        } else {
            &[
                (6., 2., 12., 1.),
                (6., 3., 1., 1.),
                (17., 3., 1., 1.),
                (6., 4., 5., 1.),
                (13., 4., 5., 1.),
                (10., 5., 1., 14.),
                (13., 5., 1., 14.),
            ]
        };
        let columns = [(3., 14., 1., 5.), (7., 8., 1., 11.), (16., 11., 1., 8.)];
        let ink = palette.ink;
        return tile
            .children(
                columns
                    .iter()
                    .chain(light)
                    .map(|(x, y, w, h)| at(*x, *y, *w, *h, ink)),
            )
            .child(
                // Last, so that its line lies over the feet of the columns.
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(40. * unit))
                    .border_1()
                    .border_color(ink),
            );
    }
    let on_grid = |x: f32, y: f32, w: f32, h: f32, colour: u32| {
        let colour = gpui_kit::rgb(colour).into();
        at(x * unit, y * unit, w * unit, h * unit, colour)
    };
    let light = if is_lit { 0xFFC247 } else { 0xBCC6C0 };
    tile.overflow_hidden()
        .bg(gpui_kit::rgb(0x1E2420))
        .border(px((8. * unit).max(0.5)))
        .border_color(gpui_kit::rgb(0x66726B))
        .child(on_grid(32., 176., 32., 80., 0x7D8982))
        .child(on_grid(80., 112., 32., 144., 0x7D8982))
        .child(on_grid(192., 144., 32., 112., 0x7D8982))
        .child(on_grid(80., 32., 144., 24., light))
        .child(on_grid(128., 56., 48., 200., light))
}

//! The lines under words, in a text system that puts letters where Windows does: Hebrew from right to
//! left, and names in Latin letters and numbers inside it from left to right.

use super::{
    super::{marked::marked, stops},
    draw, reader,
};
use crate::theme::Tokens;
use gpui_kit::{
    AnyElement, Bounds, Context, DevicePixels, FocusHandle, Font, FontId, FontMetrics, FontRun,
    GlyphId, HighlightStyle, InteractiveElement as _, InteractiveText, IntoElement, LineLayout,
    NoopTextSystem, ParentElement as _, Pixels, PlatformTextSystem, Render, RenderGlyphParams,
    Result, ScaledPixels, ShapedGlyph, ShapedGlyphs, Size, Styled as _, StyledText, TestAppContext,
    TestDispatcher, TextLayout, TextRenderingMode, UnderlineStyle, Window, base::LayoutDirection,
    black, component, div, point, px, size,
};
use std::{borrow::Cow, ops::Range, sync::Arc};

/// The width of a letter.
const EM: f32 = 6.;
const LINE: f32 = 20.;
/// Room at the left for a space that hangs over the edge.
const LEFT: f32 = 30.;

struct BothWays(NoopTextSystem);

impl PlatformTextSystem for BothWays {
    fn add_fonts(&self, fonts: Vec<Cow<'static, [u8]>>) -> Result<()> {
        self.0.add_fonts(fonts)
    }
    fn all_font_names(&self) -> Vec<String> {
        self.0.all_font_names()
    }
    fn font_id(&self, font: &Font) -> Result<FontId> {
        self.0.font_id(font)
    }
    fn font_metrics(&self, font: FontId) -> FontMetrics {
        self.0.font_metrics(font)
    }
    fn typographic_bounds(&self, font: FontId, glyph: GlyphId) -> Result<Bounds<f32>> {
        self.0.typographic_bounds(font, glyph)
    }
    fn advance(&self, font: FontId, glyph: GlyphId) -> Result<Size<f32>> {
        self.0.advance(font, glyph)
    }
    fn glyph_for_char(&self, font: FontId, letter: char) -> Option<GlyphId> {
        self.0.glyph_for_char(font, letter)
    }
    fn glyph_raster_bounds(&self, params: &RenderGlyphParams) -> Result<Bounds<DevicePixels>> {
        self.0.glyph_raster_bounds(params)
    }
    fn rasterize_glyph(
        &self,
        params: &RenderGlyphParams,
        bounds: Bounds<DevicePixels>,
    ) -> Result<(Size<DevicePixels>, Vec<u8>)> {
        self.0.rasterize_glyph(params, bounds)
    }
    fn recommended_rendering_mode(&self, font: FontId, size: Pixels) -> TextRenderingMode {
        self.0.recommended_rendering_mode(font, size)
    }
    fn layout_line(&self, text: &str, size: Pixels, runs: &[FontRun]) -> LineLayout {
        let mut line = self.0.layout_line(text, size, runs);
        if let Some(run) = line.runs.first_mut() {
            let glyphs = on_screen(text).into_iter().zip(0_u16..);
            let glyphs = glyphs.map(|(index, column)| ShapedGlyph {
                id: GlyphId(1),
                position: point(px(EM * f32::from(column)), px(0.)),
                index,
                is_emoji: false,
            });
            run.glyphs = ShapedGlyphs::from_vec(glyphs.collect());
        }
        line
    }
}

/// The byte that each letter begins at, from the left of the screen to the right.
fn on_screen(text: &str) -> Vec<usize> {
    let way = |letter: char| match letter {
        'א'..='ת' => Some(true),
        letter if letter.is_ascii_alphanumeric() => Some(false),
        _ => None,
    };
    let base = text.chars().find_map(way).unwrap_or(false);
    let mut runs: Vec<(bool, Vec<usize>)> = Vec::new();
    for (at, letter) in text.char_indices() {
        let rtl = way(letter).unwrap_or_else(|| {
            // A space goes with the words around it if both read the same way.
            let before = text[..at].chars().rev().find_map(way);
            let after = text[at..].chars().find_map(way);
            before.filter(|way| Some(*way) == after).unwrap_or(base)
        });
        match runs.last_mut() {
            Some((way, run)) if *way == rtl => run.push(at),
            _ => runs.push((rtl, vec![at])),
        }
    }
    if base {
        runs.reverse();
    }
    let runs = runs.into_iter().map(|(rtl, mut run)| {
        if rtl {
            run.reverse();
        }
        run
    });
    runs.flatten().collect()
}

/// A text with these words marked.
#[derive(Clone)]
struct Page {
    text: &'static str,
    words: &'static str,
    /// So many letters wide.
    width: f32,
    /// At the right edge, as the window in Hebrew has it.
    right: bool,
    /// Without our code, to compare.
    library: bool,
    place: Place,
    /// The keyboard is on the words.
    focus: Option<FocusHandle>,
}

/// What the text stands in.
#[derive(Clone, Copy, PartialEq)]
enum Place {
    Sentence,
    /// A row of Processes: a name that does not fit ends with "…".
    Processes,
    /// An entry of Ctrl+K: a name that does not fit is cut at the edge.
    Palette,
}

impl Page {
    fn text(&self) -> (AnyElement, TextLayout, Range<usize>) {
        let from = self.text.find(self.words).unwrap();
        let range = from..from + self.words.len();
        let line = UnderlineStyle {
            thickness: px(1.),
            color: Some(black()),
            wavy: false,
        };
        let mark = HighlightStyle {
            underline: Some(line),
            ..HighlightStyle::default()
        };
        let marks = vec![(range.clone(), mark)];
        // Only the words of a sentence can be clicked.
        let click = self.place == Place::Sentence;
        let clicked = |text| InteractiveText::new("words", text);
        if self.library {
            let text = StyledText::new(self.text).with_highlights(marks);
            let layout = text.layout().clone();
            let text = if click {
                clicked(text).into_any_element()
            } else {
                text.into_any_element()
            };
            (text, layout, range)
        } else {
            let text = marked(self.text, marks);
            let layout = text.layout().clone();
            let text = if click {
                text.interactive(clicked)
            } else {
                text.into_any_element()
            };
            (text, layout, range)
        }
    }
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (text, layout, range) = self.text();
        let palette = Tokens::get().now(false);
        let stop = self.focus.as_ref().map(|focus| {
            stops::word(
                0,
                focus,
                layout,
                range,
                String::new(),
                &palette,
                |_, _, _| {},
            )
        });
        let place = div()
            .ml(px(LEFT))
            .w(px(EM * self.width))
            .text_size(px(10.))
            .line_height(px(LINE));
        let place = if self.right {
            place.text_right()
        } else {
            place
        };
        let row = component::h_flex().debug_selector(|| "row".into());
        let name = div().debug_selector(|| "name".into());
        let after = || {
            div()
                .debug_selector(|| "after".into())
                .child("AB")
                .into_any_element()
        };
        // As `pages.rs` and `palette.rs` build them.
        let inside = match self.place {
            Place::Sentence => div().relative().child(text).children(stop),
            Place::Processes => row
                .gap(px(EM))
                .min_w_0()
                .child(name.truncate().child(text))
                .child(after()),
            Place::Palette => row
                .gap(px(EM))
                .child(
                    name.flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(text),
                )
                .child(after()),
        };
        div().size_full().child(place.child(inside))
    }
}

/// The row, and from which letter to which, counted from the left.
type At = (i32, i32, i32);

struct Drawn {
    lines: Vec<At>,
    frames: Vec<At>,
    /// The row, the name in it and what stands after it.
    places: Vec<Option<Bounds<Pixels>>>,
    /// What a screen reader was given.
    heard: Vec<String>,
}

fn drawn(mut page: Page, keyboard: bool) -> Drawn {
    let system = Arc::new(BothWays(NoopTextSystem::new()));
    let mut cx = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, system);
    let way = if page.right {
        LayoutDirection::Rtl
    } else {
        LayoutDirection::Ltr
    };
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::direction::set(way, cx);
    });
    let (_, window) = cx.add_window_view(|window, cx| {
        if keyboard {
            let focus = cx.focus_handle();
            window.focus(&focus, cx);
            page.focus = Some(focus);
        }
        page
    });
    reader::in_front(window);
    window.simulate_keystrokes("a");
    draw(window);
    let (mut lines, mut frames) = window.update(|window, _| {
        let scale = window.scale_factor();
        // `around`: how far a frame stands from its letters.
        let at = |bounds: Bounds<ScaledPixels>, around: f32| {
            let bounds = bounds.map(|side| side.0 / scale);
            let letter = |x: f32| ((x - LEFT) / EM).round() as i32;
            let row = (bounds.origin.y / LINE).floor() as i32;
            let (left, right) = (bounds.left() + around, bounds.right() - around);
            (row, letter(left), letter(right))
        };
        let lines = window.painted_underlines().into_iter();
        let lines: Vec<_> = lines.map(|line| at(line.bounds, 0.)).collect();
        let frames = window.painted_quads().into_iter();
        let frames = frames.filter(|quad| quad.border_widths.top.0 > 0.);
        let frames: Vec<_> = frames.map(|quad| at(quad.bounds, 3.)).collect();
        (lines, frames)
    });
    lines.sort_unstable();
    frames.sort_unstable();
    // The library paints each side of a frame for itself.
    frames.dedup();
    let places = ["row", "name", "after"].map(|part| window.debug_bounds(part));
    let mut heard: Vec<_> = reader::nodes(window)
        .iter()
        .map(|node| node.to_string())
        .collect();
    heard.sort_unstable();
    cx.quit();
    Drawn {
        lines,
        frames,
        places: places.to_vec(),
        heard,
    }
}

fn page(text: &'static str, words: &'static str, width: f32, right: bool) -> Page {
    Page {
        text,
        words,
        width,
        right,
        library: false,
        place: Place::Sentence,
        focus: None,
    }
}

/// The lines under words in Hebrew, after a look that the frame of the keyboard is around the same
/// letters.
fn hebrew(text: &'static str, words: &'static str, width: f32) -> Vec<At> {
    let drawn = drawn(page(text, words, width, true), true);
    assert_eq!(drawn.frames, drawn.lines, "{words} in {text}");
    drawn.lines
}

#[test]
fn in_hebrew_the_line_stands_under_its_words() {
    // On the screen: חז והד גבא
    assert_eq!(hebrew("אבג דהו זח", "דהו", 10.), [(0, 3, 6)]);
    assert_eq!(hebrew("אבג דהו זח", "אבג", 10.), [(0, 7, 10)]);
    assert_eq!(hebrew("אבג דהו זח", "זח", 10.), [(0, 0, 2)]);
    // In a wider place the text stands at the right.
    assert_eq!(hebrew("אבג דהו זח", "זח", 15.), [(0, 5, 7)]);
}

#[test]
fn a_name_or_a_number_inside_hebrew_has_its_line_too() {
    // On the screen: הד AB 12 גבא
    assert_eq!(hebrew("אבג AB 12 דה", "AB 12", 12.), [(0, 3, 8)]);
    assert_eq!(hebrew("אבג AB 12 דה", "12", 12.), [(0, 6, 8)]);
    assert_eq!(hebrew("אבג AB 12 דה", "דה", 12.), [(0, 0, 2)]);
    // Words that follow each other and stand apart have two lines.
    assert_eq!(hebrew("אבג AB 12 דה", "ג AB", 12.), [(0, 3, 5), (0, 8, 10)]);
    // On the screen: חז 12 והד גבא
    assert_eq!(hebrew("אבג דהו 12 זח", "דהו 12", 13.), [(0, 3, 9)]);
}

#[test]
fn in_hebrew_the_line_goes_on_in_the_next_row() {
    // On the screen: "והד גבא", and below it "חז" at the right.
    assert_eq!(hebrew("אבג דהו זח", "דהו זח", 7.), [(0, 0, 3), (1, 5, 7)]);
}

#[test]
fn a_hebrew_name_in_an_english_sentence_has_its_line() {
    // On the screen: AB גבא CD
    let lines = |words| drawn(page("AB אבג CD", words, 12., false), false).lines;
    assert_eq!(lines("אבג"), [(0, 3, 6)]);
    assert_eq!(lines("CD"), [(0, 7, 9)]);
}

#[test]
fn in_english_the_library_draws_the_lines_as_before() {
    let ours = page("one two three", "two three", 8., false);
    let library = Page {
        library: true,
        ..ours.clone()
    };
    let ours = drawn(ours, true);
    assert_eq!(ours.lines, [(0, 4, 8), (1, 0, 5)]);
    assert_eq!(ours.frames, ours.lines);
    assert_eq!(ours.lines, drawn(library, false).lines);
}

#[test]
fn a_long_hebrew_name_is_cut_as_before_and_keeps_its_row() {
    // 20 letters in a row for 12, and two more after the name.
    const NAME: &str = "אבגדהוזחטיאבגדהוזחטי";
    for place in [Place::Processes, Place::Palette] {
        for right in [true, false] {
            let of = |words, library| {
                let page = page(NAME, words, 12., right);
                let page = Page {
                    library,
                    place,
                    ..page
                };
                drawn(page, false)
            };
            let ours = of("אבג", false);
            assert!(ours.places.iter().all(Option::is_some));
            assert_eq!(ours.places, of("אבג", true).places);
            let row = ours.places[0].unwrap();
            assert_eq!(row.size, size(px(EM * 12.), px(LINE)));
            if place == Place::Processes {
                // 9 letters have room; the library keeps 7, and "…" stands at their left.
                assert_eq!(ours.lines.len(), 1, "{:?}", ours.lines);
                let (row, from, to) = ours.lines[0];
                assert_eq!((row, to - from), (0, 3));
                // The end is cut away, and its line with it. "…" has none.
                assert_eq!(of("זחטיאבגדהוזחטי", false).lines.len(), 1);
                assert!(of("חטיאבגדהוזחטי", false).lines.is_empty());
            }
        }
    }
}

#[test]
fn a_screen_reader_hears_marked_hebrew_once_and_as_before() {
    const TEXT: &str = "אבג דהו זח";
    for place in [Place::Sentence, Place::Processes, Place::Palette] {
        let of = |library| {
            let page = page(TEXT, "דהו", 14., true);
            let page = Page {
                library,
                place,
                ..page
            };
            drawn(page, true).heard
        };
        let ours = of(false);
        assert_eq!(ours, of(true));
        if place == Place::Sentence {
            let whole = ours.iter().filter(|node| node.contains(TEXT));
            assert_eq!(whole.count(), 1, "{ours:?}");
        }
    }
}

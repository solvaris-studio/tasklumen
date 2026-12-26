//! The lines under words, in a text system that puts letters where Windows does: Hebrew from right to
//! left, and names in Latin letters and numbers inside it from left to right.

use super::super::marked::marked;
use gpui_kit::{
    Bounds, Context, DevicePixels, Font, FontId, FontMetrics, FontRun, GlyphId, HighlightStyle,
    IntoElement, LineLayout, NoopTextSystem, ParentElement as _, Pixels, PlatformTextSystem,
    Render, RenderGlyphParams, Result, ShapedGlyph, ShapedGlyphs, Size, Styled as _, StyledText,
    TestAppContext, TestDispatcher, TextRenderingMode, UnderlineStyle, Window, black, div, point,
    px,
};
use std::{borrow::Cow, sync::Arc};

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

/// A text with these words marked, as wide as this many letters.
struct Page {
    text: &'static str,
    words: &'static str,
    width: f32,
    /// At the right edge, as the window in Hebrew has it.
    right: bool,
    /// Without our code, to compare.
    library: bool,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let from = self.text.find(self.words).unwrap();
        let line = UnderlineStyle {
            thickness: px(1.),
            color: Some(black()),
            wavy: false,
        };
        let mark = HighlightStyle {
            underline: Some(line),
            ..HighlightStyle::default()
        };
        let marks = vec![(from..from + self.words.len(), mark)];
        let text = if self.library {
            StyledText::new(self.text)
                .with_highlights(marks)
                .into_any_element()
        } else {
            marked(self.text, marks).into_any_element()
        };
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
        div().size_full().child(place.child(text))
    }
}

/// The lines under the words: the row, and from which letter to which, counted from the left.
fn lines(page: Page) -> Vec<(i32, i32, i32)> {
    let system = Arc::new(BothWays(NoopTextSystem::new()));
    let mut cx = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, system);
    let (_, window) = cx.add_window_view(|_, _| page);
    window.run_until_parked();
    let mut found = window.update(|window, _| {
        let scale = window.scale_factor();
        let lines = window.painted_underlines().into_iter();
        let lines = lines.map(|line| {
            let at = line.bounds.map(|side| side.0 / scale);
            let letter = |x: f32| ((x - LEFT) / EM).round() as i32;
            let row = (at.origin.y / LINE).floor() as i32;
            (row, letter(at.left()), letter(at.right()))
        });
        lines.collect::<Vec<_>>()
    });
    found.sort_unstable();
    cx.quit();
    found
}

fn hebrew(text: &'static str, words: &'static str, width: f32) -> Vec<(i32, i32, i32)> {
    lines(Page {
        text,
        words,
        width,
        right: true,
        library: false,
    })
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
}

#[test]
fn in_hebrew_the_line_goes_on_in_the_next_row() {
    // On the screen: " והד גבא" with the space over the edge, and below it "חז" at the right.
    assert_eq!(hebrew("אבג דהו זח", "דהו זח", 7.), [(0, -1, 3), (1, 5, 7)]);
}

#[test]
fn a_hebrew_name_in_an_english_sentence_has_its_line() {
    let page = |words| Page {
        text: "AB אבג CD",
        words,
        width: 12.,
        right: false,
        library: false,
    };
    // On the screen: AB גבא CD
    assert_eq!(lines(page("אבג")), [(0, 3, 6)]);
    assert_eq!(lines(page("CD")), [(0, 7, 9)]);
}

#[test]
fn in_english_the_library_draws_the_lines_as_before() {
    let page = |library| Page {
        text: "one two three",
        words: "two three",
        width: 8.,
        right: false,
        library,
    };
    let ours = lines(page(false));
    assert_eq!(ours, [(0, 4, 8), (1, 0, 5)]);
    assert_eq!(ours, lines(page(true)));
}

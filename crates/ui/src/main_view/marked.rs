//! Words of a text that stand out, with a line under them (`system.md` 7).
//!
//! The library takes the marks of a text in the order of its letters while it goes over the line from
//! left to right. In Hebrew the last letter comes first there, so it drops the lines or draws them under
//! other words. A text with such letters gets its lines from here, where the letters stand; the library
//! draws all others, as before.

use gpui_kit::{
    AnyElement, Bounds, HighlightStyle, InteractiveText, IntoElement, ParentElement as _, Pixels,
    SharedString, Styled as _, StyledText, TextAlign, TextLayout, UnderlineStyle, Window,
    WrapBoundary, WrappedLineLayout, canvas, div, point, px, underline_y_offset,
};
use std::ops::Range;

type Line = (Range<usize>, UnderlineStyle);

pub(super) struct Marked {
    text: SharedString,
    words: StyledText,
    /// The lines that the library would not draw where they belong.
    lines: Vec<Line>,
}

/// A text in which these ranges look different.
pub(super) fn marked(
    text: impl Into<String>,
    mut marks: Vec<(Range<usize>, HighlightStyle)>,
) -> Marked {
    let text = SharedString::from(text.into());
    let mut lines = Vec::new();
    if has_rtl(&text) {
        for (range, style) in &mut marks {
            lines.extend(style.underline.take().map(|line| (range.clone(), line)));
        }
    }
    Marked {
        words: StyledText::new(text.clone()).with_highlights(marks),
        text,
        lines,
    }
}

impl Marked {
    pub(super) fn layout(&self) -> &TextLayout {
        self.words.layout()
    }

    /// The same text with words that can be clicked.
    pub(super) fn interactive(
        self,
        make: impl FnOnce(StyledText) -> InteractiveText,
    ) -> AnyElement {
        let layout = self.layout().clone();
        with_lines(make(self.words), self.text, layout, self.lines)
    }
}

impl IntoElement for Marked {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let layout = self.layout().clone();
        with_lines(self.words, self.text, layout, self.lines)
    }
}

fn with_lines(
    words: impl IntoElement,
    text: SharedString,
    layout: TextLayout,
    lines: Vec<Line>,
) -> AnyElement {
    if lines.is_empty() {
        return words.into_any_element();
    }
    let lines = canvas(
        |_, _, _| {},
        move |_, (), window, _| paint(&text, &layout, &lines, window),
    );
    div()
        .child(words)
        .child(lines.absolute().size_0())
        .into_any_element()
}

/// Whether the library may go over the letters in another order than they are written: a letter or a
/// mark from right to left is among them.
pub(super) fn has_rtl(text: &str) -> bool {
    text.chars().any(|letter| {
        matches!(
            letter,
            '\u{0590}'..='\u{08FF}'
                | '\u{200F}'
                | '\u{202B}'
                | '\u{202E}'
                | '\u{2067}'
                | '\u{FB1D}'..='\u{FDFF}'
                | '\u{FE70}'..='\u{FEFF}'
                | '\u{10800}'..='\u{10FFF}'
                | '\u{1E800}'..='\u{1EFFF}'
        )
    })
}

fn paint(text: &str, layout: &TextLayout, lines: &[Line], window: &mut Window) {
    // Of a name that does not fit the end is cut away, and "…" stands for it.
    let shown = layout.text();
    let same = text.char_indices().zip(shown.chars());
    let cut = same.into_iter().find(|((_, whole), shown)| whole != shown);
    let cut = cut.map_or(text.len(), |((at, _), _)| at);
    let align = window.text_style().text_align;
    for (range, style) in lines {
        for stretch in stretches(layout, align, &(range.start..range.end.min(cut))) {
            let from = point(stretch.place.left(), stretch.place.top() + stretch.below);
            window.paint_underline(from, stretch.place.size.width, style);
        }
    }
}

/// Letters of a range that stand next to each other in one row.
pub(super) struct Stretch {
    /// As high as the row.
    pub(super) place: Bounds<Pixels>,
    /// How far below the top of the row a line belongs.
    below: Pixels,
}

/// Where the letters of this range stand, without what hangs over the edge of the text.
pub(super) fn stretches(
    layout: &TextLayout,
    align: TextAlign,
    range: &Range<usize>,
) -> Vec<Stretch> {
    let (bounds, height) = (layout.bounds(), layout.line_height());
    let (mut top, mut begins) = (bounds.top(), 0);
    let mut found = Vec::new();
    for line in layout.line_layouts() {
        let shaped = &line.unwrapped_layout;
        let below = underline_y_offset(height, shaped.ascent, shaped.descent);
        for row in rows(&line) {
            let left = match align {
                TextAlign::Left => bounds.left(),
                TextAlign::Center => bounds.left() + (bounds.size.width - row.width) / 2.,
                TextAlign::Right => bounds.right() - row.width,
            };
            for (from, to) in row.stretches(begins, range) {
                let from = (left + from).max(bounds.left());
                let to = (left + to).min(bounds.right());
                if to > from {
                    found.push(Stretch {
                        place: Bounds::from_corners(point(from, top), point(to, top + height)),
                        below,
                    });
                }
            }
            top += height;
        }
        // The line break between two lines is a letter too.
        begins += line.len() + 1;
    }
    found
}

/// One line on the screen.
struct Row {
    /// The byte that each letter begins at, with its left and its right edge, from left to right.
    letters: Vec<(usize, Pixels, Pixels)>,
    width: Pixels,
}

impl Row {
    /// From where to where these bytes stand. In a line with Hebrew and a name in Latin letters, words
    /// that follow each other can stand apart.
    fn stretches(&self, begins: usize, range: &Range<usize>) -> Vec<(Pixels, Pixels)> {
        let mut found: Vec<(Pixels, Pixels)> = Vec::new();
        for (at, left, right) in &self.letters {
            if right <= left || !range.contains(&(begins + at)) {
                continue;
            }
            match found.last_mut() {
                Some(last) if last.1 == *left => last.1 = *right,
                _ => found.push((*left, *right)),
            }
        }
        found
    }
}

/// The library lays the rows of a wrapped line behind each other, each in the order of the screen.
fn rows(line: &WrappedLineLayout) -> Vec<Row> {
    let shaped = &line.unwrapped_layout;
    let mut rows = vec![Vec::new()];
    for (run_ix, run) in shaped.runs.iter().enumerate() {
        for (glyph_ix, glyph) in run.glyphs.iter().enumerate() {
            if line
                .wrap_boundaries
                .contains(&WrapBoundary { run_ix, glyph_ix })
            {
                rows.push(Vec::new());
            }
            if let Some(row) = rows.last_mut() {
                row.push((glyph.index, glyph.position.x));
            }
        }
    }
    for row in &mut rows {
        row.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    }
    let first = |row: &Vec<(usize, Pixels)>| row.first().map(|letter| letter.1);
    let ends: Vec<_> = (1..=rows.len())
        .map(|next| rows.get(next).and_then(first).unwrap_or(shaped.width))
        .collect();
    let rows = rows.iter().zip(ends).map(|(row, end)| {
        let start = first(row).unwrap_or(px(0.));
        let rights = row.iter().skip(1).map(|letter| letter.1).chain([end]);
        let letters = row.iter().zip(rights);
        Row {
            letters: letters
                .map(|((at, left), right)| (*at, *left - start, right - start))
                .collect(),
            width: end - start,
        }
    });
    rows.collect()
}

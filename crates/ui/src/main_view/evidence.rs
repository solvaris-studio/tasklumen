//! What was measured: the table that opens from the line "how sure" on Now (`system.md` 7.4).

use super::{MainView, now_page::text, shapes::Drawn as _, stops::Stop as _, title_bar::measure};
use crate::direction::{Sides as _, h_flex};
use crate::{
    now,
    theme::{Palette, Tokens, TypeRole},
};
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement, MouseDownEvent, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, canvas,
    component::{Icon, IconName, v_flex},
    deferred, div,
    prelude::FluentBuilder as _,
    px,
};
use tasklumen_i18n::{Row, Texts};

/// The chevron after the words, with its distance.
pub(super) const CHEVRON: f32 = 20.;
const ROW: f32 = 28.;
/// Between two columns, and where there is little room.
const GAP: f32 = 24.;
const TIGHT: f32 = 12.;
/// Inside the frame: above, at the sides and below.
const PAD: (f32, f32, f32) = (12., 16., 10.);
/// Between the block of words and the table, and to the edge of the window.
const BESIDE: f32 = 12.;
const EDGE: f32 = 16.;
/// A shorter name than this says nothing.
const NAME: f32 = 96.;

/// Where the table can stand, measured from the place where the words of the page begin.
#[derive(Clone, Copy, Debug)]
pub(super) struct Space {
    /// The width of the block of words, and the end of the window.
    pub(super) block: f32,
    pub(super) end: f32,
    /// From the line to the lower edge of the window, and from the end of the block.
    pub(super) under_line: f32,
    pub(super) under_block: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Place {
    /// Beside the block, so far from its start. The title stands at the height of the line.
    Beside(f32),
    /// Under the block, where there is no room beside it.
    Below,
}

#[derive(Clone, Debug)]
pub(super) struct Table {
    heads: [String; 4],
    rows: Vec<[String; 4]>,
    /// A column in which nothing stands has none.
    widths: [f32; 4],
    gap: f32,
    /// Whether there was no room for the longest name.
    cuts_names: bool,
    pub(super) place: Place,
}

impl Table {
    /// The table so that it covers neither the sentence nor a word of the block.
    pub(super) fn of(rows: Vec<Row>, texts: &Texts, space: Space, window: &Window) -> Self {
        let tokens = Tokens::get();
        let (body, small, value) = (
            tokens.role("body"),
            tokens.role("small"),
            tokens.role("value"),
        );
        let strong = TypeRole {
            weight: value.strong,
            ..value
        };
        let heads = texts.evidence_heads();
        let mut rows: Vec<_> = rows.into_iter().map(Row::cells).collect();
        let mut widths = [0.; 4];
        for (column, width) in widths.iter_mut().enumerate() {
            let role = [body, strong, value, value][column];
            let cells = rows.iter().map(|row| &row[column]);
            let widest = cells
                .filter(|cell| !cell.is_empty())
                .map(|cell| measure(window, cell, role))
                .reduce(f32::max);
            if let Some(widest) = widest {
                *width = widest.max(measure(window, &heads[column], small)).ceil();
            }
        }
        let [name, numbers @ ..] = &mut widths;
        let (place, gap, room) = place(space, *name, *numbers);
        for width in numbers.iter_mut().filter(|width| **width > 0.) {
            *width += gap;
        }
        let cuts_names = room < *name;
        *name = room;
        let room = match place {
            Place::Beside(_) => space.under_line,
            Place::Below => space.under_block,
        };
        rows.truncate(fitting(room, body, small));
        Self {
            heads,
            rows,
            widths,
            gap,
            cuts_names,
            place,
        }
    }
}

/// The frame with its distances, from side to side.
const AROUND: f32 = 2. * (PAD.1 + 1.);

/// Where a table with these columns stands, the distance between them, and the width of the names.
///
/// Beside the line it is seen together with it. So the columns move closer and long names are cut
/// before it leaves that place.
fn place(space: Space, names: f32, numbers: [f32; 3]) -> (Place, f32, f32) {
    let last = space.end - EDGE;
    // What is left for the names.
    let left = |start: f32, gap: f32| {
        let numbers = numbers.iter().filter(|width| **width > 0.);
        last - start - AROUND - numbers.map(|width| width + gap).sum::<f32>()
    };
    for gap in [GAP, TIGHT] {
        let spare = left(space.block, gap) - names;
        if spare >= 0. {
            return (Place::Beside(space.block + spare.min(BESIDE)), gap, names);
        }
    }
    let beside = left(space.block, TIGHT);
    if beside >= NAME {
        return (Place::Beside(space.block), TIGHT, beside);
    }
    (Place::Below, GAP, names.min(left(0., GAP)).max(NAME))
}

/// How many rows fit into this height. The readings come first, and then the apps by size.
fn fitting(room: f32, body: TypeRole, small: TypeRole) -> usize {
    let head = f32::from(body.line) + 6. + f32::from(small.line) + 4.;
    let rows = (room - EDGE - 2. - PAD.0 - PAD.2 - head) / (ROW + 1.);
    rows.max(1.) as usize
}

/// The line "how sure", or the one that stands in its place.
pub(super) struct Line {
    pub(super) words: String,
    pub(super) strong: bool,
    /// Whether there is something to show.
    pub(super) opens: bool,
    pub(super) is_open: bool,
    /// The table, if it stands beside this line.
    pub(super) table: Option<Table>,
}

impl MainView {
    pub(super) fn measured_line(
        &self,
        line: Line,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let body = Tokens::get().role("body");
        let words = text(body)
            .text_color(if line.strong {
                palette.ink
            } else {
                palette.ink_3
            })
            .when(line.strong, |words| words.font_weight(body.strong));
        if !line.opens {
            return words.child(line.words).into_any_element();
        }
        let bounds = self.sure_bounds.clone();
        let chevron = if line.is_open {
            IconName::ChevronUp
        } else {
            IconName::ChevronDown
        };
        let words = words
            .id("now-sure")
            .debug_selector(|| "now-sure".to_owned())
            .relative()
            .min_w_0()
            .max_w_full()
            .flex()
            .reading()
            .items_end()
            .gap(px(4.))
            .cursor_pointer()
            .hover(|style| style.text_color(palette.pointed_ink()))
            .stop(palette)
            .on_click(cx.listener(|this, _, _, cx| this.turn_evidence(cx)))
            .child(
                canvas(move |at, _, _| bounds.set(Some(at)), |_, _, _, _| {})
                    .absolute()
                    .size_full(),
            )
            .child(div().min_w_0().child(line.words))
            .child(
                Icon::new(chevron)
                    .flex_none()
                    .size(px(16.))
                    .mb(px((f32::from(body.line) - 16.) / 2.)),
            );
        let beside = line.table.and_then(|table| match table.place {
            Place::Beside(at) => Some((at, table)),
            Place::Below => None,
        });
        h_flex()
            .relative()
            .w_full()
            .items_start()
            .child(words)
            .children(beside.map(|(left, table)| {
                deferred(
                    self.table_of_evidence(table, palette, cx)
                        .absolute()
                        .inset_s(px(left))
                        // Its title stands beside the words.
                        .top(px(-PAD.0 - 1.)),
                )
                .with_priority(1)
            }))
            .into_any_element()
    }

    /// The same under the block of words.
    pub(super) fn evidence_below(
        &self,
        table: Table,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let table = self.table_of_evidence(table, palette, cx);
        // Nothing has a height here, so the rest of the page stays where it is.
        let place = div().relative().w_full().h(px(0.));
        place
            .child(deferred(table.absolute().inset_s(px(0.)).top(px(8.))).with_priority(1))
            .into_any_element()
    }

    fn table_of_evidence(
        &self,
        table: Table,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> gpui_kit::Stateful<gpui_kit::Div> {
        let tokens = Tokens::get();
        let (body, small, value) = (
            tokens.role("body"),
            tokens.role("small"),
            tokens.role("value"),
        );
        let widths = table.widths;
        let (gap, cuts_names) = (table.gap, table.cuts_names);
        let cell = |column: usize, role: TypeRole, words: String| {
            // Only a name may be cut, and only without room: the library cuts by the sum of the
            // letters, which can be a little more than the words take.
            text(role)
                .flex_none()
                .w(px(widths[column]))
                .whitespace_nowrap()
                .when(column == 0 && cuts_names, |cell| cell.truncate())
                .when(column > 0, |cell| cell.ps(px(gap)).text_right())
                .child(words)
        };
        let columns = |cells: [String; 4]| {
            let cells = cells.into_iter().enumerate();
            cells.filter(move |(column, _)| widths[*column] > 0.)
        };
        let heads = columns(table.heads).map(|(column, head)| cell(column, small, head));
        let heads = h_flex()
            .mt(px(6.))
            .mb(px(4.))
            .text_color(palette.ink_2)
            .children(heads);
        let rows = table.rows.into_iter().map(|row| {
            h_flex()
                .h(px(ROW + 1.))
                .border_t_1()
                .border_color(palette.rule)
                .children(columns(row).map(|(column, words)| match column {
                    0 => cell(column, body, words),
                    1 => cell(column, value, words).font_weight(value.strong),
                    _ => cell(column, value, words),
                }))
        });
        let title = self.texts.text("evidence-title", &[]).unwrap_or_default();
        let line = self.sure_bounds.clone();
        v_flex()
            .id("now-evidence")
            .debug_selector(|| "now-evidence".to_owned())
            .occlude()
            .on_mouse_down_out(cx.listener(move |this, press: &MouseDownEvent, _, cx| {
                // A click on the line closes it too, and would open it again.
                if !line
                    .get()
                    .is_some_and(|line| line.contains(&press.position))
                {
                    this.close_evidence(cx);
                }
            }))
            // Without a width of its own the title would break after every letter.
            .w(px(widths.iter().sum::<f32>() + AROUND))
            .pt(px(PAD.0))
            .px(px(PAD.1))
            .pb(px(PAD.2))
            .rounded(px(8.))
            .bg(palette.raise)
            .border_1()
            .border_color(palette.rule_strong)
            .above_page(palette)
            .text_color(palette.ink)
            .child(
                text(body)
                    .font_weight(body.strong)
                    .whitespace_nowrap()
                    .child(title),
            )
            .child(heads)
            .children(rows)
    }

    /// The click on the line.
    fn turn_evidence(&mut self, cx: &mut Context<Self>) {
        if !self.close_evidence(cx) {
            let verdict = now::verdict(self.latest().as_deref());
            self.evidence = now::measured(&verdict).map(|finding| finding.rule);
            cx.notify();
        }
    }

    pub(super) fn close_evidence(&mut self, cx: &mut Context<Self>) -> bool {
        let was_open = self.evidence.take().is_some();
        if was_open {
            cx.notify();
        }
        was_open
    }

    /// The table belongs to what the sentence is about. It does not open by itself when the same
    /// comes back later.
    pub(super) fn keep_evidence(&mut self) {
        if self.evidence.is_some() {
            let verdict = now::verdict(self.latest().as_deref());
            let rule = now::measured(&verdict).map(|finding| finding.rule);
            self.evidence = self.evidence.filter(|open| Some(*open) == rule);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDE: Space = Space {
        block: 420.,
        end: 900.,
        under_line: 400.,
        under_block: 200.,
    };

    /// 34 around it, and three columns of 40 with their distances: 192, or 156 if it is tight.
    const NUMBERS: [f32; 3] = [40.; 3];

    #[test]
    fn the_table_stands_beside_the_words_if_it_can() {
        let at = |names| place(WIDE, names, NUMBERS);
        assert_eq!(at(100.), (Place::Beside(432.), 24., 100.));
        // Back from the edge, up to the words.
        assert_eq!(at(230.), (Place::Beside(428.), 24., 230.));
        assert_eq!(at(238.), (Place::Beside(420.), 24., 238.));
        // Then the columns move closer, and then the names get shorter.
        assert_eq!(at(239.), (Place::Beside(432.), 12., 239.));
        assert_eq!(at(274.), (Place::Beside(420.), 12., 274.));
        assert_eq!(at(400.), (Place::Beside(420.), 12., 274.));
        // A column in which nothing stands takes no room.
        let one = place(WIDE, 238., [40., 0., 0.]);
        assert_eq!(one, (Place::Beside(432.), 24., 238.));
    }

    #[test]
    fn without_room_it_stands_under_them() {
        let end = |end| Space { end, ..WIDE };
        // 96 is the least for a name.
        let at = |space| place(space, 200., NUMBERS);
        assert_eq!(at(end(722.)), (Place::Beside(420.), 12., 96.));
        assert_eq!(at(end(721.)), (Place::Below, 24., 200.));
        assert_eq!(at(end(400.)), (Place::Below, 24., 158.));
    }

    #[test]
    fn at_least_one_row_is_there() {
        let tokens = Tokens::get();
        let (body, small) = (tokens.role("body"), tokens.role("small"));
        assert_eq!(fitting(0., body, small), 1);
        let many = fitting(400., body, small);
        assert!((8..13).contains(&many), "{many}");
        assert_eq!(fitting(400. + ROW + 1., body, small), many + 1);
    }
}

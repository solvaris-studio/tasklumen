//! A sentence with the marks that the layout needs (`texts/en-verdicts.ftl`, at the top).

/// Stands for `<` in a value, so that a name cannot open a mark.
const LESS: char = '\u{E000}';
/// Around the name of an app.
const APP_BEGIN: char = '\u{E001}';
const APP_END: char = '\u{E002}';
/// Around a value in a language from right to left (`crate::Texts::fluent`).
const VALUE_BEGIN: char = '\u{E003}';
const VALUE_END: char = '\u{E004}';
/// The left-to-right mark, which takes the place of the marks around a value.
const LTR_MARK: char = '\u{200E}';
/// Joins a number to its unit, which a line never parts (`system.md` 7.2): a space that does not
/// break, as wide as any other.
const JOIN: char = '\u{A0}';

/// A value, ready to stand in a sentence: no mark begins or ends in it.
pub(crate) fn value(text: &str) -> String {
    text.replace([LESS, APP_BEGIN, APP_END, VALUE_BEGIN, VALUE_END], "")
        .replace('<', &LESS.to_string())
}

/// The name of an app, ready to stand in a sentence.
pub(crate) fn app(name: &str) -> String {
    format!("{APP_BEGIN}{}{APP_END}", value(name))
}

/// A sentence in paragraphs. The line breaks at the start of every paragraph but the first, so
/// that the phrase with the subject always begins a line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sentence {
    pub paragraphs: Vec<Vec<Span>>,
}

/// Text with the same marks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    /// The subject: it carries the lit line.
    pub lit: bool,
    /// The word for a resource: its page in Performance opens with a click.
    pub res: bool,
    /// The name of an app: weight 600, and it can be clicked.
    pub app: bool,
    /// A number that a title stresses: weight 600, nothing else.
    pub strong: bool,
}

impl Sentence {
    pub(crate) fn parse(text: &str) -> Self {
        let mut sentence = Self {
            paragraphs: vec![Vec::new()],
        };
        let mut marks = Span::default();
        let mut rest = text;
        while let Some(found) = rest.chars().next() {
            let tags = [
                ("<lit>", Tag::Lit(true)),
                ("</lit>", Tag::Lit(false)),
                ("<res>", Tag::Res(true)),
                ("</res>", Tag::Res(false)),
                ("<br/>", Tag::Break),
                ("<b>", Tag::Strong(true)),
                ("</b>", Tag::Strong(false)),
            ];
            if let Some((tag, what)) = tags.iter().find(|(tag, _)| rest.starts_with(tag)) {
                rest = &rest[tag.len()..];
                match what {
                    Tag::Lit(on) => marks.lit = *on,
                    Tag::Res(on) => marks.res = *on,
                    Tag::Break => sentence.paragraphs.push(Vec::new()),
                    Tag::Strong(on) => marks.strong = *on,
                }
                continue;
            }
            rest = &rest[found.len_utf8()..];
            match found {
                APP_BEGIN => marks.app = true,
                APP_END => marks.app = false,
                LESS => sentence.push('<', &marks),
                VALUE_BEGIN | VALUE_END => sentence.push(LTR_MARK, &marks),
                other => sentence.push(other, &marks),
            }
        }
        sentence.paragraphs.retain(|spans| !spans.is_empty());
        for span in sentence.paragraphs.iter_mut().flatten() {
            span.text = with_units_joined(&span.text);
        }
        sentence
    }

    fn push(&mut self, letter: char, marks: &Span) {
        let Some(spans) = self.paragraphs.last_mut() else {
            return;
        };
        match spans.last_mut() {
            Some(last)
                if last.lit == marks.lit
                    && last.res == marks.res
                    && last.app == marks.app
                    && last.strong == marks.strong =>
            {
                last.text.push(letter);
            }
            _ => spans.push(Span {
                text: letter.to_string(),
                ..marks.clone()
            }),
        }
    }

    /// The mark of direction at the start of every paragraph.
    pub(crate) fn begin_paragraphs_with(&mut self, mark: char) {
        for spans in &mut self.paragraphs {
            if let Some(first) = spans.first_mut() {
                first.text.insert(0, mark);
            }
        }
    }

    /// Without the marks of the layout, for a tooltip or the screen reader. The marks of direction
    /// stay: [`crate::unmarked`] takes them away for the clipboard. A space joins the paragraphs,
    /// but none where Chinese or Japanese meets them, which have no spaces between sentences.
    pub fn plain(&self) -> String {
        let mut plain = String::new();
        for part in self.parts() {
            let wide = plain.chars().next_back().is_some_and(is_wide)
                || part.chars().next().is_some_and(is_wide);
            if !plain.is_empty() && !wide {
                plain.push(' ');
            }
            plain.push_str(&part);
        }
        plain
    }

    /// The same, one text for each paragraph.
    pub fn parts(&self) -> Vec<String> {
        let paragraphs = self.paragraphs.iter();
        paragraphs
            .map(|spans| {
                let text: String = spans.iter().map(|span| span.text.as_str()).collect();
                with_units_apart(&text)
            })
            .collect()
    }

    /// The text of the subject. A headline has exactly one.
    pub fn lit(&self) -> String {
        let lit: String = self
            .paragraphs
            .iter()
            .flatten()
            .filter(|span| span.lit)
            .map(|span| span.text.as_str())
            .collect();
        with_units_apart(&lit)
    }
}

/// The text with a number and the unit or word after it joined: "16.0 GB", "3 apps". Only for
/// the screen; [`Sentence::plain`] gives the space back. A space before "%" that does not break is
/// part of the language and stays everywhere.
fn with_units_joined(text: &str) -> String {
    between_number_and_word(text, ' ', JOIN)
}

fn with_units_apart(text: &str) -> String {
    between_number_and_word(text, JOIN, ' ')
}

/// `text` with `from` changed to `to` where it stands between a digit and a Latin letter.
fn between_number_and_word(text: &str, from: char, to: char) -> String {
    let mut changed = String::with_capacity(text.len());
    let mut letters = text.chars().peekable();
    let mut last = None;
    while let Some(letter) = letters.next() {
        let after_number = last.is_some_and(|last: char| last.is_ascii_digit());
        let word = letters.peek().is_some_and(char::is_ascii_alphabetic);
        changed.push(if letter == from && after_number && word {
            to
        } else {
            letter
        });
        last = Some(letter);
    }
    changed
}

/// A letter or a mark of Chinese or Japanese, which take the width of two Latin letters. Korean is
/// not among them: it puts spaces between words.
fn is_wide(letter: char) -> bool {
    matches!(
        letter,
        '\u{2E80}'..='\u{A4CF}'
            | '\u{F900}'..='\u{FAFF}'
            | '\u{FE30}'..='\u{FE4F}'
            | '\u{FF00}'..='\u{FF60}'
            | '\u{FFE0}'..='\u{FFE6}'
            | '\u{20000}'..='\u{3FFFD}'
    )
}

enum Tag {
    Lit(bool),
    Res(bool),
    Break,
    Strong(bool),
}

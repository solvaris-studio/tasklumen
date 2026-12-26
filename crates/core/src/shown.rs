//! Names that somebody else chose, made fit to show.
//!
//! A program, a service, a device or a user can be called anything: with marks that turn the text
//! around them, with line breaks, or with characters that nobody sees and that an AI assistant
//! still reads. Everything that shows such a name, copies it or hands it on takes it from here.
//! What the name is used for stays as it is: calls to Windows, keys, groups and the history.

use std::borrow::Cow;

/// A name has at most so many characters: of a longer one the middle is left out.
pub const LONGEST: usize = 64;
/// So many of them stand after the gap: the end often tells two names apart.
const AFTER: usize = 16;
/// Around the gap, up to so many characters more are left out to keep an accent with its letter.
const SLACK: usize = 8;

/// The non-joiner and the joiner: Persian and the scripts of India need them between letters, and
/// many emoji are several that are joined.
const NON_JOINER: char = '\u{200C}';
const JOINER: char = '\u{200D}';
/// Shows the character before it as an emoji.
const AS_EMOJI: char = '\u{FE0F}';
/// Shows it as text.
const AS_TEXT: char = '\u{FE0E}';
/// Puts the digit before it on a key.
const KEYCAP: char = '\u{20E3}';

/// A name on one line, without what nobody sees, and with at most [`LONGEST`] characters. Empty: there
/// was nothing to see in it, and whoever shows it says that.
pub fn name(raw: &str) -> Cow<'_, str> {
    let line = line(raw);
    match shortened(&line) {
        Some(short) => Cow::Owned(short),
        None => line,
    }
}

/// The same for a longer text, such as a path or a description: nothing is cut.
pub fn line(raw: &str) -> Cow<'_, str> {
    if is_plain(raw) {
        return Cow::Borrowed(raw);
    }
    let mut line = Line::default();
    for letter in raw.chars() {
        line.push(letter);
    }
    line.settle(None);
    Cow::Owned(line.text)
}

/// Nearly every name: letters of ASCII with single spaces between them.
fn is_plain(raw: &str) -> bool {
    let mut last = b' ';
    for &byte in raw.as_bytes() {
        if !matches!(byte, b' '..=b'~') || (byte == b' ' && last == b' ') {
            return false;
        }
        last = byte;
    }
    last != b' ' || raw.is_empty()
}

#[derive(Default)]
struct Line {
    text: String,
    /// The character before, unless a space or the start is there.
    last: Option<char>,
    /// Something without a look of its own, which stays only between the right neighbours.
    held: Option<char>,
    /// A space, which stays only if something follows.
    space: Option<char>,
}

impl Line {
    fn push(&mut self, letter: char) {
        if letter.is_whitespace() || is_blank(letter) {
            self.settle(None);
            self.last = None;
            let unbroken = matches!(letter, '\u{A0}' | '\u{202F}');
            self.space
                .get_or_insert(if unbroken { letter } else { ' ' });
            return;
        }
        match letter {
            NON_JOINER | JOINER => {
                self.held.get_or_insert(letter);
            }
            AS_EMOJI if self.last.is_some_and(is_on_a_key) => {
                self.held.get_or_insert(letter);
            }
            AS_EMOJI | AS_TEXT if self.last.is_some_and(is_emoji) => self.keep(letter),
            '\u{180B}'..='\u{180F}' if self.last.is_some_and(is_mongolian) => self.keep(letter),
            _ if is_hidden(letter) => {}
            // It would stand over what is before the name.
            _ if is_accent(letter) && self.last.is_none() => {}
            _ => {
                self.settle(Some(letter));
                self.keep(letter);
            }
        }
    }

    fn keep(&mut self, letter: char) {
        if let Some(space) = self.space.take()
            && !self.text.is_empty()
        {
            self.text.push(space);
        }
        self.text.push(letter);
        self.last = Some(letter);
    }

    /// What comes next is known, so that what was held stays or goes.
    fn settle(&mut self, next: Option<char>) {
        if let (Some(held), Some(last)) = (self.held.take(), self.last)
            && belongs(last, held, next)
        {
            self.keep(held);
        }
    }
}

/// Whether a character without a look of its own changes what people see between these two.
fn belongs(last: char, held: char, next: Option<char>) -> bool {
    if held == AS_EMOJI {
        return next == Some(KEYCAP);
    }
    if is_virama(last) {
        return true;
    }
    next.is_some_and(|next| {
        let emoji = held == JOINER && (is_emoji(last) || last == AS_EMOJI) && is_emoji(next);
        emoji || (has_joined_letters(last) && has_joined_letters(next))
    })
}

/// Without the middle, if it is too long.
fn shortened(text: &str) -> Option<String> {
    if text.len() <= LONGEST || text.chars().count() <= LONGEST {
        return None;
    }
    let letters: Vec<char> = text.chars().collect();
    let can_part = |at: &usize| !clings(letters[at - 1], letters[*at]);
    let before = LONGEST - AFTER - 1;
    let mut left = (before - SLACK..=before).rev();
    let left = left.find(can_part).unwrap_or(before);
    let after = letters.len() - AFTER;
    let right = (after..after + SLACK).find(can_part).unwrap_or(after);
    let left: String = letters[..left].iter().collect();
    let right: String = letters[right..].iter().collect();
    let short = format!("{}…{}", left.trim_end(), right.trim_start());
    // Something held can have lost its neighbour.
    Some(line(&short).into_owned())
}

/// The second is seen as a part of the first, so that a cut between them would change it.
fn clings(first: char, second: char) -> bool {
    let flag = |letter| matches!(letter, '\u{1F1E6}'..='\u{1F1FF}');
    is_accent(second)
        || is_vowel_sign(second)
        || is_virama(first)
        || matches!(first, NON_JOINER | JOINER)
        || matches!(second, NON_JOINER | JOINER | AS_EMOJI | AS_TEXT)
        || matches!(second, '\u{1F3FB}'..='\u{1F3FF}')
        || (flag(first) && flag(second))
}

/// Wide and empty, but no space for Unicode.
fn is_blank(letter: char) -> bool {
    matches!(letter, '\u{2800}' | '\u{3164}' | '\u{FFA0}')
}

/// Nobody sees it, it turns the direction, or it means something only to this program or to a font.
/// What some names need, the joiners and the variation selectors of emoji, is looked at before.
fn is_hidden(letter: char) -> bool {
    letter.is_control()
        || matches!(letter,
            '\u{AD}'
            | '\u{34F}'
            | '\u{61C}'
            | '\u{70F}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180B}'..='\u{180F}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{E000}'..='\u{F8FF}'
            | '\u{FDD0}'..='\u{FDEF}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{FEFF}'
            | '\u{FFF0}'..='\u{FFFC}'
            | '\u{13430}'..='\u{1343F}'
            | '\u{16FE4}'
            | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D159}'
            | '\u{1D173}'..='\u{1D17A}'
            // The tags, more variation selectors, and the last two planes, which are for private use.
            | '\u{E0000}'..='\u{10FFFF}')
        // The last two of each plane are no characters.
        || u32::from(letter) & 0xFFFE == 0xFFFE
}

/// An accent for any letter: it is drawn over the one before it.
fn is_accent(letter: char) -> bool {
    matches!(letter,
        '\u{300}'..='\u{36F}'
        | '\u{1AB0}'..='\u{1AFF}'
        | '\u{1DC0}'..='\u{1DFF}'
        | '\u{20D0}'..='\u{20FF}'
        // The voicing marks of Japanese, as a Mac writes them in the name of a file.
        | '\u{3099}'..='\u{309A}'
        | '\u{FE20}'..='\u{FE2F}')
}

/// A vowel or another sign of a script, which belongs to the letter before it. The blocks of the
/// scripts of India are built alike.
fn is_vowel_sign(letter: char) -> bool {
    match letter {
        // Punjabi has some of its own.
        '\u{A70}' | '\u{A71}' | '\u{A75}' => true,
        '\u{900}'..='\u{D7F}' => matches!(
            u32::from(letter) % 0x80,
            0x00..=0x03 | 0x3A..=0x3C | 0x3E..=0x4F | 0x51..=0x57 | 0x62..=0x63
        ),
        _ => matches!(letter,
            '\u{591}'..='\u{5BD}'
            | '\u{5BF}'..='\u{5C7}'
            | '\u{610}'..='\u{61A}'
            | '\u{64B}'..='\u{65F}'
            | '\u{670}'
            | '\u{6D6}'..='\u{6ED}'
            | '\u{8D3}'..='\u{8FF}'
            | '\u{D81}'..='\u{D83}'
            | '\u{DCA}'..='\u{DDF}'
            | '\u{E31}'
            | '\u{E33}'..='\u{E3A}'
            | '\u{E47}'..='\u{E4E}'
            | '\u{EB1}'
            | '\u{EB3}'..='\u{EBC}'
            | '\u{EC8}'..='\u{ECE}'
            | '\u{102B}'..='\u{103E}'
            | '\u{1161}'..='\u{11FF}'
            | '\u{17B6}'..='\u{17D3}'
            | '\u{FF9E}'..='\u{FF9F}'),
    }
}

/// Takes the vowel off a letter. A joiner after it chooses how the letter is written, also at the
/// end of a word.
fn is_virama(letter: char) -> bool {
    matches!(
        letter,
        '\u{94D}'
            | '\u{9CD}'
            | '\u{A4D}'
            | '\u{ACD}'
            | '\u{B4D}'
            | '\u{BCD}'
            | '\u{C4D}'
            | '\u{CCD}'
            | '\u{D4D}'
            | '\u{DCA}'
            | '\u{1039}'
            | '\u{17D2}'
    )
}

/// Scripts whose letters are written together, so that a joiner between two of them is seen: Arabic,
/// Syriac, those of India and its neighbours, Mongolian and some old ones.
fn has_joined_letters(letter: char) -> bool {
    matches!(letter,
        '\u{600}'..='\u{DFF}'
        | '\u{F00}'..='\u{109F}'
        | '\u{1780}'..='\u{18AF}'
        | '\u{1900}'..='\u{1C7F}'
        | '\u{A800}'..='\u{ABFF}'
        | '\u{FB50}'..='\u{FDFF}'
        | '\u{FE70}'..='\u{FEFC}'
        | '\u{10A00}'..='\u{11FFF}'
        | '\u{1E900}'..='\u{1E95F}')
}

fn is_mongolian(letter: char) -> bool {
    matches!(letter, '\u{1820}'..='\u{18AA}')
}

/// A digit or a sign that has a keycap among the emoji.
fn is_on_a_key(letter: char) -> bool {
    letter.is_ascii_digit() || matches!(letter, '#' | '*')
}

/// The blocks with emoji, and the few that stand alone.
fn is_emoji(letter: char) -> bool {
    matches!(letter,
        '\u{A9}' | '\u{AE}' | '\u{203C}' | '\u{2049}' | '\u{2122}' | '\u{2139}'
        | '\u{2190}'..='\u{21FF}'
        | '\u{2300}'..='\u{23FF}'
        | '\u{24C2}'
        | '\u{25A0}'..='\u{27BF}'
        | '\u{2934}'..='\u{2935}'
        | '\u{2B00}'..='\u{2BFF}'
        | '\u{3030}' | '\u{303D}' | '\u{3297}' | '\u{3299}'
        | '\u{1F000}'..='\u{1FAFF}')
}

#[cfg(test)]
mod tests;

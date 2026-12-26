//! The languages of Tasklumen, and which of them somebody gets.
//!
//! The window has its texts in files of their own. The programs around it, which run with
//! administrator rights or when the window does not open, have a few fixed texts compiled in. All
//! of them ask here, so that they choose in the same way.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    English,
    Hebrew,
    German,
    Spanish,
    French,
    /// The Portuguese of Brazil, also for a Windows set to Portugal.
    Portuguese,
    Russian,
    /// Simplified Chinese, as written in China and Singapore.
    Chinese,
    Japanese,
}

impl Language {
    pub const ALL: [Self; 9] = [
        Self::English,
        Self::Hebrew,
        Self::German,
        Self::Spanish,
        Self::French,
        Self::Portuguese,
        Self::Russian,
        Self::Chinese,
        Self::Japanese,
    ];

    /// The first part of a tag of Windows, such as "de" of "de-AT".
    pub const fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Hebrew => "he",
            Self::German => "de",
            Self::Spanish => "es",
            Self::French => "fr",
            Self::Portuguese => "pt",
            Self::Russian => "ru",
            Self::Chinese => "zh",
            Self::Japanese => "ja",
        }
    }

    /// It is read from right to left.
    pub const fn is_from_right(self) -> bool {
        matches!(self, Self::Hebrew)
    }

    /// The first language of the list that Tasklumen has, else English. Windows gives the list, the
    /// language the user prefers first: "he-IL", "en-US".
    pub fn first_of<S: AsRef<str>>(preferred: &[S]) -> Self {
        let mut found = preferred
            .iter()
            .filter_map(|tag| Self::of_tag(tag.as_ref()));
        found.next().unwrap_or(Self::English)
    }

    fn of_tag(tag: &str) -> Option<Self> {
        let tag = tag.to_ascii_lowercase();
        if is_traditional_chinese(&tag) {
            return None;
        }
        let code = match tag.split(['-', '_']).next()? {
            // The old name of Hebrew, still found in some lists.
            "iw" => "he",
            code => code,
        };
        Self::ALL
            .into_iter()
            .find(|language| language.code() == code)
    }
}

/// Chinese in its traditional letters, as in Taiwan, Hong Kong and Macau. Tasklumen has only the
/// simplified ones, which these readers do not take for their own: the next language of the list
/// is better. If the tag names the letters, they count and not the place.
fn is_traditional_chinese(tag: &str) -> bool {
    let parts: Vec<_> = tag.split(['-', '_']).collect();
    let has = |part: &str| parts.contains(&part);
    parts[0] == "zh" && !has("hans") && ["hant", "tw", "hk", "mo"].into_iter().any(has)
}

/// A value for a text that is read from right to left, in a dialog of Windows. Between these two
/// marks a path, a version or an English message keeps its own order and its dots and brackets,
/// also if a folder of the path has a Hebrew name.
///
/// The marks count only on the line where they are, and Windows breaks a long line where it likes. So
/// the texts give a path a line of its own.
///
/// A value that begins from the right needs no marks. Nor may a command have them that somebody
/// copies into a terminal. For a message of Windows there is [`embedded_message`].
pub fn embedded(value: &str) -> String {
    let first = value.chars().find(|letter| letter.is_alphabetic());
    if first.is_some_and(is_from_right) {
        value.to_owned()
    } else {
        format!("\u{202A}{value}\u{202C}")
    }
}

/// The same for what Windows says. A Hebrew sentence can begin with a Latin word, such as "Windows",
/// so here one letter from the right is enough to leave the text as it is.
pub fn embedded_message(message: &str) -> String {
    if message.contains(is_from_right) {
        message.to_owned()
    } else {
        embedded(message)
    }
}

/// A letter of Hebrew or Arabic script.
fn is_from_right(letter: char) -> bool {
    matches!(letter, '\u{0590}'..='\u{08FF}' | '\u{FB1D}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFC}')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_language_counts_and_not_the_country() {
        for (tag, language) in [
            ("en-GB", Language::English),
            ("he-IL", Language::Hebrew),
            ("iw", Language::Hebrew),
            ("de-AT", Language::German),
            ("es-MX", Language::Spanish),
            ("fr_CA", Language::French),
            ("pt-PT", Language::Portuguese),
            ("RU-ru", Language::Russian),
            ("zh-Hans-SG", Language::Chinese),
            ("zh-Hans-HK", Language::Chinese),
            ("zh-Hans-MO", Language::Chinese),
            ("ja", Language::Japanese),
        ] {
            assert_eq!(Language::first_of(&[tag]), language, "{tag}");
        }
    }

    #[test]
    fn a_language_that_we_do_not_have_leaves_its_place_to_the_next() {
        assert_eq!(
            Language::first_of(&["fi-FI", "ja-JP", "de-DE"]),
            Language::Japanese
        );
        assert_eq!(
            Language::first_of(&["zh-Hant-TW", "ja-JP"]),
            Language::Japanese
        );
        for tag in ["zh-TW", "zh-HK", "zh-Hant-MO"] {
            assert_eq!(Language::first_of(&[tag]), Language::English, "{tag}");
        }
        // Filipino. The first part counts as a whole.
        assert_eq!(Language::first_of(&["fil-PH"]), Language::English);
    }

    #[test]
    fn without_a_list_it_is_english() {
        assert_eq!(Language::first_of::<&str>(&[]), Language::English);
        assert_eq!(Language::first_of(&["", "-", "?"]), Language::English);
    }

    #[test]
    fn a_value_keeps_its_order_in_a_text_from_the_right() {
        for value in [r"D:\Dana", r"D:\דנה\Files", "1.4.0", "?"] {
            assert_eq!(embedded(value), format!("\u{202A}{value}\u{202C}"));
        }
        assert_eq!(embedded("דנה.exe"), "דנה.exe");
    }

    #[test]
    fn a_message_of_windows_keeps_the_direction_of_its_language() {
        for message in [
            "הגישה נדחתה. (os error 5)",
            "Windows לא יכול לאמת את החתימה הדיגיטלית של קובץ זה.",
        ] {
            assert_eq!(embedded_message(message), message);
        }
        let message = "Access is denied. (os error 5)";
        assert_eq!(
            embedded_message(message),
            format!("\u{202A}{message}\u{202C}")
        );
    }

    #[test]
    fn every_language_is_found_by_its_code() {
        for language in Language::ALL {
            assert_eq!(Language::first_of(&[language.code()]), language);
        }
    }
}

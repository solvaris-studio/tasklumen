//! The texts of Tasklumen in every language, and how numbers look in them.
//!
//! The rest of the program knows a message only by its id. The text is made here, at the moment
//! when somebody reads it.
//!
//! English, Hebrew, German, Spanish, French, Portuguese, Russian, Chinese and Japanese. Hebrew reads
//! from right to left, and Unicode isolates have no effect in the text engine of the window, so there
//! every paragraph begins with U+200F and every value stands between two U+200E: a name in Latin
//! letters or a number with its unit keeps its own direction.
//! These marks are for the screen only. Whatever leaves the window, such as copied text, goes through
//! [`unmarked`]; the command line and its JSON use English, which has none.

mod evidence;
mod past;
mod sentence;
mod sure;
mod units;

pub use evidence::Row;
pub use past::{clock, clock_with_seconds, date};
pub use sentence::{Sentence, Span};
pub use units::Units;

use fluent_bundle::{FluentArgs, FluentResource, FluentValue, concurrent::FluentBundle};
use std::{borrow::Cow, sync::Arc};
use tasklumen_core::model::{SignalId, Title};
use tasklumen_core::rules::{Arg, Args, ReasonId, VariantId, Verdict};
use tasklumen_core::shown;
use unic_langid::LanguageIdentifier;

const EN_VERDICTS: &str = include_str!("../texts/en-verdicts.ftl");
const EN_INTERFACE: &str = include_str!("../texts/en-interface.ftl");
const HE_VERDICTS: &str = include_str!("../texts/he-verdicts.ftl");
const HE_INTERFACE: &str = include_str!("../texts/he-interface.ftl");
const DE_VERDICTS: &str = include_str!("../texts/de-verdicts.ftl");
const DE_INTERFACE: &str = include_str!("../texts/de-interface.ftl");
const ES_VERDICTS: &str = include_str!("../texts/es-verdicts.ftl");
const ES_INTERFACE: &str = include_str!("../texts/es-interface.ftl");
const FR_VERDICTS: &str = include_str!("../texts/fr-verdicts.ftl");
const FR_INTERFACE: &str = include_str!("../texts/fr-interface.ftl");
const PT_VERDICTS: &str = include_str!("../texts/pt-verdicts.ftl");
const PT_INTERFACE: &str = include_str!("../texts/pt-interface.ftl");
const RU_VERDICTS: &str = include_str!("../texts/ru-verdicts.ftl");
const RU_INTERFACE: &str = include_str!("../texts/ru-interface.ftl");
const ZH_VERDICTS: &str = include_str!("../texts/zh-verdicts.ftl");
const ZH_INTERFACE: &str = include_str!("../texts/zh-interface.ftl");
const JA_VERDICTS: &str = include_str!("../texts/ja-verdicts.ftl");
const JA_INTERFACE: &str = include_str!("../texts/ja-interface.ftl");

/// A language of Tasklumen: its texts over the English ones, and how it writes numbers.
#[derive(Clone, Copy)]
struct Language {
    /// The first part of a tag of Windows, such as "de" of "de-AT".
    code: &'static str,
    /// The tag of the texts.
    tag: &'static str,
    files: &'static [&'static str],
    units: Units,
}

const ENGLISH: Language = Language {
    code: "en",
    tag: "en-US",
    files: &[],
    units: Units::Point,
};
/// Hebrew writes numbers as English does.
const HEBREW: Language = Language {
    code: "he",
    tag: "he-IL",
    files: &[HE_VERDICTS, HE_INTERFACE],
    units: Units::Point,
};
const GERMAN: Language = Language {
    code: "de",
    tag: "de-DE",
    files: &[DE_VERDICTS, DE_INTERFACE],
    units: Units::CommaSpace,
};
const SPANISH: Language = Language {
    code: "es",
    tag: "es-ES",
    files: &[ES_VERDICTS, ES_INTERFACE],
    units: Units::Comma,
};
const FRENCH: Language = Language {
    code: "fr",
    tag: "fr-FR",
    files: &[FR_VERDICTS, FR_INTERFACE],
    units: Units::CommaSpace,
};
/// The Portuguese of Brazil, also for a Windows set to Portugal.
const PORTUGUESE: Language = Language {
    code: "pt",
    tag: "pt-BR",
    files: &[PT_VERDICTS, PT_INTERFACE],
    units: Units::Comma,
};
const RUSSIAN: Language = Language {
    code: "ru",
    tag: "ru-RU",
    files: &[RU_VERDICTS, RU_INTERFACE],
    units: Units::CommaSpace,
};
/// Simplified Chinese, as written in China and Singapore.
const CHINESE: Language = Language {
    code: "zh",
    tag: "zh-CN",
    files: &[ZH_VERDICTS, ZH_INTERFACE],
    units: Units::Point,
};
const JAPANESE: Language = Language {
    code: "ja",
    tag: "ja-JP",
    files: &[JA_VERDICTS, JA_INTERFACE],
    units: Units::Point,
};
const LANGUAGES: [Language; 9] = [
    ENGLISH, HEBREW, GERMAN, SPANISH, FRENCH, PORTUGUESE, RUSSIAN, CHINESE, JAPANESE,
];

/// Chinese in its traditional letters, as in Taiwan, Hong Kong and Macau. Tasklumen has only the
/// simplified ones, which these readers do not take for their own: the next language of the list
/// is better.
fn is_traditional_chinese(tag: &str) -> bool {
    let mut parts = tag.split(['-', '_']);
    parts.next() == Some("zh") && parts.any(|part| matches!(part, "hant" | "tw" | "hk" | "mo"))
}

/// Around a value while a text is made, until the marks for the screen take their place.
const VALUE_BEGIN: char = '\u{E003}';
const VALUE_END: char = '\u{E004}';
/// The left-to-right mark: keeps a value in its own direction.
const LTR_MARK: char = '\u{200E}';
/// The right-to-left mark: begins a paragraph that reads from right to left.
const RTL_MARK: char = '\u{200F}';

/// A text without the marks of direction, for the clipboard or a file.
pub fn unmarked(text: &str) -> String {
    let marks = [LTR_MARK, RTL_MARK, VALUE_BEGIN, VALUE_END];
    text.chars()
        .filter(|letter| !marks.contains(letter))
        .collect()
}

/// Letters of Hebrew or Arabic script, which read from right to left.
fn has_rtl_letters(text: &str) -> bool {
    text.chars().any(|letter| {
        matches!(letter, '\u{0590}'..='\u{08FF}' | '\u{FB1D}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFC}')
    })
}

/// Every text of one language.
pub struct Texts {
    bundle: Arc<FluentBundle<FluentResource>>,
    units: Units,
    /// The language reads from right to left, so values and paragraphs get their marks.
    rtl: bool,
    /// See [`Texts::with_whole_names`].
    whole_names: bool,
}

impl Texts {
    /// The language of the texts, such as `en-US`.
    pub fn language(&self) -> String {
        self.bundle
            .locales
            .first()
            .map(ToString::to_string)
            .unwrap_or_default()
    }

    pub fn english() -> Self {
        Self::of(ENGLISH)
    }

    /// Hebrew. A test makes sure that every message has its Hebrew, and so for every language;
    /// should one be missing, it is shown in English.
    pub fn hebrew() -> Self {
        Self::of(HEBREW)
    }

    /// The first language of the list that Tasklumen has, else English. Windows gives the list, the
    /// language the user prefers first: "he-IL", "en-US".
    pub fn for_languages<S: AsRef<str>>(preferred: &[S]) -> Self {
        for tag in preferred {
            let tag = tag.as_ref().to_ascii_lowercase();
            if is_traditional_chinese(&tag) {
                continue;
            }
            let code = match tag.split(['-', '_']).next() {
                // "iw" is the old name of Hebrew, still found in some lists.
                Some("iw") => "he",
                Some(code) => code,
                None => continue,
            };
            if let Some(language) = LANGUAGES.iter().find(|language| language.code == code) {
                return Self::of(*language);
            }
        }
        Self::english()
    }

    /// English first, then the texts of the language over it.
    fn of(language: Language) -> Self {
        let id: LanguageIdentifier = language.tag.parse().unwrap_or_default();
        let rtl = language.code == "he";
        let mut bundle = FluentBundle::new_concurrent(vec![id]);
        // Isolates have no effect in the text engine: the marks of `screen` keep the direction.
        bundle.set_use_isolating(false);
        // A test makes sure that every file parses and that no name is there twice.
        let resource = |text: &str| {
            FluentResource::try_new(text.to_owned()).unwrap_or_else(|(found, _)| found)
        };
        for text in [EN_VERDICTS, EN_INTERFACE] {
            let _ = bundle.add_resource(resource(text));
        }
        for text in language.files {
            bundle.add_resource_overriding(resource(text));
        }
        Self {
            bundle: Arc::new(bundle),
            units: language.units,
            rtl,
            whole_names: false,
        }
    }

    /// The same texts for what a program reads, such as JSON or a saved copy: of a long name nothing
    /// is left out there. It still stands on one line, without what nobody sees.
    pub fn with_whole_names(&self) -> Self {
        Self {
            bundle: self.bundle.clone(),
            units: self.units,
            rtl: self.rtl,
            whole_names: true,
        }
    }

    /// The language reads from right to left.
    pub fn is_rtl(&self) -> bool {
        self.rtl
    }

    pub fn units(&self) -> Units {
        self.units
    }

    /// A text of the interface. `None`: there is no message with this id.
    pub fn text(&self, id: &str, args: &[(&str, Value)]) -> Option<String> {
        let mut values = FluentArgs::new();
        for (name, value) in args {
            values.set(*name, self.fluent(value));
        }
        self.format(id, &values).map(|text| self.screen(&text))
    }

    /// A value as it goes into a text: between its two marks in a language from right to left.
    /// A value that is itself written from right to left, such as a part of a sentence, needs none:
    /// the marks would take the punctuation beside it to the wrong side.
    fn fluent(&self, value: &Value) -> FluentValue<'static> {
        match value {
            Value::Text(text) if self.rtl && !has_rtl_letters(text) => {
                let text = text.replace([VALUE_BEGIN, VALUE_END], "");
                FluentValue::from(format!("{VALUE_BEGIN}{text}{VALUE_END}"))
            }
            other => other.to_fluent(),
        }
    }

    /// The text for the screen: the marks of direction where the values and the lines begin.
    fn screen(&self, text: &str) -> String {
        // A text without Hebrew letters, such as "PID", stays as English shows it.
        if !self.rtl || !has_rtl_letters(text) {
            return unmarked(text);
        }
        let mut screen = String::with_capacity(text.len() + 6);
        screen.push(RTL_MARK);
        for letter in text.chars() {
            match letter {
                VALUE_BEGIN | VALUE_END => screen.push(LTR_MARK),
                '\n' => {
                    screen.push('\n');
                    screen.push(RTL_MARK);
                }
                other => screen.push(other),
            }
        }
        screen
    }

    /// What a rule says, with its marks.
    pub fn sentence(&self, variant: VariantId, args: &Args) -> Sentence {
        self.marked(variant.name(), args)
    }

    /// Any message with the values of a rule: a sentence, a reason, a note, a button. Without the
    /// message, its id, so that a missing text is seen and not hidden.
    pub fn marked(&self, id: &str, args: &Args) -> Sentence {
        self.marked_with(id, args, &[])
    }

    /// The same, with values that the page adds, such as the name of a network adapter.
    pub fn marked_with(&self, id: &str, args: &Args, more: &[(&str, Value)]) -> Sentence {
        let mut values = FluentArgs::new();
        for (name, value) in more {
            let value = match value {
                Value::Text(text) => Value::Text(sentence::value(text)),
                number => number.clone(),
            };
            values.set(*name, self.fluent(&value));
        }
        for (name, arg) in args.iter() {
            let value = match arg {
                Arg::App { title, .. } => Value::Text(sentence::app(&self.title(title))),
                other => self.value(other),
            };
            values.set(name.name(), self.fluent(&value));
        }
        let text = self.format(id, &values).unwrap_or_else(|| id.to_owned());
        if !self.rtl || !has_rtl_letters(&text) {
            return Sentence::parse(&unmarked(&text));
        }
        let mut sentence = Sentence::parse(&text);
        sentence.begin_paragraphs_with(RTL_MARK);
        sentence
    }

    /// The line below the sentence. If readings are missing, it names them. `None`: there is no
    /// reason, or nobody can name a reading that is missing.
    pub fn reason(&self, verdict: &Verdict) -> Option<Sentence> {
        let proof = verdict.proof.as_ref()?;
        let id = proof.reason.name();
        if proof.reason != ReasonId::UnsureMissing {
            return Some(self.marked(id, &proof.args));
        }
        let central = Verdict::CENTRAL.iter();
        let missing = central.filter(|signal| verdict.missing.contains(signal));
        let names = missing.filter_map(|signal| {
            let name = match signal {
                SignalId::CpuTotal => "reading-processor",
                SignalId::MemAvailable => "reading-memory",
                SignalId::DiskActive => "reading-disk",
                _ => return None,
            };
            self.format(name, &FluentArgs::new())
        });
        let names = names.reduce(|first, second| {
            let mut both = FluentArgs::new();
            both.set("first", first);
            both.set("second", second);
            self.format("list-join", &both).unwrap_or_default()
        })?;
        Some(self.marked_with(id, &proof.args, &[("names", Value::Text(names))]))
    }

    /// A name that somebody else chose, fit to show: see [`shown`]. If there is nothing to see in it,
    /// it says that.
    pub fn name<'a>(&self, raw: &'a str) -> Cow<'a, str> {
        let name = if self.whole_names {
            shown::line(raw)
        } else {
            shown::name(raw)
        };
        if name.is_empty() {
            let words = self.text("title-nothing-to-see", &[]);
            return Cow::Owned(words.unwrap_or_else(|| "?".to_owned()));
        }
        name
    }

    /// The name of a group, as people see it.
    pub fn title(&self, title: &Title) -> String {
        match title {
            Title::Name(name) | Title::ServiceHost(name) => self.name(name).into_owned(),
            Title::SharedHost(count) => self
                .text(
                    "title-shared-host",
                    &[("count", Value::Number(f64::from(*count)))],
                )
                .unwrap_or_else(|| format!("Service host ({count})")),
            Title::VirtualMachines => self
                .text("title-virtual-machines", &[])
                .unwrap_or_else(|| "Virtual machines".to_owned()),
        }
    }

    /// One value as it is written in the language of the user: "4.1 GB", "Northwind Browser".
    pub fn arg(&self, arg: &Arg) -> String {
        match self.value(arg) {
            Value::Text(text) => text,
            Value::Number(number) => number.to_string(),
        }
    }

    fn value(&self, arg: &Arg) -> Value {
        let units = self.units;
        match arg {
            Arg::App { title, .. } => Value::Text(self.title(title)),
            Arg::Drive(letter) => Value::Text(format!("{letter}:")),
            Arg::Bytes(bytes) => Value::Text(units.bytes(*bytes)),
            Arg::Speed(speed) => Value::Text(units.speed(*speed)),
            Arg::Bits(bits) => Value::Text(units.bits(*bits)),
            Arg::Share(share) => Value::Text(units.share(share.get())),
            Arg::Latency(ms) => Value::Text(units.latency(*ms)),
            Arg::Count(count) => Value::Number(f64::from(*count)),
            Arg::Minutes(minutes) => Value::Number(f64::from(*minutes)),
            Arg::Hours(hours) => Value::Number(f64::from(*hours)),
            Arg::Seconds(seconds) => Value::Text(self.time(*seconds)),
        }
    }

    fn format(&self, id: &str, args: &FluentArgs<'_>) -> Option<String> {
        let message = self.bundle.get_message(id)?;
        let pattern = message.value()?;
        let mut errors = Vec::new();
        let text = self.bundle.format_pattern(pattern, Some(args), &mut errors);
        Some(text.into_owned())
    }
}

/// A value for a text: already formatted, or a number that decides between plural forms.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Text(String),
    Number(f64),
}

impl Value {
    fn to_fluent(&self) -> FluentValue<'static> {
        match self {
            Self::Text(text) => FluentValue::from(text.clone()),
            Self::Number(number) => FluentValue::from(*number),
        }
    }
}

#[cfg(test)]
mod tests;

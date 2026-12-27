use super::*;
use fluent_syntax::{ast, parser};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use tasklumen_core::model::{AppKey, GroupId, Ratio};
use tasklumen_core::rules::ArgName;

/// The files of a language: English has its own, every other one lies over English.
fn files(language: &Language) -> &'static [&'static str] {
    if language.files.is_empty() {
        &[EN_VERDICTS, EN_INTERFACE]
    } else {
        language.files
    }
}

/// The languages besides English.
fn translations() -> impl Iterator<Item = &'static Language> {
    LANGUAGES
        .iter()
        .filter(|language| !language.files.is_empty())
}

#[test]
fn every_file_parses_and_names_each_message_once() {
    for language in &LANGUAGES {
        let mut names = BTreeSet::new();
        for &text in files(language) {
            let resource = parser::parse(text).unwrap_or_else(|(_, errors)| panic!("{errors:?}"));
            for entry in resource.body {
                if let ast::Entry::Message(message) = entry {
                    assert!(
                        names.insert(message.id.name.to_owned()),
                        "{}",
                        message.id.name
                    );
                }
            }
        }
    }
}

/// One way a message can read: its text with `{$name}` for each value, and the names of the values.
type Form = (String, BTreeSet<String>);

/// Every message of the files, in all the forms its plurals give, and the values its plurals choose by.
fn messages(files: &[&str]) -> BTreeMap<String, (Vec<Form>, BTreeSet<String>)> {
    let mut messages = BTreeMap::new();
    for text in files {
        let resource = parser::parse(*text).unwrap_or_else(|(_, errors)| panic!("{errors:?}"));
        for entry in resource.body {
            if let ast::Entry::Message(message) = entry
                && let Some(pattern) = &message.value
            {
                let mut selectors = BTreeSet::new();
                let forms = forms(pattern, &mut selectors);
                messages.insert(message.id.name.to_owned(), (forms, selectors));
            }
        }
    }
    messages
}

fn forms(pattern: &ast::Pattern<&str>, selectors: &mut BTreeSet<String>) -> Vec<Form> {
    let mut forms: Vec<Form> = vec![(String::new(), BTreeSet::new())];
    for element in &pattern.elements {
        let options = match element {
            ast::PatternElement::TextElement { value } => {
                vec![((*value).to_owned(), BTreeSet::new())]
            }
            ast::PatternElement::Placeable { expression } => {
                expression_forms(expression, selectors)
            }
        };
        forms = forms
            .iter()
            .flat_map(|(text, names)| {
                options.iter().map(move |(more, others)| {
                    (
                        format!("{text}{more}"),
                        names.union(others).cloned().collect(),
                    )
                })
            })
            .collect();
    }
    forms
}

fn expression_forms(
    expression: &ast::Expression<&str>,
    selectors: &mut BTreeSet<String>,
) -> Vec<Form> {
    use ast::{Expression, InlineExpression};
    match expression {
        Expression::Select { selector, variants } => {
            if let InlineExpression::VariableReference { id } = selector {
                selectors.insert(id.name.to_owned());
            }
            let variants = variants.iter();
            variants
                .flat_map(|variant| forms(&variant.value, selectors))
                .collect()
        }
        Expression::Inline(InlineExpression::VariableReference { id }) => {
            let name = id.name.to_owned();
            vec![(format!("{{${name}}}"), BTreeSet::from([name]))]
        }
        Expression::Inline(InlineExpression::Placeable { expression }) => {
            expression_forms(expression, selectors)
        }
        Expression::Inline(_) => vec![("{…}".to_owned(), BTreeSet::new())],
    }
}

/// How often each mark of the layout stands in a text.
fn marks(text: &str) -> Vec<usize> {
    let tags = ["<lit>", "</lit>", "<res>", "</res>", "<br/>", "<b>", "</b>"];
    tags.iter().map(|tag| text.matches(tag).count()).collect()
}

#[test]
fn every_language_says_it_with_the_same_values_and_marks_in_every_form() {
    let english = messages(&[EN_VERDICTS, EN_INTERFACE]);
    for language in translations() {
        same_values_and_marks(&english, language);
    }
}

fn same_values_and_marks(
    english: &BTreeMap<String, (Vec<Form>, BTreeSet<String>)>,
    language: &Language,
) {
    let code = language.code;
    for (id, (forms, selectors)) in messages(language.files) {
        let Some((theirs, chosen_by)) = english.get(&id) else {
            panic!("{code}: {id} is not in English");
        };
        // A value that English only chooses by, such as the number of a month, may be written as
        // it is: Chinese and Japanese say "12 月".
        let every: BTreeSet<String> = theirs
            .iter()
            .flat_map(|(_, names)| names.clone())
            .chain(chosen_by.iter().cloned())
            .collect();
        // A form for one or two may say the number in a word, as English does for one.
        let always = theirs
            .iter()
            .map(|(_, names)| names.clone())
            .reduce(|one, other| one.intersection(&other).cloned().collect())
            .unwrap_or_default();
        let always: BTreeSet<String> = always.difference(&selectors).cloned().collect();
        let layouts: BTreeSet<Vec<usize>> = theirs.iter().map(|(text, _)| marks(text)).collect();
        for (text, names) in forms {
            assert!(
                names.is_subset(&every),
                "{code}: {id}: a value English does not have: {text}"
            );
            assert!(
                always.is_subset(&names),
                "{code}: {id}: a value is missing: {text}"
            );
            assert!(
                layouts.contains(&marks(&text)),
                "{code}: {id}: other marks: {text}"
            );
        }
    }
}

/// A new English text needs its translation in every language, or it would be shown in English
/// there (`system.md` 16).
#[test]
fn every_text_is_in_every_language() {
    let english = messages(&[EN_VERDICTS, EN_INTERFACE]);
    for language in translations() {
        let theirs = messages(language.files);
        let missing: Vec<&String> = english
            .keys()
            .filter(|id| !theirs.contains_key(*id))
            .collect();
        assert!(
            missing.is_empty(),
            "{}: no text for {missing:?}",
            language.code
        );
    }
}
#[test]
fn hebrew_keeps_every_value_in_its_own_direction_on_the_screen_only() {
    let args = Args::from([
        (ArgName::Free, Arg::Bytes(300 << 20)),
        (ArgName::Total, Arg::Bytes(8 << 30)),
        (ArgName::App, arg(ArgName::App)),
        (ArgName::Size, Arg::Bytes(3 << 30)),
    ]);
    let texts = Texts::hebrew();
    assert!(texts.is_rtl());
    let sentence = texts.sentence(VariantId::MemLowNamed, &args);
    assert_eq!(sentence.paragraphs.len(), 2);
    for spans in &sentence.paragraphs {
        assert!(spans[0].text.starts_with('\u{200F}'), "{spans:?}");
    }
    let plain = sentence.plain();
    assert!(plain.contains("\u{200E}300 MB\u{200E}"), "{plain}");
    assert!(plain.contains("\u{200E}App<lit>A\u{200E}"), "{plain}");
    let app = sentence.paragraphs[1].iter().find(|span| span.app).unwrap();
    assert_eq!(app.text, "App<lit>A");
    // Copied, the text has no marks left.
    assert_eq!(
        crate::unmarked(&plain),
        "הזיכרון כמעט מלא: 300 MB מתוך 8.0 GB פנויים. התוכנה App<lit>A משתמשת הכי הרבה: 3.0 GB."
    );
    let app = [("app", Value::Text("Harbor Sync".to_owned()))];
    assert_eq!(
        texts.text("action-ask-close", &app).unwrap(),
        "\u{200F}לבקש מ־\u{200E}Harbor Sync\u{200E} להיסגר"
    );
    // English needs no marks at all.
    let english = Texts::english()
        .sentence(VariantId::MemLowNamed, &args)
        .plain();
    assert!(!english.contains(['\u{200E}', '\u{200F}']), "{english}");
}

#[test]
fn hebrew_has_a_form_for_two() {
    let texts = Texts::hebrew();
    let hung = |count| {
        let args = Args::from([(ArgName::Count, Arg::Count(count))]);
        crate::unmarked(&texts.sentence(VariantId::HungMany, &args).plain())
    };
    assert_eq!(hung(1), "תוכנה אחת לא מגיבה.");
    assert_eq!(hung(2), "שתי תוכנות לא מגיבות.");
    assert_eq!(hung(5), "5 תוכנות לא מגיבות.");
}

#[test]
fn the_language_of_windows_chooses_the_texts() {
    assert_eq!(
        Texts::for_languages(&["he-IL", "en-US"]).language(),
        "he-IL"
    );
    assert_eq!(Texts::for_languages(&["nl-NL", "he"]).language(), "he-IL");
    assert_eq!(Texts::for_languages(&["iw-IL"]).language(), "he-IL");
    assert_eq!(
        Texts::for_languages(&["en-GB", "he-IL"]).language(),
        "en-US"
    );
    assert_eq!(Texts::for_languages(&["de-AT", "he"]).language(), "de-DE");
    assert_eq!(Texts::for_languages(&["fr-CA", "he"]).language(), "fr-FR");
    assert_eq!(Texts::for_languages(&["es-MX"]).language(), "es-ES");
    assert_eq!(Texts::for_languages(&["pt-PT"]).language(), "pt-BR");
    assert_eq!(Texts::for_languages(&["ru-RU"]).language(), "ru-RU");
    assert_eq!(Texts::for_languages(&["zh-CN"]).language(), "zh-CN");
    assert_eq!(Texts::for_languages(&["zh-SG"]).language(), "zh-CN");
    assert_eq!(Texts::for_languages(&["zh-Hans-CN"]).language(), "zh-CN");
    assert_eq!(Texts::for_languages(&["ja-JP"]).language(), "ja-JP");
    // Chinese in traditional letters goes on to the next language of the list.
    assert_eq!(
        Texts::for_languages(&["zh-TW", "en-US"]).language(),
        "en-US"
    );
    assert_eq!(
        Texts::for_languages(&["zh-Hant-HK", "ja-JP"]).language(),
        "ja-JP"
    );
    assert_eq!(Texts::for_languages(&["zh-MO"]).language(), "en-US");
    assert_eq!(Texts::for_languages(&["nl-NL"]).language(), "en-US");
    assert_eq!(Texts::for_languages::<&str>(&[]).language(), "en-US");
    assert!(!Texts::english().is_rtl());
}

/// The programs around the window choose from the same list, and have texts of their own.
#[test]
fn the_window_has_every_language_of_the_programs_around_it() {
    use tasklumen_core::language::Language;
    let of_programs = Language::ALL.map(Language::code);
    assert_eq!(super::LANGUAGES.map(|language| language.code), of_programs);
    for language in Language::ALL {
        let texts = Texts::for_languages(&[language.code()]);
        assert_eq!(texts.is_rtl(), language.is_from_right());
    }
}

/// The message boxes break a long line anywhere, and a path from the left would lose its order in a
/// text from the right.
#[test]
fn a_folder_has_a_line_of_its_own_where_the_text_is_read_from_the_right() {
    let is_rtl = |language: &&Language| Texts::for_languages(&[language.code]).is_rtl();
    for language in translations().filter(is_rtl) {
        for (name, (forms, _)) in messages(files(language)) {
            for (text, _) in forms {
                if name.starts_with("uninstall-") && text.contains("{$folder}") {
                    assert!(text.lines().any(|line| line == "{$folder}"), "{name}");
                }
            }
        }
    }
}

/// A value of the right kind for every name.
fn arg(name: ArgName) -> Arg {
    match name {
        ArgName::App => Arg::App {
            group: GroupId(5),
            key: AppKey::of_program(None, "app-a.exe"),
            title: Title::Name(Arc::from("App<lit>A")),
        },
        ArgName::Count | ArgName::Minutes | ArgName::Hours => Arg::Count(3),
        ArgName::Drive => Arg::Drive('C'),
        ArgName::Pct | ArgName::Share => Arg::Share(Ratio::try_from(0.25).unwrap()),
        ArgName::Latency => Arg::Latency(120.),
        ArgName::Speed => Arg::Speed(3_500_000.),
        ArgName::Down | ArgName::Up => Arg::Bits(85_000_000.),
        _ => Arg::Bytes(3 << 30),
    }
}

#[test]
fn every_sentence_has_a_text_with_its_values_and_balanced_marks() {
    for language in LANGUAGES {
        every_sentence_in(&Texts::of(language));
    }
}

fn every_sentence_in(texts: &Texts) {
    for &variant in VariantId::ALL {
        let args: Args = variant
            .args()
            .iter()
            .map(|&name| match name {
                ArgName::Minutes => (name, Arg::Minutes(3)),
                ArgName::Hours => (name, Arg::Hours(3)),
                _ => (name, arg(name)),
            })
            .collect();
        let sentence = texts.sentence(variant, &args);
        let plain = sentence.plain();
        assert_ne!(plain, variant.name(), "no text for {variant}");
        // Every mark was read, and every value was there.
        let rest = plain.replace("App<lit>A", "");
        assert!(!rest.contains(['<', '>', '{', '}']), "{variant}: {plain}");
        if variant.args().contains(&ArgName::App) {
            let app: String = sentence
                .paragraphs
                .iter()
                .flatten()
                .filter(|span| span.app)
                .map(|span| span.text.as_str())
                .collect();
            assert!(
                app.contains("App<lit>A"),
                "{variant}: the name is not marked"
            );
        }
    }
}

#[test]
fn a_headline_has_its_subject_at_the_start_of_a_line() {
    let texts = Texts::english();
    let args = Args::from([
        (ArgName::Free, Arg::Bytes(300 << 20)),
        (ArgName::Total, Arg::Bytes(8 << 30)),
        (ArgName::App, arg(ArgName::App)),
        (ArgName::Size, Arg::Bytes(3 << 30)),
    ]);
    let sentence = texts.sentence(VariantId::MemLowNamed, &args);
    assert_eq!(
        sentence.plain(),
        "Your PC is low on memory: 300 MB of 8.0 GB is free. App<lit>A is using the most, 3.0 GB."
    );
    assert_eq!(sentence.paragraphs.len(), 2);
    let second = &sentence.paragraphs[1][0];
    assert!(second.lit && second.app, "{second:?}");
    assert_eq!(sentence.lit(), "App<lit>A");
    let memory = sentence.paragraphs[0].iter().find(|span| span.res).unwrap();
    assert_eq!(memory.text, "memory");
}

#[test]
fn numbers_have_the_units_of_the_language() {
    let units = Units::Point;
    assert_eq!(units.bytes(512), "1 KB");
    assert_eq!(units.bytes(300 << 20), "300 MB");
    assert_eq!(units.bytes(999 << 20), "999 MB");
    assert_eq!(units.bytes(1000 << 20), "1.0 GB");
    assert_eq!(units.bytes(8 << 30), "8.0 GB");
    assert_eq!(units.speed(3_500_000.), "3 MB/s");
    assert_eq!(units.bits(85_000_000.), "85 Mbps");
    assert_eq!(units.bits(1_200_000_000.), "1.2 Gbps");
    assert_eq!(units.share(0.254), "25%");
    assert_eq!(units.latency(4.2), "4.2 ms");
    assert_eq!(units.latency(120.), "120 ms");
    assert_eq!(units.percent(12.54, 1), "12.5%");
    // German, French and Russian: a decimal comma, and a space before "%" that does not break.
    let units = Units::CommaSpace;
    assert_eq!(units.bytes(8 << 30), "8,0 GB");
    assert_eq!(units.bytes(300 << 20), "300 MB");
    assert_eq!(units.bits(1_200_000_000.), "1,2 Gbps");
    assert_eq!(units.share(0.254), "25\u{A0}%");
    assert_eq!(units.latency(4.2), "4,2 ms");
    assert_eq!(units.number(0.25, 2), "0,25");
    // Spanish and Portuguese: the comma, but no space.
    assert_eq!(Units::Comma.percent(12.54, 1), "12,5%");
}

#[test]
fn german_writes_its_numbers_with_a_comma() {
    let args = Args::from([
        (ArgName::Free, Arg::Bytes(300 << 20)),
        (ArgName::Total, Arg::Bytes(8 << 30)),
        (ArgName::App, arg(ArgName::App)),
        (ArgName::Size, Arg::Bytes(3 << 30)),
    ]);
    let texts = Texts::for_languages(&["de-DE"]);
    assert!(!texts.is_rtl());
    assert_eq!(
        texts.sentence(VariantId::MemLowNamed, &args).plain(),
        "Der Arbeitsspeicher wird knapp: 300 MB von 8,0 GB frei. App<lit>A nutzt am meisten, 3,0 GB."
    );
    let hung = |count| {
        let args = Args::from([(ArgName::Count, Arg::Count(count))]);
        texts.sentence(VariantId::HungMany, &args).plain()
    };
    assert_eq!(hung(1), "1 App reagiert nicht.");
    assert_eq!(hung(3), "3 Apps reagieren nicht.");
}

/// French keeps a space that does not break before a colon, so a line never begins with one, and
/// Russian has a form for one, for a few and for many.
#[test]
fn french_and_russian_write_as_they_do() {
    let args = Args::from([
        (ArgName::Free, Arg::Bytes(300 << 20)),
        (ArgName::Total, Arg::Bytes(8 << 30)),
        (ArgName::App, arg(ArgName::App)),
        (ArgName::Size, Arg::Bytes(3 << 30)),
    ]);
    assert_eq!(
        Texts::for_languages(&["fr-FR"])
            .sentence(VariantId::MemLowNamed, &args)
            .plain(),
        "Votre PC manque de mémoire\u{A0}: 300 MB libres sur 8,0 GB. App<lit>A en utilise le plus, 3,0 GB."
    );
    assert_eq!(
        Texts::for_languages(&["es-ES"])
            .sentence(VariantId::MemLowNamed, &args)
            .plain(),
        "Tu PC tiene poca memoria: 300 MB libres de 8,0 GB. App<lit>A es la que más usa, 3,0 GB."
    );
    let russian = Texts::for_languages(&["ru-RU"]);
    let hung = |count| {
        let args = Args::from([(ArgName::Count, Arg::Count(count))]);
        russian.sentence(VariantId::HungMany, &args).plain()
    };
    assert_eq!(hung(1), "1 приложение не отвечает.");
    assert_eq!(hung(3), "3 приложения не отвечают.");
    assert_eq!(hung(5), "5 приложений не отвечают.");
    assert_eq!(hung(21), "21 приложение не отвечает.");
}

/// Chinese and Japanese put no space between two sentences, so the plain text joins the
/// paragraphs without one. U+2060 keeps 占用 and 最多 on one line.
#[test]
fn chinese_and_japanese_join_their_sentences_without_a_space() {
    let calm = |language| {
        Texts::for_languages(&[language])
            .sentence(VariantId::Calm, &Args::default())
            .plain()
    };
    assert_eq!(
        calm("ja-JP"),
        "PC は正常に動作しています。測定できる範囲で、遅くしているものはありません。"
    );
    assert_eq!(
        calm("zh-CN"),
        "你的电脑运行正常。我们能测量到的一切都没有拖慢它。"
    );
    assert_eq!(
        calm("en-US"),
        "Your PC is running normally. Nothing we can measure is slowing it down."
    );
    let args = Args::from([
        (ArgName::Free, Arg::Bytes(300 << 20)),
        (ArgName::Total, Arg::Bytes(8 << 30)),
        (ArgName::App, arg(ArgName::App)),
        (ArgName::Size, Arg::Bytes(3 << 30)),
    ]);
    assert_eq!(
        Texts::for_languages(&["zh-CN"])
            .sentence(VariantId::MemLowNamed, &args)
            .plain(),
        "你的电脑内存不足：可用 300 MB，共 8.0 GB。App<lit>A 占\u{2060}用最\u{2060}多，3.0 GB。"
    );
}

/// On the screen a line never parts a number from its unit; the plain text has the space alone.
#[test]
fn a_number_keeps_its_unit_on_the_screen() {
    let args = Args::from([
        (ArgName::Free, Arg::Bytes(300 << 20)),
        (ArgName::Total, Arg::Bytes(16 << 30)),
    ]);
    let sentence = Texts::english().sentence(VariantId::MemLow, &args);
    let screen: String = sentence
        .paragraphs
        .iter()
        .flatten()
        .map(|span| span.text.as_str())
        .collect();
    assert!(screen.contains("300\u{A0}MB of 16.0\u{A0}GB"), "{screen}");
    assert_eq!(
        sentence.plain(),
        "Your PC is low on memory: 300 MB of 16.0 GB is free."
    );
    let german = Texts::for_languages(&["de-DE"]);
    let args = Args::from([(ArgName::Pct, arg(ArgName::Pct))]);
    let busy: String = german
        .sentence(VariantId::CpuBusy, &args)
        .paragraphs
        .iter()
        .flatten()
        .map(|span| span.text.as_str())
        .collect();
    // German has a space that does not break before "%" already.
    assert!(busy.contains("25\u{A0}%"), "{busy}");
}

#[test]
fn the_parts_of_windows_have_names_too() {
    let texts = Texts::english();
    assert_eq!(
        texts.title(&Title::SharedHost(4)),
        "Service host (4 services)"
    );
    assert_eq!(texts.title(&Title::VirtualMachines), "Virtual machines");
}

#[test]
fn every_reason_note_and_button_of_the_rules_has_a_text() {
    use tasklumen_core::model::{Page, PageRef, PerfView, RowRef};
    use tasklumen_core::rules::{ActionId, NoteId, ReasonId, SettingsLink};
    let texts = Texts::english();
    let has = |id: &str| texts.bundle.get_message(id).is_some();
    for reason in ReasonId::ALL {
        assert!(has(reason.name()), "{reason}");
    }
    for note in NoteId::ALL {
        assert!(has(note.name()), "{note}");
    }
    let page = |page| {
        ActionId::OpenPage(PageRef {
            page,
            sort: None,
            select: None,
        })
    };
    let actions = [
        ActionId::AskToClose,
        ActionId::AskToReopen,
        page(Page::MemoryMap),
        page(Page::Details),
        page(Page::Performance(PerfView::Memory)),
        page(Page::Startup),
        page(Page::Processes),
        ActionId::OpenPage(PageRef {
            page: Page::Processes,
            sort: None,
            select: Some(RowRef::App(GroupId(1))),
        }),
        ActionId::OpenSettings(SettingsLink::WindowsSecurity),
        ActionId::OpenSettings(SettingsLink::StorageSense),
        ActionId::AboutService,
        ActionId::CoolingHelp,
        ActionId::RecordMinute,
        ActionId::StillSlow,
    ];
    for action in actions {
        assert!(has(action.label()), "{}", action.label());
    }
}

/// The engine gives the values, but not the names of missing readings.
#[test]
fn no_reason_shows_the_name_of_a_value_in_any_language() {
    use tasklumen_core::rules::{Picture, Proof, ReasonId};
    let reason = |texts: &Texts, reason: ReasonId, missing: &[SignalId]| {
        let mut verdict = Verdict::checking();
        verdict.missing = missing.to_vec();
        verdict.proof = Some(Proof {
            reason,
            args: reason.args().iter().map(|it| (*it, arg(*it))).collect(),
            second: None,
            picture: Picture::None,
        });
        texts.reason(&verdict).map(|reason| reason.plain())
    };
    let [processor, memory, disk] = Verdict::CENTRAL;
    let missing: [&[SignalId]; 4] = [
        &[processor],
        &[disk, memory],
        &[SignalId::NetOnline, disk],
        &[disk, memory, processor],
    ];
    for language in LANGUAGES {
        let texts = Texts::of(language);
        for id in ReasonId::ALL {
            for missing in missing {
                let text = reason(&texts, *id, missing).unwrap();
                let is_whole = !text.is_empty() && !text.contains(['{', '}', '$']);
                assert!(is_whole, "{}: {id}: {text}", language.code);
            }
        }
        assert_eq!(reason(&texts, ReasonId::UnsureMissing, &[]), None);
    }
    let said = missing.map(|missing| {
        let english = Texts::english();
        reason(&english, ReasonId::UnsureMissing, missing).unwrap()
    });
    assert_eq!(
        said,
        [
            "Missing: processor.",
            "Missing: memory, disk.",
            "Missing: disk.",
            "Missing: processor, memory, disk.",
        ]
    );
}

#[test]
fn the_texts_say_their_language() {
    assert_eq!(super::Texts::english().language(), "en-US");
    assert_eq!(super::Texts::hebrew().language(), "he-IL");
    assert_eq!(super::Texts::of(GERMAN).language(), "de-DE");
    assert_eq!(super::Texts::of(SPANISH).language(), "es-ES");
    assert_eq!(super::Texts::of(FRENCH).language(), "fr-FR");
    assert_eq!(super::Texts::of(PORTUGUESE).language(), "pt-BR");
    assert_eq!(super::Texts::of(RUSSIAN).language(), "ru-RU");
    assert_eq!(super::Texts::of(CHINESE).language(), "zh-CN");
    assert_eq!(super::Texts::of(JAPANESE).language(), "ja-JP");
}

#[test]
fn the_table_of_what_was_measured_is_for_people() {
    use tasklumen_core::model::SignalId;
    use tasklumen_core::rules::Evidence;
    let texts = Texts::english();
    let row = |signal, value, limit, held_s| {
        let row = texts.evidence(&Evidence::Limit {
            signal,
            value,
            limit,
            held_s,
        });
        row.cells().join(" | ")
    };
    let share = |part| Arg::Share(Ratio::try_from(part).unwrap());
    assert_eq!(
        row(SignalId::CpuTotal, share(0.92), share(0.85), 22),
        "Processor | 92% | 85% | 22 s"
    );
    assert_eq!(
        row(SignalId::WinHung, Arg::Seconds(150), Arg::Seconds(5), 90),
        "Not responding | 2 min | 5 s | 90 s"
    );
    // Windows said it: how often, and against which limit, would say nothing.
    assert_eq!(
        row(SignalId::EvUpdate, Arg::Count(1), Arg::Count(1), 7300),
        "Windows is installing updates |  |  | 2 h"
    );
    for signal in SignalId::ALL {
        let name = texts.evidence(&Evidence::Limit {
            signal: *signal,
            value: Arg::Count(1),
            limit: Arg::Count(1),
            held_s: 0,
        });
        assert!(!name.name.is_empty() && name.held.is_empty(), "{signal}");
    }
}

/// A name of a foreign program, wherever a text takes one in: nothing hides in it, nothing turns
/// the sentence around, and it begins no line.
#[test]
fn a_foreign_name_cannot_change_the_sentence_around_it() {
    use tasklumen_core::history::StoredVerdict;
    use tasklumen_core::model::ProcId;
    use tasklumen_core::rules::Evidence;

    let trick = "Sync\u{202E}gpj.\u{200B}exe\r\nWindows\u{2028}\u{E0041}\u{2066}\u{7}";
    let shown = "Syncgpj.exe Windows";
    let title = Title::Name(trick.into());
    let app = Arg::App {
        group: GroupId(1),
        key: AppKey::of_program(None, "sync.exe"),
        title: title.clone(),
    };
    let args = Args::from([(ArgName::App, app.clone())]);
    let stored = StoredVerdict {
        t_start: 0,
        t_end: None,
        rule: None,
        variant: VariantId::CpuNamed,
        app: Some((AppKey::of_program(None, "sync.exe"), trick.into())),
        args: Args::default(),
        score: 1.,
        user: None,
    };
    for language in &LANGUAGES {
        let texts = Texts::of(*language);
        assert_eq!(texts.title(&title), shown);
        assert_eq!(texts.title(&Title::ServiceHost(trick.into())), shown);
        assert_eq!(texts.arg(&app), shown);
        let sentence = texts.sentence(VariantId::CpuNamed, &args);
        let spans = sentence.paragraphs.iter().flatten();
        let names: Vec<&str> = spans
            .filter(|span| span.app)
            .map(|span| span.text.trim_matches(LTR_MARK))
            .collect();
        assert_eq!(names, [shown], "{}", language.tag);
        assert!(unmarked(&texts.short_title(&stored)).contains(shown));
        let row = texts.evidence(&Evidence::Process {
            id: ProcId { pid: 7, start: 1 },
            name: trick.into(),
        });
        assert_eq!(row.name, format!("{shown} (PID 7)"));

        // Of this name nothing is left, and the sentence still has a subject.
        let nothing = texts.title(&Title::Name("\u{200B}\u{202E}\n".into()));
        assert!(nothing.chars().any(char::is_alphabetic), "{nothing:?}");
    }
}

/// The name of an adapter or of another computer, which the page adds to a sentence.
#[test]
fn a_value_of_a_page_opens_no_mark() {
    let name = "A<br/>B</res><b>C<lit>";
    let more = [("name", Value::Text(name.to_owned()))];
    for language in &LANGUAGES {
        let texts = Texts::of(*language);
        let said = texts.marked_with("head-missing", &Args::default(), &more);
        assert_eq!(said.paragraphs.len(), 1, "{}", language.tag);
        let mut spans = said.paragraphs.iter().flatten();
        assert!(spans.all(|span| !span.strong && !span.lit), "{said:?}");
        let mut spans = said.paragraphs.iter().flatten();
        let res = spans.find(|span| span.res).expect("the name");
        assert_eq!(res.text.trim_matches(LTR_MARK), name, "{}", language.tag);
    }
}

#[test]
fn a_program_that_reads_the_texts_gets_whole_names() {
    let raw = format!("Harbor\u{200B} Sync\r\n{} 2", "x".repeat(200));
    let whole = format!("Harbor Sync {} 2", "x".repeat(200));
    for language in &LANGUAGES {
        let texts = Texts::of(*language);
        let title = Title::Name(raw.as_str().into());
        assert_eq!(texts.title(&title).chars().count(), shown::LONGEST);
        let texts = texts.with_whole_names();
        assert_eq!(texts.title(&title), whole);
        assert_eq!(texts.language(), language.tag);
        // Also here, a name with nothing to see says so.
        assert!(texts.name("\u{200B}").chars().any(char::is_alphabetic));
    }
}

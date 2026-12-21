use super::*;
use fluent_syntax::{ast, parser};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use tasklumen_core::model::{AppKey, GroupId, Ratio};
use tasklumen_core::rules::ArgName;

#[test]
fn every_file_parses_and_names_each_message_once() {
    for language in [[EN_VERDICTS, EN_INTERFACE], [HE_VERDICTS, HE_INTERFACE]] {
        let mut names = BTreeSet::new();
        for text in language {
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
fn hebrew_says_it_with_the_same_values_and_marks_in_every_form() {
    let english = messages(&[EN_VERDICTS, EN_INTERFACE]);
    for (id, (forms, selectors)) in messages(&[HE_VERDICTS, HE_INTERFACE]) {
        let Some((theirs, _)) = english.get(&id) else {
            panic!("{id} is not in English");
        };
        let every: BTreeSet<String> = theirs.iter().flat_map(|(_, names)| names.clone()).collect();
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
                "{id}: a value English does not have: {text}"
            );
            assert!(always.is_subset(&names), "{id}: a value is missing: {text}");
            assert!(layouts.contains(&marks(&text)), "{id}: other marks: {text}");
        }
    }
}

#[test]
fn every_sentence_reason_and_button_is_in_hebrew() {
    let hebrew = messages(&[HE_VERDICTS]);
    let missing: Vec<String> = messages(&[EN_VERDICTS])
        .into_keys()
        .filter(|id| !hebrew.contains_key(id))
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
    // The texts of the interface follow; until then they are shown in English. The list only gets
    // shorter.
    let hebrew = messages(&[HE_INTERFACE]);
    let missing = messages(&[EN_INTERFACE])
        .into_keys()
        .filter(|id| !hebrew.contains_key(id))
        .count();
    assert!(
        missing <= 523,
        "{missing} texts of the interface have no Hebrew"
    );
}

#[test]
fn a_text_without_hebrew_yet_is_shown_as_in_english() {
    let (english, hebrew) = (Texts::english(), Texts::hebrew());
    let translated = messages(&[HE_VERDICTS, HE_INTERFACE]);
    for id in messages(&[EN_INTERFACE]).into_keys() {
        if !translated.contains_key(&id) {
            assert_eq!(hebrew.text(&id, &[]), english.text(&id, &[]), "{id}");
        }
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
    assert_eq!(Texts::for_languages(&["fr-FR", "he"]).language(), "he-IL");
    assert_eq!(Texts::for_languages(&["iw-IL"]).language(), "he-IL");
    assert_eq!(
        Texts::for_languages(&["en-GB", "he-IL"]).language(),
        "en-US"
    );
    assert_eq!(Texts::for_languages(&["de-DE"]).language(), "en-US");
    assert_eq!(Texts::for_languages::<&str>(&[]).language(), "en-US");
    assert!(!Texts::english().is_rtl());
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
    for texts in [Texts::english(), Texts::hebrew()] {
        every_sentence_in(&texts);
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
    let units = Units::English;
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

#[test]
fn the_texts_say_their_language() {
    assert_eq!(super::Texts::english().language(), "en-US");
    assert_eq!(super::Texts::hebrew().language(), "he-IL");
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

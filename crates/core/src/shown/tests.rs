use super::*;
use proptest::prelude::*;

#[test]
fn an_ordinary_name_stays_as_it_is_without_a_copy() {
    for raw in [
        "Northwind Browser",
        "svchost.exe",
        "C++ (x64) ~ [1]",
        "a",
        "",
    ] {
        assert!(
            matches!(name(raw), Cow::Borrowed(same) if same == raw),
            "{raw}"
        );
    }
    let raw = "x".repeat(LONGEST);
    assert!(matches!(name(&raw), Cow::Borrowed(_)));
}

#[test]
fn what_nobody_sees_or_what_turns_the_text_is_left_out() {
    for (raw, shown) in [
        // "exe.gpj" that reads as "jpg.exe".
        ("photo\u{202E}gpj.exe", "photogpj.exe"),
        ("\u{2066}a\u{2069}\u{200F}b\u{200E}\u{61C}", "ab"),
        ("Sync\u{200B}\u{2060}\u{FEFF}\u{AD}er", "Syncer"),
        // Letters of the tags, which only a program reads.
        ("Sync\u{E0049}\u{E0067}\u{E006E}", "Sync"),
        ("a\u{0}\u{1B}[2J\u{7}\u{9B}b", "a[2Jb"),
        // The marks that a text of ours is made with.
        ("a\u{E000}\u{E001}b\u{E004}", "ab"),
        ("a\u{FFF9}b\u{FFFB}\u{FFFE}\u{10FFFF}", "ab"),
        ("\u{200B}\u{202E} \u{3000}\u{2800}\u{3164}\n", ""),
    ] {
        assert_eq!(name(raw), shown, "{raw:?}");
        assert_eq!(line(raw), shown, "{raw:?}");
    }
}

#[test]
fn a_name_has_one_line_and_single_spaces() {
    for (raw, shown) in [
        ("Sync\r\nPID 4", "Sync PID 4"),
        ("a\u{2028}b\u{2029}c\u{85}d\te", "a b c d e"),
        ("  Harbor \u{3000}\u{2003} Sync ", "Harbor Sync"),
        ("a \u{200B} \u{202E} b", "a b"),
        // A space that does not break stays one.
        ("16\u{A0}% \u{A0}", "16\u{A0}%"),
    ] {
        assert_eq!(name(raw), shown, "{raw:?}");
    }
}

#[test]
fn names_of_every_script_stay_as_they_are() {
    for raw in [
        "דפדפן נורת׳ווינד",
        "שָׁלוֹם",
        "متصفح الويب",
        "مُحَمَّد",
        // Persian: a non-joiner between two parts of a word.
        "می\u{200C}خواهم",
        "نرم\u{200C}افزار ۲",
        // Hindi, Marathi, Bengali, Malayalam and Sinhala: a joiner or a non-joiner after a virama.
        "हिन्दी",
        "क्\u{200D}ष",
        "क्\u{200C}ष",
        "র\u{200D}্যাম",
        "ന്\u{200D}",
        "ශ්\u{200D}රී ලංකා",
        "ภาษาไทย",
        "ខ្មែរ",
        "ᠮᠣᠩᠭᠣᠯ\u{180B}",
        "微信",
        "メモ帳",
        "한국어 메모",
        "Čeština, Tiếng Việt, Ελλάδα",
        "e\u{301}te\u{301}",
        // Emoji: with a variation selector, a skin tone, joined, on a key, and a flag.
        "❤\u{FE0F}",
        "☎\u{FE0E}",
        "👍🏽",
        "👩\u{200D}💻",
        "👩🏽\u{200D}🚀",
        "❤\u{FE0F}\u{200D}🔥",
        "👨\u{200D}👩\u{200D}👧\u{200D}👦",
        "🏃\u{200D}♀\u{FE0F}",
        "1\u{FE0F}\u{20E3}",
        "🇮🇱",
    ] {
        assert_eq!(name(raw), raw, "{raw:?}");
        assert_eq!(line(raw), raw, "{raw:?}");
    }
}

#[test]
fn a_joiner_where_it_does_nothing_is_left_out() {
    for (raw, shown) in [
        ("a\u{200D}b\u{200C}c", "abc"),
        ("\u{200D}Sync\u{200C}", "Sync"),
        ("می\u{200C}\u{200D}\u{200C}خ", "می\u{200C}خ"),
        ("می\u{200C} خ", "می خ"),
        ("👩\u{200D}", "👩"),
        ("👩\u{200D}a", "👩a"),
        ("1\u{FE0F}2\u{FE0F}", "12"),
        ("a\u{FE0F}\u{FE01}", "a"),
        ("❤\u{FE0F}\u{FE0F}\u{FE0F}", "❤\u{FE0F}"),
        ("葛\u{E0100}", "葛"),
        // Nothing is drawn over the words before the name.
        ("\u{338}\u{301}Sync \u{338}a", "Sync a"),
    ] {
        assert_eq!(name(raw), shown, "{raw:?}");
    }
}

#[test]
fn a_long_name_loses_its_middle() {
    let raw = format!("Harbor Sync {} (part 2).exe", "x".repeat(200));
    let short = name(&raw);
    assert_eq!(short.chars().count(), LONGEST);
    assert!(short.starts_with("Harbor Sync xxx"), "{short}");
    assert!(short.ends_with("xxx (part 2).exe"), "{short}");
    assert_eq!(short.matches('…').count(), 1);
    assert_eq!(line(&raw), raw);
    // A name of 64 characters has all of them, however many bytes they take.
    let raw = "ש".repeat(LONGEST);
    assert_eq!(name(&raw), raw);
    assert_eq!(name(&"ש".repeat(LONGEST + 1)).chars().count(), LONGEST);
}

#[test]
fn a_cut_leaves_letters_whole() {
    let whole = |cluster: &str| {
        for shift in 0..12 {
            let raw = format!("{}{}", "a".repeat(shift), cluster.repeat(100));
            let short = name(&raw);
            let (left, right) = short.split_once('…').expect("a gap");
            let left = left.trim_start_matches('a').replace(cluster, "");
            let right = right.replace(cluster, "");
            assert_eq!((&*left, &*right), ("", ""), "{shift}: {short:?}");
        }
    };
    for cluster in [
        "e\u{301}",
        "👩\u{200D}💻",
        "👍🏽",
        "❤\u{FE0F}",
        "कि",
        "שָׁ",
        // Japanese as a Mac writes it, and in half width, then Thai, Lao and Punjabi.
        "カ\u{3099}",
        "ハ\u{309A}",
        "ｶ\u{FF9E}",
        "น\u{E33}",
        "ນ\u{EB3}",
        "ਕ\u{A70}",
        "ਕ\u{A71}",
    ] {
        whole(cluster);
    }
}

/// Characters that names are made of, and those that they hide with.
fn letters() -> impl Strategy<Value = String> {
    let hard = prop::sample::select(vec![
        ' ',
        '\n',
        'a',
        '1',
        '#',
        '\u{A0}',
        '\u{200B}',
        '\u{200C}',
        '\u{200D}',
        '\u{200E}',
        '\u{202E}',
        '\u{2028}',
        '\u{2066}',
        '\u{FE0E}',
        '\u{FE0F}',
        '\u{20E3}',
        '\u{301}',
        '\u{E0041}',
        '\u{E0100}',
        '\u{E001}',
        'ی',
        'خ',
        'क',
        '\u{94D}',
        '\u{93F}',
        'ש',
        '\u{5B8}',
        '👩',
        '💻',
        '\u{1F3FD}',
        '❤',
        '\u{1F1EE}',
        '\u{1820}',
        '\u{180B}',
        '\u{3164}',
    ]);
    let any = prop_oneof![8 => hard, 1 => any::<char>()];
    prop::collection::vec(any, 0..200).prop_map(|letters| letters.into_iter().collect())
}

proptest! {
    #[test]
    fn nothing_in_a_shown_name_acts_or_hides(raw in letters()) {
        let shown = name(&raw);
        prop_assert!(shown.chars().count() <= LONGEST);
        prop_assert_eq!(shown.trim(), &*shown);
        prop_assert!(!shown.contains("  "));
        for letter in shown.chars() {
            prop_assert!(!letter.is_control());
            let turns = matches!(letter, '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}'
                | '\u{2060}'..='\u{206F}' | '\u{2028}' | '\u{2029}' | '\u{61C}');
            let private = matches!(letter, '\u{E000}'..='\u{F8FF}' | '\u{E0000}'..='\u{10FFFF}');
            prop_assert!(!turns && !private, "{:?}", letter);
        }
        // Never two in a row that have no look of their own.
        let silent = |letter: char| matches!(letter, '\u{200C}' | '\u{200D}');
        let letters: Vec<char> = shown.chars().collect();
        prop_assert!(!letters.windows(2).any(|pair| silent(pair[0]) && silent(pair[1])));
        // What is fit to show is shown as it is.
        prop_assert_eq!(&*name(&shown), &*shown);
        prop_assert_eq!(&*line(&shown), &*shown);
        let whole = line(&raw);
        prop_assert_eq!(&*line(&whole), &*whole);
    }
}

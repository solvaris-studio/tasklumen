//! Everything that setup says to the user, in one place.
//!
//! They are compiled in, without the reader of the files in which the app has its texts: setup runs
//! with administrator rights, so it contains only what it needs.
//!
//! For another language write a file like those below and add it to [`Texts::of`]. Words in braces,
//! such as `{version}`, are filled in later and must stay as they are. What the app has a word for
//! has the same one here: `crates/i18n/texts`.

mod chinese;
mod english;
mod french;
mod german;
mod hebrew;
mod japanese;
mod portuguese;
mod russian;
mod spanish;

use tasklumen_ipc::win::language::{Language, embedded, embedded_message};

macro_rules! texts {
    ($($(#[$about:meta])* $name:ident,)*) => {
        #[derive(Debug)]
        pub struct Texts {
            language: Language,
            $($(#[$about])* pub $name: &'static str,)*
        }

        #[cfg(test)]
        impl Texts {
            fn each(&self) -> Vec<(&'static str, &'static str)> {
                vec![$((stringify!($name), self.$name)),*]
            }
        }
    };
}

texts! {
    /// Above every window.
    title,

    // The first page
    /// `{version}`
    install,
    /// `{installed}`, `{version}`
    update,
    /// `{version}`
    mend,
    about_install,
    /// What an installed copy has and a per-user copy does not.
    about_service,
    about_replacement,
    about_update,
    about_mend,
    privacy,
    for_all,
    for_me,
    for_me_note,
    start_update,
    start_mend,
    /// Below a button that needs one.
    administrator,
    update_check,

    // While it works
    installing,
    updating,
    mending,
    removing,
    replacing,
    copying,
    service,
    launcher,
    closing,
    starting,
    finishing,
    going_back,
    taking_away,
    /// Windows shows it when the user signs out meanwhile.
    stay_on,

    // Questions
    held_open,
    /// `{programs}`, `{file}`
    held_open_by,
    /// `{file}`
    held_open_by_unknown,
    try_again,
    stop,
    other_copy,
    other_copy_text,
    is_closed,
    app_stays,
    app_stays_text,
    wait_longer,
    open_task_manager,
    go_on,
    older,
    /// `{installed}`, `{version}`
    older_text,
    install_older,

    // At the end
    /// `{version}`
    installed,
    in_start_menu,
    close_other_first,
    /// `{version}`
    in_order,
    in_order_text,
    removed,
    /// `{folder}`
    data_stays,
    later,
    /// `{tool}`
    previous_is_gone,
    /// `{tool}`
    other_tool_stays,
    for_all_already,
    for_all_already_text,

    // What did not work
    not_installed,
    not_updated,
    not_mended,
    not_removed,
    not_replaced,
    not_given_back,
    nothing_changed,
    unfinished,
    /// The line that the user can type follows.
    by_hand,
    misuse,
    misuse_text,
    show_details,
    hide_details,

    // Why
    busy,
    no_administrator,
    /// `{message}`
    windows_says,
    /// `{version}`
    journal_of,
    journal_of_unknown,
    /// `{path}`
    not_ours,
    damaged,
    /// `{file}`
    blocked,
    service_is_silent,
    app_stayed,
    no_user,
    not_proven,
    package,
    not_local,
    too_old,
    /// `{installed}`
    newer_is_there,
    step_failed,
    only_installed,
    only_without_administrator,
    safe_mode,
    unusual_path,
    path_filter,
    policy,
    app_locker,
    /// `{tool}`
    other_tool,
}

impl Texts {
    pub fn of(language: Language) -> &'static Self {
        match language {
            Language::English => &english::TEXTS,
            Language::Hebrew => &hebrew::TEXTS,
            Language::German => &german::TEXTS,
            Language::Spanish => &spanish::TEXTS,
            Language::French => &french::TEXTS,
            Language::Portuguese => &portuguese::TEXTS,
            Language::Russian => &russian::TEXTS,
            Language::Chinese => &chinese::TEXTS,
            Language::Japanese => &japanese::TEXTS,
        }
    }

    /// The texts are read from right to left.
    pub fn is_from_right(&self) -> bool {
        self.language.is_from_right()
    }

    /// Puts the values into a text. A value stays as it is, also if it has a name in braces itself.
    pub fn fill(&self, text: &str, values: &[(&str, &str)]) -> String {
        let mut filled = String::new();
        let mut rest = text;
        while let Some((before, after)) = rest.split_once('{') {
            filled.push_str(before);
            let found = after.split_once('}').and_then(|(name, after)| {
                let (_, value) = values.iter().find(|(one, _)| *one == name)?;
                Some((name, *value, after))
            });
            let Some((name, value, after)) = found else {
                filled.push('{');
                rest = after;
                continue;
            };
            filled.push_str(&match name {
                _ if !self.is_from_right() => value.to_owned(),
                "message" => embedded_message(value),
                _ => embedded(value),
            });
            rest = after;
        }
        filled + rest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(text: &str) -> Vec<&str> {
        let parts = text.split('{').skip(1);
        let mut names: Vec<_> = parts.map(|part| part.split('}').next().unwrap()).collect();
        names.sort_unstable();
        names
    }

    /// Every text, with its name and the English one.
    fn all() -> impl Iterator<Item = (Language, &'static str, &'static str, &'static str)> {
        let english = Texts::of(Language::English).each();
        Language::ALL.into_iter().flat_map(move |language| {
            let texts = Texts::of(language).each().into_iter();
            texts
                .zip(english.clone())
                .map(move |((name, text), (_, english))| (language, name, text, english))
        })
    }

    #[test]
    fn every_language_says_the_same() {
        for language in Language::ALL {
            assert_eq!(Texts::of(language).language, language);
        }
        for (language, name, text, english) in all() {
            assert!(!text.is_empty(), "{language:?}: {name}");
            assert_eq!(names(text), names(english), "{language:?}: {name}");
            // A line that was broken in the source, or a word that was forgotten at its end.
            assert!(
                !text.contains("  ") && text.trim() == text,
                "{language:?}: {name}: {text}"
            );
        }
    }

    /// So that no text was forgotten or put into the file of another language. If two languages do
    /// say something with the same words, name the text and both of them here.
    #[test]
    fn no_two_languages_have_the_same_text() {
        const SAME: [(&str, Language, Language); 0] = [];
        for (number, one) in Language::ALL.into_iter().enumerate() {
            for other in Language::ALL.into_iter().skip(number + 1) {
                let texts = Texts::of(one)
                    .each()
                    .into_iter()
                    .zip(Texts::of(other).each());
                for ((name, text), (_, of_other)) in texts {
                    let is_known = SAME.contains(&(name, one, other));
                    assert_eq!(text == of_other, is_known, "{one:?}, {other:?}: {name}");
                }
            }
        }
    }

    #[test]
    fn a_value_with_braces_stays_as_it_is() {
        let texts = Texts::of(Language::English);
        let values = [("programs", "{file} {programs}"), ("file", "{programs}")];
        let filled = texts.fill("{programs}: {file}, {other} {", &values);
        assert_eq!(filled, "{file} {programs}: {programs}, {other} {");
    }

    #[test]
    fn a_message_of_a_hebrew_windows_has_no_marks() {
        let texts = Texts::of(Language::Hebrew);
        let message = "Windows לא יכול לאמת את החתימה.";
        let filled = texts.fill("{message}", &[("message", message)]);
        assert_eq!(filled, message);
        let filled = texts.fill("{message}", &[("message", "Access is denied.")]);
        assert_eq!(filled, "\u{202a}Access is denied.\u{202c}");
    }

    #[test]
    fn every_language_has_its_own_letters() {
        for (language, name, text, _) in all() {
            let hebrew = text.contains(|letter| ('א'..='ת').contains(&letter));
            let cyrillic = text.contains(|letter| ('Ѐ'..='ӿ').contains(&letter));
            let kana = text.contains(|letter| ('ぁ'..='ヿ').contains(&letter));
            let han = text.contains(|letter| ('一'..='鿿').contains(&letter));
            let is_right = match language {
                Language::Hebrew => hebrew && !cyrillic && !kana && !han,
                Language::Russian => cyrillic && !hebrew && !kana && !han,
                Language::Chinese => han && !kana && !hebrew && !cyrillic,
                Language::Japanese => (kana || han) && !hebrew && !cyrillic,
                _ => !hebrew && !cyrillic && !kana && !han,
            };
            assert!(is_right, "{language:?}: {name}: {text}");
        }
    }

    /// So that no line begins with a mark that belongs to the word before it.
    #[test]
    fn a_space_beside_a_french_mark_does_not_break_the_line() {
        for (language, name, text, _) in all() {
            if language == Language::French {
                let breaks = [" :", " ;", " ?", " !", " »", "« "];
                assert!(!breaks.iter().any(|mark| text.contains(mark)), "{name}");
            }
        }
    }

    #[test]
    fn a_path_keeps_its_place() {
        let text = "a {path}.";
        let path = [("path", r"C:\b")];
        for language in Language::ALL {
            let filled = Texts::of(language).fill(text, &path);
            if language.is_from_right() {
                assert_eq!(filled, "a \u{202a}C:\\b\u{202c}.");
            } else {
                assert_eq!(filled, r"a C:\b.");
            }
        }
        // A long line breaks anywhere, and the rest of a path would lose its order there.
        for (language, name, text, _) in all() {
            for path in ["{path}", "{folder}", "{tool}"] {
                if language.is_from_right() && text.contains(path) {
                    assert!(text.lines().any(|line| line == path), "{name}");
                }
            }
        }
    }
}

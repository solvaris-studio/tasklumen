//! Values as a screen reader says them: "4.10 gigabytes", not "GB" read letter by letter
//! (`system.md` 15). The screen and the ear get the same number, because the words are made from
//! what is written.

use tasklumen_core::model::Why;
use tasklumen_i18n::{Texts, Value};

/// "Stop, Print Spooler": two parts with a pause between them.
pub(crate) fn both(texts: &Texts, first: &str, second: &str) -> String {
    let part = |words: &str| Value::Text(words.to_owned());
    texts
        .text(
            "a11y-reading",
            &[("resource", part(first)), ("value", part(second))],
        )
        .unwrap_or_else(|| format!("{first}, {second}"))
}

/// All of these with a pause between them. `None`: there are none.
pub(crate) fn all(texts: &Texts, parts: impl IntoIterator<Item = String>) -> Option<String> {
    parts
        .into_iter()
        .filter(|part| !part.is_empty())
        .reduce(|said, part| both(texts, &said, &part))
}

/// A number with its unit in words: "0.3 MB/s" becomes "0.3 megabytes per second". What has no
/// unit stays as it is.
pub(crate) fn aloud(texts: &Texts, written: &str) -> String {
    let digits = |letter: char| letter.is_ascii_digit() || letter == '.' || letter == ',';
    let end = written
        .find(|letter| !digits(letter))
        .unwrap_or(written.len());
    let (number, unit) = written.split_at(end);
    let (unit, rate) = match unit.trim() {
        "%" => ("a11y-percent", false),
        "KB" => ("a11y-kilobytes", false),
        "MB" => ("a11y-megabytes", false),
        "GB" => ("a11y-gigabytes", false),
        "KB/s" => ("a11y-kilobytes", true),
        "MB/s" => ("a11y-megabytes", true),
        "GB/s" => ("a11y-gigabytes", true),
        "Kbps" => ("a11y-kilobits", true),
        "Mbps" => ("a11y-megabits", true),
        "Gbps" => ("a11y-gigabits", true),
        _ => return written.to_owned(),
    };
    if number.replace(',', ".").parse::<f64>().is_err() {
        return written.to_owned();
    }
    // The number chooses the form of the word as it is written: "1 gigabyte", "1.0 gigabytes".
    let count = Value::Written(number.to_owned());
    let value = Value::Text(number.to_owned());
    let said = texts.text(unit, &[("count", count), ("value", value)]);
    let said = match said {
        Some(said) if rate => texts.text("a11y-per-second", &[("value", Value::Text(said))]),
        said => said,
    };
    said.unwrap_or_else(|| written.to_owned())
}

/// A written time without its parts that are 0: "2:00:51" becomes "2 hours, 51 seconds", and "1:05"
/// is an hour and five minutes.
pub(crate) fn time(texts: &Texts, written: &str) -> String {
    let say = |(id, count): (&str, u64)| {
        texts
            .text(id, &[("count", Value::Number(count as f64))])
            .unwrap_or_else(|| count.to_string())
    };
    let parts: Vec<(&str, u64)> = ["a11y-hours", "a11y-minutes", "a11y-seconds"]
        .into_iter()
        .zip(written.split(':').map_while(|part| part.parse().ok()))
        .collect();
    let some = parts.iter().copied().filter(|(_, count)| *count > 0);
    all(texts, some.map(say))
        .or_else(|| parts.last().copied().map(say))
        .unwrap_or_else(|| written.to_owned())
}

/// Some of it could not be read, so the real number may be higher: "At least 4.1 gigabytes".
pub(crate) fn at_least(texts: &Texts, words: String) -> String {
    texts
        .text(
            "missing-partial-title",
            &[("value", Value::Text(words.clone()))],
        )
        .unwrap_or(words)
}

/// What a dash says: "Memory cannot be read, Windows does not allow this".
pub(crate) fn unread(texts: &Texts, name: &str, why: Why) -> String {
    let reason = within(&crate::performance::why(texts, why));
    match why {
        Why::NotSupported | Why::NeedsService | Why::AccessDenied => {
            let reading = Value::Text(name.to_owned());
            let args = [("reading", reading), ("why", Value::Text(reason))];
            texts.text("a11y-missing", &args).unwrap_or_default()
        }
        // These say by themselves that there is no value: "Temperature, measuring".
        Why::NotSampledYet | Why::SourceFailed | Why::Paused => both(texts, name, &reason),
    }
}

/// Words that begin a line, as they stand within one. Names keep their capital.
fn within(words: &str) -> String {
    let mut letters = words.chars();
    match letters.next() {
        Some(first)
            if !["Windows", "Tasklumen"]
                .iter()
                .any(|name| words.starts_with(name)) =>
        {
            first.to_lowercase().chain(letters).collect()
        }
        _ => words.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn units_are_said_in_words() {
        let texts = Texts::english();
        for (written, said) in [
            ("12.5%", "12.5 percent"),
            ("1%", "1 percent"),
            ("4.10 GB", "4.10 gigabytes"),
            ("1 GB", "1 gigabyte"),
            ("1.0 GB", "1.0 gigabytes"),
            ("1.00 GB", "1.00 gigabytes"),
            ("1.0 Mbps", "1.0 megabits per second"),
            ("412 MB", "412 megabytes"),
            ("3 KB", "3 kilobytes"),
            ("0.3 MB/s", "0.3 megabytes per second"),
            ("1 KB/s", "1 kilobyte per second"),
            ("0.1 Mbps", "0.1 megabits per second"),
            ("1.2 Gbps", "1.2 gigabits per second"),
            // No unit, or one that has no word.
            ("0", "0"),
            ("—", "—"),
            ("7 ms", "7 ms"),
        ] {
            assert_eq!(aloud(&texts, written), said, "{written}");
        }
    }

    #[test]
    fn other_languages_use_their_own_words() {
        let german = Texts::for_languages(&["de-DE"]);
        assert_eq!(aloud(&german, "4,10 GB"), "4,10 Gigabyte");
        assert_eq!(aloud(&german, "25\u{A0}%"), "25 Prozent");
        let russian = Texts::for_languages(&["ru-RU"]);
        assert_eq!(aloud(&russian, "1 GB"), "1 гигабайт");
        assert_eq!(aloud(&russian, "2 GB"), "2 гигабайта");
        assert_eq!(aloud(&russian, "5 GB"), "5 гигабайт");
        assert_eq!(aloud(&russian, "4,1 GB"), "4,1 гигабайта");
        assert_eq!(aloud(&russian, "5,0 GB"), "5,0 гигабайта");
        assert_eq!(aloud(&russian, "1,0 GB"), "1,0 гигабайта");
    }

    #[test]
    fn a_time_leaves_out_what_is_nothing() {
        let texts = Texts::english();
        for (written, said) in [
            ("2:04:51", "2 hours, 4 minutes, 51 seconds"),
            ("1:00:01", "1 hour, 1 second"),
            ("0:00:00", "0 seconds"),
            ("1:05", "1 hour, 5 minutes"),
            ("0:00", "0 minutes"),
            ("—", "—"),
        ] {
            assert_eq!(time(&texts, written), said, "{written}");
        }
    }

    #[test]
    fn a_dash_says_what_is_missing_and_why() {
        let texts = Texts::english();
        assert_eq!(
            unread(&texts, "Memory", Why::AccessDenied),
            "Memory cannot be read, Windows does not allow this"
        );
        // A value that comes in a moment is not one that cannot be read.
        assert_eq!(
            unread(&texts, "Memory", Why::NotSampledYet),
            "Memory, measuring"
        );
    }
}

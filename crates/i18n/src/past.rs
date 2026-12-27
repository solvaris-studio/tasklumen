//! How a time of the past is written, and what was found then. The window and the command line say
//! it in the same words.

use crate::{Texts, Value};
use tasklumen_core::{
    history::{GapKind, StoredVerdict},
    rules::VariantId,
};

const MINUTE: i64 = 60;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

/// "14:05", in the time of this PC.
pub fn clock(unix_s: i64, utc_offset_s: i64) -> String {
    let second = (unix_s + utc_offset_s).rem_euclid(DAY);
    format!("{}:{:02}", second / HOUR, second / MINUTE % 60)
}

/// "14:05:09", in the time of this PC.
pub fn clock_with_seconds(unix_s: i64, utc_offset_s: i64) -> String {
    let second = (unix_s + utc_offset_s).rem_euclid(MINUTE);
    format!("{}:{second:02}", clock(unix_s, utc_offset_s))
}

/// The date there: year, month from 1 to 12, and day of the month.
pub fn date(unix_s: i64, utc_offset_s: i64) -> (i64, i64, i64) {
    // The calendar of Howard Hinnant: days since 1970 to a date.
    let days = (unix_s + utc_offset_s).div_euclid(DAY) + 719_468;
    let era = days.div_euclid(146_097);
    let of_era = days - era * 146_097;
    let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted = (5 * of_year + 2) / 153;
    let day = of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 {
        shifted + 3
    } else {
        shifted - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

fn number(value: i64) -> Value {
    Value::Number(value as f64)
}

impl Texts {
    fn known(&self, id: &str, args: &[(&str, Value)]) -> String {
        self.text(id, args).unwrap_or_else(|| id.to_owned())
    }

    /// How long something lasted, short: "45 s", "3 min", "8 h 34 min".
    pub fn short_length(&self, seconds: i64) -> String {
        let seconds = seconds.max(0);
        if seconds < MINUTE {
            return self.known("look-seconds", &[("seconds", number(seconds))]);
        }
        let minutes = (seconds + 30) / MINUTE;
        if minutes < 60 {
            return self.known("look-minutes", &[("minutes", number(minutes))]);
        }
        let args = [
            ("hours", number(minutes / 60)),
            ("minutes", number(minutes % 60)),
        ];
        self.known("look-hours", &args)
    }

    /// The same in words, in the steps of `proof.md` 4: "3 minutes".
    pub fn long_length(&self, seconds: i64) -> String {
        let seconds = seconds.max(0);
        let (id, count) = match seconds {
            0..120 => ("span-seconds", seconds),
            120..7200 => ("span-minutes", (seconds + 30) / MINUTE),
            _ => ("span-hours", (seconds + HOUR / 2) / HOUR),
        };
        self.known(id, &[("count", number(count))])
    }

    /// The day of a time of this PC: "Today", "Yesterday", "17 December".
    pub fn day_name(&self, unix_s: i64, now: i64, utc_offset_s: i64) -> String {
        let day = |time: i64| (time + utc_offset_s).div_euclid(DAY);
        match day(now) - day(unix_s) {
            0 => self.known("history-today", &[]),
            1 => self.known("look-yesterday", &[]),
            _ => self.day_and_month(unix_s, utc_offset_s),
        }
    }

    /// "17 December", in the time of this PC.
    pub fn day_and_month(&self, unix_s: i64, utc_offset_s: i64) -> String {
        let (_, month, day) = date(unix_s, utc_offset_s);
        let args = [
            ("day", Value::Text(day.to_string())),
            ("month", number(month)),
        ];
        self.known("look-date", &args)
    }

    /// "23:18 to 7:52".
    pub fn from_to(&self, from: i64, to: i64, utc_offset_s: i64) -> String {
        let args = [
            ("from", Value::Text(clock(from, utc_offset_s))),
            ("to", Value::Text(clock(to, utc_offset_s))),
        ];
        self.known("look-gap-times", &args)
    }

    /// Why nothing was recorded. `None`: nobody knows.
    pub fn gap(&self, why: Option<GapKind>) -> String {
        let id = match why {
            Some(GapKind::PcOff) => "look-gap-off",
            Some(GapKind::Asleep) => "look-gap-asleep",
            Some(GapKind::Paused) => "look-gap-paused",
            Some(GapKind::NotRunning) => "look-gap-not-running",
            Some(GapKind::ClockSet) | None => "look-gap-unknown",
        };
        self.known(id, &[])
    }

    /// The short title of a finding with its app (`proof.md` 8): "Disk busy: Harbor Sync".
    pub fn short_title(&self, verdict: &StoredVerdict) -> String {
        let what = self
            .marked(verdict.variant.short().name(), &verdict.args)
            .plain();
        let Some((_, app)) = &verdict.app else {
            return what;
        };
        let id = if verdict.variant == VariantId::DiskBusyLikely {
            "short-with-app-likely"
        } else {
            "short-with-app"
        };
        let args = [
            ("what", Value::Text(what.clone())),
            ("app", Value::Text(self.name(app).into_owned())),
        ];
        self.text(id, &args).unwrap_or(what)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths_are_short_in_the_list_and_words_in_the_sentence() {
        let texts = Texts::english();
        let short = |seconds| texts.short_length(seconds);
        assert_eq!(short(45), "45 s");
        assert_eq!(short(3 * MINUTE), "3 min");
        assert_eq!(short(8 * HOUR + 34 * MINUTE), "8 h 34 min");
        assert_eq!(short(2 * HOUR), "2 h");
        let long = |seconds| texts.long_length(seconds);
        assert_eq!(long(45), "45 seconds");
        assert_eq!(long(3 * MINUTE), "3 minutes");
        assert_eq!(long(5 * HOUR), "5 hours");
    }

    #[test]
    fn a_time_is_that_of_this_pc() {
        assert_eq!(clock(1_766_000_000, 2 * HOUR), "21:33");
        assert_eq!(clock_with_seconds(1_766_000_000, 2 * HOUR), "21:33:20");
        assert_eq!(clock(1_766_000_000 - 19 * HOUR, 0), "0:33");
        assert_eq!(date(951_782_400, 0), (2000, 2, 29));
        assert_eq!(date(0, 0), (1970, 1, 1));
        assert_eq!(date(0, -HOUR), (1969, 12, 31));
        let texts = Texts::english();
        let day = |before| texts.day_name(1_766_000_000 - before * DAY, 1_766_000_000, 0);
        assert_eq!(
            [day(0), day(1), day(2)],
            ["Today", "Yesterday", "15 December"]
        );
    }
}

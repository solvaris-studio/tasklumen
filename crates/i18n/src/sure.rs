//! How sure the rules are, in words.

use crate::{Texts, Value};
use tasklumen_core::rules::{Basis, Confidence};

impl Texts {
    /// "Very sure, measured for 45 seconds." Without a confidence: "Measured for 45 seconds."
    pub fn sure(&self, basis: Option<Basis>, confidence: Option<Confidence>) -> Option<String> {
        let level = match confidence {
            Some(Confidence::High) => Some("high"),
            Some(Confidence::Medium) => Some("medium"),
            None => None,
        };
        let (id, count) = match (basis?, level) {
            (Basis::Reported, Some(level)) => (format!("sure-{level}-reported"), None),
            (Basis::Reported, None) => return None,
            (Basis::Measured { s, .. }, level) => {
                let (unit, count) = match s {
                    0..120 => ("seconds", s),
                    120..7200 => ("minutes", s / 60),
                    _ => ("hours", s / 3600),
                };
                let id = match level {
                    Some(level) => format!("sure-{level}-{unit}"),
                    None => format!("measured-{unit}"),
                };
                (id, Some(count))
            }
        };
        let args: Vec<_> = count
            .map(|count| ("count", Value::Number(f64::from(count))))
            .into_iter()
            .collect();
        self.text(&id, &args)
    }
}

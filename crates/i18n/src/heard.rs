//! Words put together for a screen reader, with the marks of the language between them.

use crate::{Texts, Value};

impl Texts {
    /// "12 entries. Northwind Browser, 8.5 GB": what is said before the text itself.
    pub fn head_and_text(&self, head: String, text: String) -> String {
        let args = [("head", Value::Text(head)), ("text", Value::Text(text))];
        self.text("a11y-head", &args).unwrap_or_default()
    }
}

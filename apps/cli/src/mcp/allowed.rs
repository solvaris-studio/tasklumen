//! What the user allows an assistant to read. Nothing, until a switch in Settings is turned on.

use crate::files;
use serde_json::Value;
use std::{fs, io::Read as _};
use tasklumen_ipc::names::file;

/// A larger file is none of ours.
const MOST: u64 = 64 * 1024;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Allowed {
    /// What this PC does now.
    pub(super) now: bool,
    /// Also what was recorded before.
    pub(super) history: bool,
}

impl Allowed {
    /// Read again for each question, so that a switch counts at once. A file that cannot be read
    /// allows nothing.
    pub(super) fn read() -> Self {
        let read = || {
            let mut text = String::new();
            let file = fs::File::open(files::find(file::SETTINGS)?).ok()?;
            let size = file.take(MOST + 1).read_to_string(&mut text).ok()?;
            (size as u64 <= MOST).then_some(text)
        };
        read().map_or_else(Self::default, |text| Self::from_settings(&text))
    }

    pub(super) fn from_settings(text: &str) -> Self {
        let settings: Value = serde_json::from_str(text).unwrap_or_default();
        let is_on = |name: &str| settings["assistants"][name] == true;
        let now = is_on("now");
        Self {
            now,
            history: now && is_on("history"),
        }
    }
}

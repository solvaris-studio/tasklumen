//! "Record one minute": everything that was measured while the PC felt slow. It stays in the memory
//! of the window until the user saves it, and the file says nothing private.

use crate::now::{Block, Button};
use std::{path::Path, sync::Arc, time::Duration};
use tasklumen_core::{
    model::{Snapshot, Statics},
    replay::Recorder,
    rules::ActionId,
};
use tasklumen_i18n::{Texts, Value};

const LENGTH: Duration = Duration::from_secs(60);
/// The name that the dialog of Windows offers.
pub(crate) const FILE: &str = "tasklumen-recording.jsonl";

#[derive(Debug, Default)]
pub(crate) struct Minute {
    /// As it was measured. The private parts go when it is saved.
    taken: Vec<Arc<Snapshot>>,
    stage: Stage,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum Stage {
    #[default]
    Idle,
    Runs,
    /// It has ended, and it is nowhere but here.
    Ready,
    /// The dialog of Windows is open, or the file is being written.
    Saving,
    /// The name of the file.
    Saved(String),
    /// What Windows said.
    Failed(String),
}

impl Minute {
    pub(crate) fn stage(&self) -> &Stage {
        &self.stage
    }

    pub(crate) fn runs(&self) -> bool {
        self.stage == Stage::Runs
    }

    /// Whether a new one can begin without losing one that nobody has saved.
    pub(crate) fn can_begin(&self) -> bool {
        matches!(self.stage, Stage::Idle | Stage::Saved(_))
    }

    /// The first reading is the next one: what was read before can lack what the rules look at.
    pub(crate) fn begin(&mut self) {
        self.taken.clear();
        self.stage = Stage::Runs;
    }

    /// There is a new snapshot. Returns whether this is one for the recording.
    pub(crate) fn news(&mut self, newest: &Arc<Snapshot>) -> bool {
        let is_new = |last: &Arc<Snapshot>| last.seq < newest.seq;
        if !self.runs() || !self.taken.last().is_none_or(is_new) {
            return false;
        }
        self.taken.push(newest.clone());
        if self.length() >= LENGTH || self.taken.len() >= Recorder::MOST_SNAPSHOTS {
            self.stage = Stage::Ready;
        }
        true
    }

    /// Ends it before the minute is over. What is there can be saved.
    pub(crate) fn stop(&mut self) {
        if self.runs() {
            self.stage = if self.taken.is_empty() {
                Stage::Idle
            } else {
                Stage::Ready
            };
        }
    }

    /// Forgets it, or the words about the file.
    pub(crate) fn close(&mut self) {
        *self = Self::default();
    }

    /// What the file is made of, once the user wants one.
    pub(crate) fn save(&mut self) -> Option<Vec<Arc<Snapshot>>> {
        if !matches!(self.stage, Stage::Ready | Stage::Failed(_)) {
            return None;
        }
        self.stage = Stage::Saving;
        Some(self.taken.clone())
    }

    /// How the saving ended. Without a file the recording stays.
    pub(crate) fn saved(&mut self, stage: Stage) {
        if matches!(stage, Stage::Saved(_)) {
            self.taken = Vec::new();
        }
        self.stage = stage;
    }

    fn length(&self) -> Duration {
        match (self.taken.first(), self.taken.last()) {
            (Some(first), Some(last)) => last.at.since(first.at),
            _ => Duration::ZERO,
        }
    }

    /// What the title bar says, and shorter for a narrow window.
    pub(crate) fn words(&self, texts: &Texts) -> Vec<String> {
        let (long, short) = match &self.stage {
            Stage::Idle => return Vec::new(),
            Stage::Runs => ("minute-runs", "minute-runs-short"),
            Stage::Ready => ("minute-ready", "minute-ready-short"),
            Stage::Saving => ("minute-saving", "minute-saving-short"),
            Stage::Saved(_) => ("minute-saved", "minute-saved-short"),
            Stage::Failed(_) => ("minute-failed", "minute-failed-short"),
        };
        let words = [long, short].into_iter();
        words.filter_map(|id| self.text(id, texts)).collect()
    }

    fn text(&self, id: &str, texts: &Texts) -> Option<String> {
        let seconds = Value::Number(self.length().min(LENGTH).as_secs() as f64);
        let mut args = vec![("count", seconds)];
        match &self.stage {
            Stage::Saved(file) => args.push(("file", Value::Text(file.clone()))),
            Stage::Failed(why) => args.push(("why", Value::Text(why.clone()))),
            _ => {}
        }
        texts.text(id, &args)
    }

    /// On Now, the button that began it follows it.
    pub(crate) fn put_into(&self, block: &mut Block, texts: &Texts) {
        let is_ours = |button: &Button| button.action == ActionId::RecordMinute;
        let Some(button) = block.button.as_mut().filter(|button| is_ours(button)) else {
            return;
        };
        let note = match &self.stage {
            Stage::Idle => return,
            Stage::Runs => "minute-note-runs",
            Stage::Ready => "minute-note-ready",
            Stage::Saving => "minute-saving",
            Stage::Saved(_) => "minute-note-saved",
            Stage::Failed(_) => "minute-failed",
        };
        block.note = self.text(note, texts);
        match &self.stage {
            Stage::Ready | Stage::Failed(_) => {
                button.label = texts.text("minute-save-it", &[]).unwrap_or_default();
            }
            Stage::Runs | Stage::Saving => {
                block.button = block.second.take().map(|link| Button {
                    outlined: true,
                    ..link
                });
            }
            Stage::Idle | Stage::Saved(_) => {}
        }
    }
}

/// The recording as a file, without anything private. It takes a moment: never on the thread of the
/// window.
pub(crate) fn file(statics: &Statics, taken: &[Arc<Snapshot>]) -> serde_json::Result<String> {
    let mut recorder = Recorder::default();
    let mut text = String::new();
    for snapshot in taken {
        text.push_str(&recorder.lines(statics, snapshot)?);
    }
    Ok(text)
}

/// Writes it where the user wants it.
pub(crate) fn write(
    path: &Path,
    statics: &Statics,
    taken: &[Arc<Snapshot>],
    save: fn(&Path, &[u8]) -> std::io::Result<()>,
) -> Stage {
    let text = file(statics, taken).map_err(std::io::Error::from);
    match text.and_then(|text| save(path, text.as_bytes())) {
        Ok(()) => Stage::Saved(path.file_name().map_or_else(
            || path.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        )),
        Err(error) => Stage::Failed(error.to_string()),
    }
}

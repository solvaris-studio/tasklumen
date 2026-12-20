//! The setting "update speed", as the window knows it.
//!
//! At "Low" and "Paused" the window keeps a picture of the PC and draws nothing else. It takes the
//! next one when it is time, when the user asks for new numbers, or when a page that opened needs
//! something that the picture does not have.

use crate::{performance::Recent, settings::Row};
use std::{
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};
use tasklumen_core::{
    model::{Mono, Sig, SignalId, Snapshot, Speed, Why},
    rules::{Verdict, VerdictState},
};
use tasklumen_i18n::{Texts, Value};

/// Where the app keeps the speed that the user chose.
pub trait SpeedControl: Send + Sync {
    /// Never [`Speed::Paused`]: a window that stood still goes on when it opens again.
    fn speed(&self) -> Speed;

    fn set_speed(&self, speed: Speed);
}

/// No file for it: in the demo, in a measurement and in tests. It only remembers the choice.
#[derive(Debug, Default)]
pub struct NoSpeed(Mutex<Speed>);

impl SpeedControl for NoSpeed {
    fn speed(&self) -> Speed {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn set_speed(&self, speed: Speed) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = speed;
    }
}

/// The picture that the window keeps at the slow speeds.
#[derive(Debug)]
pub(crate) struct Held {
    picture: Option<Arc<Snapshot>>,
    /// The last minute as it was then, for the charts.
    recent: Recent,
    /// So many of the next snapshots are taken as they come.
    takes: u8,
    /// Until then, one that has what the picture lacks is taken too.
    fills_until: Option<Mono>,
}

impl Held {
    /// The first one has what the thread of the snapshots reads. What the others read at the same
    /// time, such as the graphics cards, can come with the second.
    const TAKES: u8 = 2;
    /// What only one page needs is there after this time at the latest.
    const FILLS: Duration = Duration::from_secs(6);
    /// With "Low" a picture stays at least this long, so that it belongs to the next list of
    /// processes, which comes every 4 seconds.
    const LOW: Duration = Duration::from_millis(3500);
    /// The list of processes does not come. The rest is shown without it.
    const LOW_AT_MOST: Duration = Duration::from_secs(8);

    pub(crate) fn new(picture: Option<Arc<Snapshot>>, recent: Recent) -> Self {
        Self {
            picture,
            recent,
            takes: 0,
            fills_until: None,
        }
    }

    pub(crate) fn picture(&self) -> Option<Arc<Snapshot>> {
        self.picture.clone()
    }

    pub(crate) fn recent(&self) -> &Recent {
        &self.recent
    }

    /// A page opened. `now` is the time of the newest snapshot.
    pub(crate) fn page_opened(&mut self, now: Option<Mono>) {
        self.fills_until = now.map(|now| now.plus(Self::FILLS));
    }

    /// The user asked for new numbers.
    pub(crate) fn ask(&mut self, now: Option<Mono>) {
        self.takes = Self::TAKES;
        self.page_opened(now);
    }

    /// There is a new snapshot. Returns whether the picture changed.
    pub(crate) fn news(&mut self, speed: Speed, newest: &Arc<Snapshot>, recent: &Recent) -> bool {
        if let Some(picture) = &self.picture {
            if picture.seq == newest.seq {
                return false;
            }
            let fills = self.fills_until.is_some_and(|until| newest.at <= until);
            let takes = self.takes > 0
                || is_checking(picture)
                || (speed == Speed::Low && is_time(picture, newest))
                || (fills && lacks(picture, newest));
            if !takes {
                let completed = with_names(picture, newest);
                let changed = completed.is_some();
                self.picture = completed.or(self.picture.take());
                return changed;
            }
        }
        self.takes = self.takes.saturating_sub(1);
        self.picture = Some(newest.clone());
        self.recent = recent.clone();
        true
    }
}

/// There is no first sentence yet. Nobody wants to keep a page that only counts the seconds.
fn is_checking(picture: &Snapshot) -> bool {
    crate::now::verdict(Some(picture)).state == VerdictState::Checking
}

fn is_time(picture: &Snapshot, newest: &Snapshot) -> bool {
    let age = newest.at.since(picture.at);
    (age >= Held::LOW && newest.procs.at != picture.procs.at) || age >= Held::LOW_AT_MOST
}

/// Whether the newest snapshot has a value that nobody had read for the picture.
fn lacks(picture: &Snapshot, newest: &Snapshot) -> bool {
    fn came<T, U>(before: &Sig<T>, now: &Sig<U>) -> bool {
        matches!(before, Sig::Unavailable(Why::NotSampledYet)) && now.value().is_some()
    }
    SignalId::ALL
        .iter()
        .any(|id| came(&picture.signal(*id), &newest.signal(*id)))
        || came(&picture.sessions.data, &newest.sessions.data)
        || (picture.ports.is_none() && newest.ports.is_some())
}

/// The picture with the names of the processes that came on the screen since: their users and
/// descriptions are read only then. The numbers stay.
fn with_names(picture: &Snapshot, newest: &Snapshot) -> Option<Arc<Snapshot>> {
    let newer = newest.procs.data.value()?;
    let procs = picture.procs.data.value()?.with_columns_of(newer)?;
    let mut picture = picture.clone();
    picture.procs.data = Sig::Value(Arc::new(procs));
    Some(Arc::new(picture))
}

/// The choices, from fast to slow.
pub(crate) const SPEEDS: [(Speed, &str); 4] = [
    (Speed::High, "speed-high"),
    (Speed::Normal, "speed-normal"),
    (Speed::Low, "speed-low"),
    (Speed::Paused, "speed-paused"),
];

/// The group Window in Settings.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Group {
    pub(crate) title: String,
    pub(crate) row: Row,
    pub(crate) speeds: Vec<(Speed, String, bool)>,
}

pub(crate) fn group(speed: Speed, texts: &Texts) -> Group {
    let word = |id: &str| texts.text(id, &[]).unwrap_or_else(|| id.to_owned());
    let text = match speed {
        Speed::High => "settings-speed-high",
        Speed::Normal => "settings-speed-normal",
        Speed::Low => "settings-speed-low",
        Speed::Paused => "settings-speed-paused",
    };
    Group {
        title: word("settings-window"),
        row: Row {
            name: word("settings-speed"),
            text: word(text),
        },
        speeds: SPEEDS
            .iter()
            .map(|(one, key)| (*one, word(key), *one == speed))
            .collect(),
    }
}

/// An early result counts the seconds until it is sure. A page that stands still says what helps
/// instead.
pub(crate) fn stands_still(block: &mut crate::now::Block, verdict: &Verdict, texts: &Texts) {
    if verdict.state == VerdictState::Finding && verdict.early {
        block.state = texts.text("early-paused", &[]);
    }
}

/// What the title bar says while the window stands still: since when, and shorter for a narrow
/// window.
pub(crate) fn paused(picture: Option<&Snapshot>, utc_offset_s: i64, texts: &Texts) -> Vec<String> {
    let at = picture.and_then(|picture| {
        let time = tasklumen_i18n::clock_with_seconds(picture.unix_s, utc_offset_s);
        texts.text("speed-paused-at", &[("time", Value::Text(time))])
    });
    at.into_iter()
        .chain(texts.text("speed-paused", &[]))
        .collect()
}

#[cfg(test)]
mod tests;

//! The connection between a source of data and everybody who shows or uses it.

use super::{
    Answer, Column, ColumnSet, DiskId, GpuId, GroupId, Mono, NicId, ProcId, Query, Refused,
    RequestId, SignalSet, Snapshot, StartupSource, Statics,
};
use crate::history::UserMark;
use serde::{Deserialize, Serialize};
use smallvec::SmallVec;
use std::{sync::Arc, time::Duration};

/// All that the window, the command line and the server for AI tools know about the source of their
/// data. It can be this PC, a recording or a simulation.
///
/// No method waits for anything.
pub trait ProbeSource: Send + Sync {
    /// What does not change while Windows runs. It fills up in the first seconds.
    fn statics(&self) -> Arc<Statics>;

    /// `None` only before the first reading.
    fn latest(&self) -> Option<Arc<Snapshot>>;

    /// Wakes the consumer when [`Self::latest`] changed or an answer came. The message holds no
    /// data: whoever wakes up looks at the state. So one wake-up can stand for several changes.
    ///
    /// Every call makes a channel of its own, because a message reaches only one receiver.
    fn subscribe(&self, consumer: Consumer) -> async_channel::Receiver<()>;

    /// Says what the consumer shows now. It replaces what it said before.
    fn set_demand(&self, consumer: Consumer, demand: Demand);

    fn request(&self, consumer: Consumer, query: Query) -> RequestId;

    /// The answer as far as it is there. Once it is complete, it can be taken only once.
    fn take(&self, id: RequestId) -> Option<Answer>;

    fn cancel(&self, id: RequestId);

    /// The setting "update speed". A source without a speed has nothing to do here.
    fn set_update_speed(&self, _speed: Speed) {}

    /// Reads everything now that is read again and again, and not only when its time comes.
    fn measure_now(&self) {}

    /// Moves a source on that has no thread of its own. The others have nothing to do here.
    fn pump(&self, _now: Mono) {}
}

/// What the window can do to other programs, always after a click of the user (`system.md` 10.2).
pub trait Actions: Send + Sync {
    /// Asks the apps of these processes to close, as the close button of their windows does, so
    /// that each can ask about unsaved work. Nothing is ended by force.
    fn ask_to_close(&self, ids: &[ProcId]) -> Result<(), Refused>;

    /// Ends this process at once. A process that Windows needs is refused.
    fn end(&self, id: ProcId) -> Result<(), Refused>;

    /// Turns efficiency mode on or off, as Windows Task Manager does: Windows saves power on the
    /// process, and it gets the lowest priority. Off gives it the normal priority again.
    fn efficiency(&self, id: ProcId, on: bool) -> Result<(), Refused>;

    /// Opens File Explorer in the folder of this file, with the file selected.
    fn show_file(&self, path: &str) -> Result<(), Refused>;

    /// Switches whether Windows starts this entry when the user signs in. The entry itself stays. Only
    /// for those of [`StartupSource::is_of_the_user`].
    fn switch_startup(&self, source: StartupSource, entry: &str, on: bool) -> Result<(), Refused>;

    /// What the user did with the sentence on the page Now: the rules and the history take it in.
    fn user_marked(&self, what: UserMark);

    /// The process of this program, which is never ended along with others. `None` if it is not
    /// among those of the PC that is shown.
    fn own(&self) -> Option<ProcId> {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Consumer {
    Window,
    /// The small window at the tray icon.
    Flyout,
    /// The numbers on the taskbar or on the desktop.
    Widget,
    /// The connection to the optional service.
    Service,
    Cli,
    /// The server for AI tools.
    Mcp,
}

/// What a consumer shows, and so what has to be read for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Demand {
    pub surface: Surface,
    pub page: Page,
    pub columns: ColumnSet,
    /// The processes on the screen. Only they get the columns that are expensive to read.
    pub rows: SmallVec<[ProcId; 64]>,
    /// Single values, for consumers without a page.
    pub signals: SignalSet,
}

impl Demand {
    /// Shows nothing.
    pub fn none() -> Self {
        Self {
            surface: Surface::Hidden,
            page: Page::Now,
            columns: ColumnSet::EMPTY,
            rows: SmallVec::new(),
            signals: SignalSet::EMPTY,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Visible,
    Minimized,
    Hidden,
}

/// The setting "update speed". It changes what the screen shows, and never the rules.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Speed {
    High,
    #[default]
    Normal,
    Low,
    /// The window keeps what it shows. Behind it the readings go on as at [`Self::Low`], so that a
    /// page that opens has everything it needs.
    Paused,
}

impl Speed {
    /// A page that opens, or a user who asks for new numbers, does not wait for the slow speeds. So
    /// long everything is read at the normal one, because a load needs two readings.
    pub const HURRY: Duration = Duration::from_secs(3);

    /// The speed at this moment. `asked`: when a page opened or the user asked for new numbers.
    pub fn at(self, now: Mono, asked: Option<Mono>) -> Self {
        match self {
            Self::Low | Self::Paused
                if asked.is_some_and(|asked| now.since(asked) < Self::HURRY) =>
            {
                Self::Normal
            }
            speed => speed,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Page {
    /// The sentence that says what slows the PC down.
    #[default]
    Now,
    Processes,
    Performance(PerfView),
    AppHistory,
    Startup,
    Users,
    Details,
    Services,
    MemoryMap,
    /// Find: which app uses a file, a folder or a port.
    Ports,
    /// What was found earlier. It comes from the history and needs no readings.
    LookBack,
    /// Needs no readings.
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PerfView {
    Cpu,
    Memory,
    Disk(DiskId),
    Nic(NicId),
    Gpu(GpuId),
}

/// A page, opened at the right place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PageRef {
    pub page: Page,
    pub sort: Option<Column>,
    pub select: Option<RowRef>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RowRef {
    App(GroupId),
    Process(ProcId),
}

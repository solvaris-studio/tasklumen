//! The history of 30 days, in one file of the user (`contracts.md` 10).
//!
//! The probe hands every frame to [`Recorder`]. The store comes once the start is settled, from a
//! thread of its own, because nothing before the first frame may wait for the disk (5.2). So the
//! frames of the first moments are not kept. Only the one Tasklumen of the user writes ([C34]).
//!
//! After a damaged file of settings nothing is recorded until the user has heard of the history
//! again. What an earlier start has recorded can be seen, copied and deleted all the same.

use crate::{app::Args, files, settings};
use parking_lot::{Condvar, Mutex};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc, OnceLock,
        atomic::{AtomicBool, AtomicI64, Ordering},
    },
    thread,
    time::{Duration, Instant, SystemTime},
};
use tasklumen_core::{
    history::{
        AppHistory, Choices, Deletion, Erasing, HistoryControl, HistoryRead as _, HistorySink,
        HistoryState, KEEP_DAYS, LookBack, TimeRange, UserMark, not_recorded,
    },
    model::{AppKey, Mono, ProbeSource, Snapshot, Statics},
    rules::{Frame, Verdict},
};
use tasklumen_history::{PcFacts, SqliteStore};
use tasklumen_ipc::{
    names,
    win::{install, registry::Hive},
};
use windows::Win32::System::Threading::{
    GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL,
};

/// There is none in the first moments, and none in a start that is not [`wanted`].
static STORE: OnceLock<SqliteStore> = OnceLock::new();

/// Whether anything is recorded, in memory as in the file.
static RECORDS: Records = Records(Mutex::new(None));

/// `None` until the settings are read and the user has heard of the history; then whether they keep
/// one. What comes while they do not is nowhere, so that turning it on later brings nothing back.
struct Records(Mutex<Option<bool>>);

impl Records {
    /// After this returns, nothing of a history that is off is still on its way. `waited`: until now
    /// the history waited for the user.
    fn set(&self, store: &SqliteStore, waited: bool, keep: impl FnOnce() -> bool) {
        let mut records = self.0.lock();
        let keep = keep();
        if waited || !keep {
            store.begin_anew();
        }
        *records = Some(keep);
    }

    /// The history was turned on or off. Before the start has got to it, it finds that by itself.
    fn change(&self, store: Option<&SqliteStore>, keep: bool) {
        if let Some(records) = &mut *self.0.lock() {
            // Before the first frame comes: it must not bring anything of the time that was off.
            if let Some(store) = store {
                store.begin_anew();
            }
            *records = keep;
        }
    }

    fn has_begun(&self) -> bool {
        self.0.lock().is_some()
    }

    fn push(&self, store: &SqliteStore, frame: &Frame<'_>, verdict: &Verdict) {
        let records = self.0.lock();
        if *records == Some(true) {
            store.clone().push(frame, verdict);
        }
    }

    fn user_marked(&self, store: &SqliteStore, at: Mono, what: UserMark) {
        let records = self.0.lock();
        if *records == Some(true) {
            store.clone().user_marked(at, what);
        }
    }
}

/// So often the store writes: every minute with a window, every 5 minutes without one.
static WINDOW_OPEN: AtomicBool = AtomicBool::new(true);

/// Until when the user paused the history, in seconds since 1970, UTC; 0 while it is not paused.
/// Read with every frame, so the pause ends by itself.
static PAUSED_UNTIL: AtomicI64 = AtomicI64::new(0);

/// What the probe sees goes to the store, once it may be recorded.
pub(crate) struct Recorder;

impl HistorySink for Recorder {
    fn push(&mut self, frame: &Frame<'_>, verdict: &Verdict) {
        if let Some(store) = STORE.get() {
            go_on_when_due(store, frame.unix_s);
            RECORDS.push(store, frame, verdict);
        }
    }

    fn user_marked(&mut self, at: Mono, what: UserMark) {
        if let Some(store) = STORE.get() {
            RECORDS.user_marked(store, at, what);
        }
    }
}

/// Whether this start may keep a history, if it is the one Tasklumen of the user. A measurement
/// and a demo keep none, and a test only if it names a folder of its own.
pub(crate) fn wanted(args: &Args) -> bool {
    if args.demo.is_some() || args.startup_bench || args.page_bench {
        return false;
    }
    #[cfg(feature = "fault-switches")]
    if crate::faults::instance().is_some() {
        return crate::faults::data().is_some();
    }
    true
}

/// The start is settled: from now on the history is kept if the user wants one, in memory at once
/// and in the file as soon as it is open.
pub(crate) fn settled(source: Arc<dyn ProbeSource>) {
    let work = move || {
        // Settings shows what the user chose also when no history can be kept.
        let are_read = settings::load().is_some();
        // Also a start that records nothing has a store, for what the user wants to delete.
        let store = SqliteStore::in_memory(UNKNOWN_PC);
        // This early, because the clicks in Settings wait for the store, and the first reading can
        // take minutes. Nothing gets into it before `RECORDS` says so below.
        if STORE.set(store.clone()).is_err() {
            return;
        }
        store.set_window_open(WINDOW_OPEN.load(Ordering::Relaxed));
        // Behind the programs of the user (`contracts.md` 8.2): nobody waits for this thread.
        store.on_its_thread(|| {
            // SAFETY: the handle always means the calling thread.
            let set =
                unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL) };
            if let Err(error) = set {
                eprintln!("The history writes at normal priority: {error}");
            }
        });
        if !are_read {
            return;
        }
        let file = file();
        let waited = settings::current().history.waits;
        if waited && let Some(file) = file.as_ref().filter(|file| file.exists()) {
            let _one = AT_FILE.lock();
            if Control.keeps() {
                open(&store, file);
            }
        }
        once_told();
        // Also if the history is off, every time: when the user turned it off, another program may
        // have read the file.
        let file_follows = || {
            let Some(file) = &file else {
                eprintln!("The history is only in memory: Windows did not say where data lie.");
                return;
            };
            let _one = AT_FILE.lock();
            if !follow(&store, file) {
                eprintln!("The file of the history is not deleted yet.");
            }
        };
        // The order counts. The list of the apps that are left out is in the store before the first
        // frame is, or their names would be recorded. And only then does the file follow, so that
        // they are not in it either and it gets nothing of a history that is off.
        take_over(&store);
        // The file does not wait for a late reading: "Off" deletes it, and until then nothing is
        // recorded that could get into it.
        let Some(pc) = first_facts(&*source, LATE, FIRST_READING, file_follows) else {
            eprintln!("No history is kept: the size of the memory is not known.");
            return;
        };
        store.measured_on(pc);
        RECORDS.set(&store, waited, || settings::current().history.keep);
        file_follows();
    };
    if let Err(error) = thread::Builder::new()
        .name("history-open".into())
        .spawn(work)
    {
        eprintln!("No history is kept: {error}");
    }
    #[cfg(feature = "fault-switches")]
    crate::faults::click_history(&Control);
}

/// The store gets what the user chose. A click can come at any moment and tells the store by itself,
/// so this looks again until nothing has changed meanwhile.
fn take_over(store: &SqliteStore) {
    loop {
        let wishes = settings::current().history;
        // A pause from an earlier start lasts until its end, from the first frame on.
        match wishes.paused_until {
            Some(until) if wishes.keep && until > now() => {
                store.pause();
                PAUSED_UNTIL.store(until, Ordering::Relaxed);
            }
            Some(_) => {
                settings::change(|settings| settings.history.paused_until = None);
            }
            None => {
                if PAUSED_UNTIL.swap(0, Ordering::Relaxed) != 0 {
                    store.resume();
                }
            }
        }
        store.keep_for(wishes.keep_days);
        let left_out = wishes.not_recorded().into_iter().map(|app| app.key);
        store.leave_out(left_out.collect(), Duration::ZERO);
        // A pause that is over and could not be taken out of the settings does not come here again.
        if settings::current().history == wishes {
            return;
        }
    }
}

/// Whoever opens or deletes the file because of what the user chose. One at a time, and each reads
/// the settings only then: so after several clicks the file is as the last one wants it.
static AT_FILE: Mutex<()> = Mutex::new(());

/// The file is there if the user keeps a history, and otherwise it is not. Only with [`AT_FILE`].
/// `false`: it is not deleted yet.
fn follow(store: &SqliteStore, file: &Path) -> bool {
    if Control.keeps() {
        open(store, file);
        true
    } else {
        store.turn_off(file, ERASE_AT_MOST)
    }
}

/// Until the first reading. With these facts nothing is ever recorded.
const UNKNOWN_PC: PcFacts = PcFacts {
    os_build: 0,
    ram_mib: 0,
    cpus: 0,
};

/// Opens the file, or makes a new one. It waits for the disk, and some seconds if the file was
/// damaged.
fn open(store: &SqliteStore, file: &Path) {
    #[cfg(feature = "fault-switches")]
    crate::faults::slow_history();
    if let Err(error) = store.attach(file, may_convert()) {
        eprintln!("The history is only in memory: {error}");
    }
}

/// Rings when the user has heard of the history, or has decided about it.
static TOLD: (Mutex<()>, Condvar) = (Mutex::new(()), Condvar::new());

/// After a damaged file nobody knows whether the history was off, so this waits until a window has
/// said that one is kept, and nothing is recorded before.
fn once_told() {
    let mut told = TOLD.0.lock();
    while settings::current().history.waits {
        TOLD.1.wait(&mut told);
    }
}

fn is_told() {
    let _told = TOLD.0.lock();
    TOLD.1.notify_all();
}

/// So long a start waits for the first reading. While Windows signs the user in, it can take
/// minutes, and without it this run keeps no history.
const FIRST_READING: Duration = Duration::from_secs(15 * 60);
/// After this time the first reading is late.
const LATE: Duration = Duration::from_secs(10);

/// [`facts`], once they are read. A start into the tray is settled before the first reading.
/// `is_late` runs once if they are not there after `late`.
fn first_facts(
    source: &dyn ProbeSource,
    late: Duration,
    at_most: Duration,
    is_late: impl FnOnce(),
) -> Option<PcFacts> {
    let start = Instant::now();
    let mut is_late = Some(is_late);
    loop {
        let facts = source
            .latest()
            .and_then(|snapshot| facts(&source.statics(), &snapshot));
        if facts.is_some() || start.elapsed() > at_most {
            return facts;
        }
        if start.elapsed() >= late
            && let Some(is_late) = is_late.take()
        {
            is_late();
        }
        thread::sleep(Duration::from_millis(100));
    }
}

/// On which PC the numbers were measured.
fn facts(statics: &Statics, snapshot: &Snapshot) -> Option<PcFacts> {
    let bytes = snapshot.mem.get()?.total;
    Some(PcFacts {
        os_build: statics.os_build,
        ram_mib: u32::try_from(bytes >> 20).unwrap_or(u32::MAX),
        cpus: statics.cpu.logical,
    })
}

/// Whether the file may get a newer format ([C47]): not while a setup is at work or was
/// interrupted, and not while the program of a per-user update waits beside this one. Until then
/// the version before must be able to read the file. There is one format so far, so nothing waits
/// for a later chance yet.
fn may_convert() -> bool {
    let setup_at_work = install::is_unfinished(&Hive::machine()).unwrap_or(true);
    let program = std::env::current_exe();
    let old_beside = program.is_ok_and(|program| program.with_extension("exe.old").exists());
    !setup_at_work && !old_beside
}

fn file() -> Option<PathBuf> {
    files::folder().map(|folder| folder.join(names::file::HISTORY))
}

/// How long a deletion may take before the settings say that it is still being finished.
const ERASE_AT_MOST: Duration = Duration::from_secs(30);
/// The settings show the size of the file as it was at most this long ago.
const SIZE_AGE: Duration = Duration::from_secs(10);

/// The last deletion that the user asked for.
static ERASING: Mutex<Erasing> = Mutex::new(Erasing::None);

/// The size of the file, and when it was read. It is read on a thread of its own, because the
/// window must not wait for the disk.
static SIZE: Mutex<(Option<u64>, Option<Instant>)> = Mutex::new((None, None));

/// What Settings changes. The settings are saved, and whatever touches the file runs on a thread
/// of its own.
pub(crate) struct Control;

/// Whether a history is kept. While nobody knows what the user chose, it is not.
fn is_kept(choices: Choices, wishes: &settings::History) -> bool {
    wishes.keep && choices != Choices::Unknown
}

impl HistoryControl for Control {
    fn state(&self) -> HistoryState {
        let (choices, wishes) = (settings::choices(), settings::current().history);
        let keep = is_kept(choices, &wishes);
        let mut erasing = *ERASING.lock();
        if erasing != Erasing::None && STORE.get().is_some_and(|store| store.status().is_deleting) {
            erasing = Erasing::Running;
        }
        HistoryState {
            choices,
            keep,
            keep_days: wishes.keep_days,
            file_bytes: keep.then(file_size).flatten(),
            erasing,
            paused_until: wishes.paused_until.filter(|_| keep),
            not_recorded: wishes.not_recorded(),
            is_news: settings::are_read() && wishes.is_news(),
        }
    }

    fn told(&self) {
        settings::change(|settings| {
            settings.history.told = true;
            settings.history.waits = false;
        });
        is_told();
    }

    /// Until the settings are read, a click changes nothing.
    fn set_keep(&self, keep: bool) {
        let changed = |settings: &mut settings::Settings| {
            settings.history.keep = keep;
            settings.history.paused_until = None;
            settings.history.waits = false;
        };
        if settings::current().history.keep == keep || !settings::change(changed) {
            return;
        }
        // The order counts. The settings come first, because everything below and a start that is
        // still at work read them. Then nothing more is recorded, and only then is deleted what is
        // there: otherwise a frame in between would stay.
        let has_begun = RECORDS.has_begun();
        RECORDS.change(STORE.get(), keep);
        is_told();
        // Off ends a pause.
        if PAUSED_UNTIL.swap(0, Ordering::Relaxed) != 0
            && let Some(store) = STORE.get()
        {
            store.resume();
        }
        if keep {
            *ERASING.lock() = Erasing::None;
            in_background("history-on", |store, file| {
                let _one = AT_FILE.lock();
                if !follow(store, &file) {
                    eprintln!("The file of the history is not deleted yet.");
                }
            });
        } else {
            // What this run holds in memory goes too, so that turning it on again brings nothing
            // back. Nothing comes to it from now on.
            erase(move |store, file| {
                // The memory is empty at once, also while somebody waits for the disk.
                let all = !has_begun || store.delete_all(ERASE_AT_MOST);
                let _one = AT_FILE.lock();
                // Always, also if the user has turned it on again meanwhile: "Off" deletes.
                let is_gone = store.turn_off(file, ERASE_AT_MOST) && all;
                if Control.keeps() {
                    open(store, file);
                }
                is_gone
            });
        }
    }

    fn keep_for(&self, days: u32) {
        if !KEEP_DAYS.contains(&days)
            || settings::current().history.keep_days == days
            || !settings::change(|settings| settings.history.keep_days = days)
        {
            return;
        }
        if let Some(store) = STORE.get() {
            store.keep_for(days);
        }
    }

    fn delete(&self, what: Deletion) {
        let now = now();
        erase(move |store, file| {
            // Before the history begins, perhaps nobody has opened the file. What is in it goes all
            // the same.
            if !RECORDS.has_begun() {
                let _one = AT_FILE.lock();
                if Control.keeps() {
                    open(store, file);
                }
            }
            delete(store, what, now)
        });
    }

    fn pause(&self, until: Option<i64>) {
        let wishes = settings::current().history;
        if !wishes.keep
            || wishes.paused_until == until
            || !settings::change(|settings| settings.history.paused_until = until)
        {
            return;
        }
        PAUSED_UNTIL.store(until.unwrap_or(0), Ordering::Relaxed);
        if let Some(store) = STORE.get() {
            if until.is_some() {
                store.pause();
            } else {
                store.resume();
            }
        }
    }

    fn record(&self, key: &AppKey, name: &str, record: bool) {
        let before = settings::current().history.not_recorded();
        let apps = not_recorded(&before, key, name, record);
        if apps == before || !settings::change(|settings| settings.history.set_not_recorded(&apps))
        {
            return;
        }
        let keys: BTreeSet<AppKey> = apps.into_iter().map(|app| app.key).collect();
        let in_file = keys.clone();
        let started = in_background("history-leave-out", move |store, _| {
            if !store.leave_out(in_file, ERASE_AT_MOST) {
                eprintln!("An app that is not recorded is still in the file.");
            }
        });
        // Without a file only the memory holds it.
        if !started && let Some(store) = STORE.get() {
            store.leave_out(keys, Duration::ZERO);
        }
    }

    /// Reads the file, on the thread that asks.
    fn apps(&self, range: TimeRange) -> AppHistory {
        match STORE.get() {
            Some(store) if self.keeps() => AppHistory {
                apps: store.app_totals(range),
                since: store.recorded_since(),
            },
            _ => AppHistory::default(),
        }
    }

    /// The same.
    fn look_back(&self, range: TimeRange) -> LookBack {
        match STORE.get() {
            Some(store) if self.keeps() => store.look_back(range),
            _ => LookBack::default(),
        }
    }
}

impl Control {
    fn keeps(&self) -> bool {
        is_kept(settings::choices(), &settings::current().history)
    }
}

/// Deletes in memory and in the file what was recorded up to `now`. `false`: it is not finished yet.
fn delete(store: &SqliteStore, what: Deletion, now: i64) -> bool {
    // Up to the end of time: a row from a clock that was ahead goes too.
    let since = |seconds: i64| TimeRange {
        start: now - seconds,
        end: i64::MAX,
    };
    match what {
        Deletion::LastHour => store.delete(since(60 * 60), ERASE_AT_MOST),
        Deletion::LastDay => store.delete(since(24 * 60 * 60), ERASE_AT_MOST),
        Deletion::All => store.delete_all(ERASE_AT_MOST),
    }
}

/// Seconds since 1970, UTC.
fn now() -> i64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs().cast_signed())
}

/// Ends a pause whose time has come, before the frame of that moment is recorded.
fn go_on_when_due(store: &SqliteStore, now: i64) {
    let until = PAUSED_UNTIL.load(Ordering::Relaxed);
    if until == 0 || now < until {
        return;
    }
    if PAUSED_UNTIL
        .compare_exchange(until, 0, Ordering::Relaxed, Ordering::Relaxed)
        .is_ok()
    {
        settings::change(|settings| settings.history.paused_until = None);
        store.resume();
    }
}

/// Runs a deletion. Until the file is really rewritten, the settings say that it is running, also in
/// the first moments, when it waits for the store.
fn erase(how: impl FnOnce(&SqliteStore, &Path) -> bool + Send + 'static) {
    let Some(file) = file() else {
        return;
    };
    let before = std::mem::replace(&mut *ERASING.lock(), Erasing::Running);
    let runs = on_a_thread("history-erase", move || {
        if !how(STORE.wait(), &file) {
            eprintln!("A deletion of the history is not finished yet.");
        }
        // The store says itself whether something is still in the file.
        *ERASING.lock() = Erasing::Done;
        SIZE.lock().1 = None;
    });
    if !runs {
        *ERASING.lock() = before;
    }
}

/// `false`: there is no store, or no thread could be started.
fn in_background(name: &str, work: impl FnOnce(&SqliteStore, PathBuf) + Send + 'static) -> bool {
    let (Some(store), Some(file)) = (STORE.get(), file()) else {
        return false;
    };
    on_a_thread(name, move || work(store, file))
}

fn on_a_thread(name: &str, work: impl FnOnce() + Send + 'static) -> bool {
    match thread::Builder::new().name(name.into()).spawn(work) {
        Ok(_) => true,
        Err(error) => {
            eprintln!("The history was not changed: {error}");
            false
        }
    }
}

/// The size of the file and of the part with its newest changes, as far as it is known.
fn file_size() -> Option<u64> {
    let (known, read) = *SIZE.lock();
    if read.is_none_or(|read| read.elapsed() > SIZE_AGE) {
        // Asked again only after the next interval, also if this read takes long.
        SIZE.lock().1 = Some(Instant::now());
        let read = || {
            let Some(file) = file() else {
                return;
            };
            let wal = file.with_extension("db-wal");
            let size = |path: &std::path::Path| fs::metadata(path).map(|data| data.len());
            let bytes = size(&file)
                .ok()
                .map(|bytes| bytes + size(&wal).unwrap_or(0));
            SIZE.lock().0 = bytes;
        };
        if let Err(error) = thread::Builder::new()
            .name("history-size".into())
            .spawn(read)
        {
            eprintln!("The size of the history is not known: {error}");
        }
    }
    known
}

/// The window opened or closed.
pub(crate) fn set_window_open(open: bool) {
    WINDOW_OPEN.store(open, Ordering::Relaxed);
    if let Some(store) = STORE.get() {
        store.set_window_open(open);
    }
}

/// Writes what is still in memory, before the PC sleeps.
pub(crate) fn save(at_most: Duration) {
    if STORE.get().is_some_and(|store| !store.save(at_most)) {
        eprintln!("The last minutes of the history were not written in time.");
    }
}

/// The program ends: writes the rest and lets go of the file. `by_user`: the user ended it, so
/// nobody knows what the PC does afterwards.
pub(crate) fn close(by_user: bool, at_most: Duration) {
    let Some(store) = STORE.get() else {
        return;
    };
    if by_user {
        store.quit();
    }
    if !store.close(at_most) {
        eprintln!("The last minutes of the history were not written in time.");
    }
}

/// After a new version of this copy that did not work: takes the file again, which [`close`] let
/// go of. Meanwhile the history went on in memory. Only if the user keeps one, and while it waits only
/// the file that is there.
pub(crate) fn take_back() {
    let (Some(store), Some(file)) = (STORE.get(), file()) else {
        return;
    };
    let _one = AT_FILE.lock();
    if Control.keeps() && (RECORDS.has_begun() || file.exists()) {
        open(store, &file);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tasklumen_core::{
        rules::{
            Arg, ArgName, Args as RuleArgs, Confidence, Finding, RuleId, Slot, VariantId,
            VerdictState,
        },
        sim::{SimProbe, Story},
    };

    #[test]
    fn a_measurement_and_a_demo_keep_no_history() {
        assert!(wanted(&Args::default()));
        for args in [
            Args {
                startup_bench: true,
                ..Args::default()
            },
            Args {
                page_bench: true,
                ..Args::default()
            },
            Args {
                demo: Some(Story::Calm),
                ..Args::default()
            },
        ] {
            assert!(!wanted(&args), "{args:?}");
        }
    }

    #[test]
    fn while_the_settings_are_not_read_no_history_is_kept() {
        let mut wishes = settings::History::default();
        assert!(wishes.keep);
        assert!(!is_kept(Choices::Unknown, &wishes));
        assert!(is_kept(Choices::Known, &wishes) && is_kept(Choices::Lost, &wishes));
        wishes.keep = false;
        assert!(!is_kept(Choices::Known, &wishes));
    }

    /// Also not in memory: whatever is there goes into the file once one is opened.
    #[test]
    fn a_history_that_is_off_or_waits_keeps_nothing_in_memory() {
        let probe = SimProbe::new(Story::Calm, 7, 1_766_000_000);
        for (state, records) in [(None, false), (Some(false), false), (Some(true), true)] {
            let gate = Records(Mutex::new(state));
            let store = SqliteStore::in_memory(UNKNOWN_PC);
            for second in 1..=5 {
                probe.pump(Mono(probe.begins().0 + second * 1000));
                let snapshot = probe.latest().unwrap();
                gate.push(&store, &Frame::from(&*snapshot), &Verdict::checking());
            }
            let always = TimeRange {
                start: 0,
                end: i64::MAX,
            };
            assert_eq!(store.runs(always).len(), usize::from(records), "{state:?}");
        }
        let gate = Records(Mutex::new(None));
        let store = SqliteStore::in_memory(UNKNOWN_PC);
        gate.change(Some(&store), true);
        assert!(
            !gate.has_begun(),
            "the start decides, once the settings are read"
        );
        gate.set(&store, false, || true);
        gate.change(Some(&store), false);
        assert_eq!(*gate.0.lock(), Some(false));
    }

    /// How much an app has grown while the history was off, or waited, is nobody's business later.
    #[test]
    fn a_history_that_begins_says_nothing_about_the_time_before() {
        let probe = SimProbe::new(Story::Calm, 7, 1_766_000_000);
        let begins = probe.begins();
        let growing = Verdict {
            state: VerdictState::Finding,
            headline: Some(Finding {
                rule: RuleId::R07,
                variant: VariantId::MemGrowingHours,
                args: RuleArgs::from([(ArgName::From, Arg::Bytes(900 << 20))]),
                subject: None,
                evidence: Default::default(),
                score: 40.,
                confidence: Confidence::High,
                slot: Slot::Headline,
                action: None,
                since: begins,
            }),
            ..Verdict::checking()
        };
        let always = TimeRange {
            start: 0,
            end: i64::MAX,
        };
        let mut second = 0;
        // An ordinary start with a history that was on keeps it: only some seconds are missing.
        for (starts_on, waited, clicked, kept) in [
            (true, false, false, 1),
            (true, true, false, 0),
            (false, false, true, 0),
        ] {
            let gate = Records(Mutex::new(None));
            let store = SqliteStore::in_memory(UNKNOWN_PC);
            gate.set(&store, waited, || starts_on);
            for frame in 0..40 {
                if frame == 20 && clicked {
                    gate.change(Some(&store), true);
                }
                second += 1;
                probe.pump(Mono(begins.0 + second * 1000));
                let snapshot = probe.latest().unwrap();
                gate.push(&store, &Frame::from(&*snapshot), &growing);
            }
            assert_eq!(store.runs(always).len(), 1, "{waited} {clicked}");
            assert_eq!(store.verdicts(always).len(), kept, "{waited} {clicked}");
        }
    }

    #[test]
    fn a_pause_ends_with_the_frame_of_its_end() {
        let store = SqliteStore::in_memory(PcFacts {
            os_build: 26_100,
            ram_mib: 16_384,
            cpus: 8,
        });
        store.pause();
        PAUSED_UNTIL.store(1_766_003_600, Ordering::Relaxed);
        go_on_when_due(&store, 1_766_003_599);
        assert_eq!(PAUSED_UNTIL.load(Ordering::Relaxed), 1_766_003_600);
        go_on_when_due(&store, 1_766_003_600);
        assert_eq!(PAUSED_UNTIL.load(Ordering::Relaxed), 0);
    }

    /// At a busy sign-in. Without the facts this run would keep no history.
    #[test]
    fn a_start_waits_for_a_late_first_reading_and_the_file_does_not() {
        let probe = SimProbe::new(Story::Calm, 7, 1_766_000_000);
        assert!(probe.latest().is_none());
        let mut times = 0;
        let pc = first_facts(&probe, Duration::ZERO, FIRST_READING, || {
            times += 1;
            probe.pump(Mono(probe.begins().0 + 2_000));
        });
        assert!(pc.is_some_and(|pc| pc.ram_mib > 0));
        assert_eq!(times, 1);
        // Who is in time is not late.
        assert!(first_facts(&probe, LATE, FIRST_READING, || unreachable!()).is_some());
        assert!(FIRST_READING >= Duration::from_secs(5 * 60) && LATE < FIRST_READING);
    }

    #[test]
    fn the_facts_of_the_pc_come_from_the_snapshot() {
        let probe = SimProbe::new(Story::Calm, 7, 1_766_000_000);
        probe.pump(Mono(probe.begins().0 + 2_000));
        let snapshot = probe.latest().unwrap();
        let pc = facts(&probe.statics(), &snapshot).unwrap();
        assert_eq!(pc.os_build, probe.statics().os_build);
        assert_eq!(pc.cpus, probe.statics().cpu.logical);
        assert_eq!(
            u64::from(pc.ram_mib),
            snapshot.mem.get().unwrap().total >> 20
        );
        assert!(pc.ram_mib > 0);
    }
}

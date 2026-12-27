use super::*;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;

/// A PC on which nothing goes over the network: the answers of the server, of the downloads and of
/// setup are set by the test.
struct Fake {
    now: Cell<i64>,
    keys: bool,
    answer: Option<bool>,
    checked: Cell<Option<i64>>,
    scoop: bool,
    installer: Option<Installer>,
    server: RefCell<Option<Result<(String, Offer), FetchError>>>,
    asked: Cell<usize>,
    downloads: RefCell<VecDeque<Got>>,
    /// Progress that each download reports before it ends.
    progress: Vec<(u64, u64)>,
    /// The user presses Cancel after the first progress of a download.
    user_cancels: Option<Arc<Shared>>,
    setup: Cell<Option<u32>>,
    /// What becomes of the package in a copy of the user. Without one, the process ends.
    placed: Cell<Option<Placed>>,
    calls: RefCell<Vec<String>>,
}

impl Fake {
    fn new(answer: Option<bool>) -> Self {
        Self {
            now: Cell::new(START),
            keys: true,
            answer,
            checked: Cell::new(None),
            scoop: false,
            installer: Some(Installer::Setup),
            server: RefCell::new(None),
            asked: Cell::new(0),
            downloads: RefCell::new(VecDeque::new()),
            progress: Vec::new(),
            user_cancels: None,
            setup: Cell::new(Some(exit::FAILED_AND_UNDONE)),
            placed: Cell::new(Some(Placed::NotProven)),
            calls: RefCell::new(Vec::new()),
        }
    }

    fn answers(&self, answer: Result<(String, Offer), FetchError>) {
        *self.server.borrow_mut() = Some(answer);
    }

    fn downloads(&self, got: impl IntoIterator<Item = Got>) {
        self.downloads.borrow_mut().extend(got);
    }

    fn calls(&self) -> Vec<String> {
        self.calls.borrow().clone()
    }
}

impl Pc for Fake {
    /// The version, as the server named it.
    type Release = String;

    fn now(&self) -> i64 {
        self.now.get()
    }

    fn has_keys(&self) -> bool {
        self.keys
    }

    fn answer(&self) -> Option<bool> {
        self.answer
    }

    fn checked(&self) -> Option<i64> {
        self.checked.get()
    }

    fn note_checked(&self, at: i64) {
        self.checked.set(Some(at));
    }

    fn is_from_scoop(&self) -> bool {
        self.scoop
    }

    fn installer(&self) -> Option<Installer> {
        self.installer
    }

    fn check(&self, _: i64) -> Result<(String, String, Offer), FetchError> {
        self.asked.set(self.asked.get() + 1);
        let answer = self.server.borrow_mut().take();
        let (version, offer) = answer.unwrap_or(Err(FetchError::Cancelled))?;
        Ok((version.clone(), version, offer))
    }

    fn download(
        &self,
        release: &String,
        installer: Installer,
        progress: &mut dyn FnMut(u64, u64) -> bool,
    ) -> Got {
        let call = match installer {
            Installer::Setup => format!("download {release}"),
            Installer::App => format!("download {release} for this copy"),
        };
        self.calls.borrow_mut().push(call);
        for (step, (done, all)) in self.progress.iter().enumerate() {
            if step == 1
                && let Some(shared) = &self.user_cancels
            {
                Control {
                    shared: shared.clone(),
                }
                .cancel();
            }
            if !progress(*done, *all) {
                return Got::Cancelled;
            }
        }
        let got = self.downloads.borrow_mut().pop_front();
        got.unwrap_or(Got::Failed)
    }

    fn setup(&self, package: &Path) -> Option<u32> {
        let call = format!("setup {}", package.display());
        self.calls.borrow_mut().push(call);
        self.setup.get()
    }

    fn put_in_place(&self, package: &Path) -> Placed {
        let call = format!("put in place {}", package.display());
        self.calls.borrow_mut().push(call);
        self.placed.get().expect("the process has ended")
    }

    fn tidy(&self) {}
}

const START: i64 = 1_797_800_000;
const NEWER: &str = "0.1.0-beta.9";

fn newer() -> Result<(String, Offer), FetchError> {
    Ok((NEWER.into(), Offer::Install))
}

fn package() -> PathBuf {
    PathBuf::from(r"C:\update\tasklumen-0.1.0-beta.9.pkg")
}

/// A PC that has just found a newer version, and its memory.
fn found_newer() -> (Fake, Arc<Shared>, Memory<String>) {
    let pc = Fake::new(Some(true));
    let shared = Arc::new(Shared::default());
    let mut memory = Memory::new(START);
    pc.answers(newer());
    step(&pc, &shared, &mut memory, true);
    assert_eq!(memory.offer.as_deref(), Some(NEWER));
    (pc, shared, memory)
}

fn install_now(shared: &Shared) -> Option<Install> {
    shared.state.lock().install
}

#[test]
fn the_answer_in_the_app_wins_over_the_one_given_to_setup() {
    assert_eq!(answer(Some(false), Some(1)), Some(false));
    assert_eq!(answer(Some(true), Some(0)), Some(true));
    assert_eq!(answer(None, Some(1)), Some(true));
    assert_eq!(answer(None, Some(0)), Some(false));
    // Nobody has answered, or something else wrote the value.
    assert_eq!(answer(None, None), None);
    assert_eq!(answer(None, Some(7)), None);
}

#[test]
fn once_a_day_and_never_in_the_first_minutes() {
    let now = START + 10;
    assert_eq!(due(None, None, START, now), START + AFTER_START);
    // Asked a day ago: the minutes after the start still come first.
    assert_eq!(
        due(Some(START - DAY), None, START, now),
        START + AFTER_START
    );
    assert_eq!(due(Some(START - 60), None, START, now), START - 60 + DAY);
    // A clock that was ahead wrote a time to come: it does not stop the check for days.
    assert_eq!(
        due(Some(now + 5 * DAY), None, START, now),
        START + AFTER_START
    );
    // After a question without an answer, an hour.
    let failed = START + 3 * 60;
    let later = failed + 1;
    assert_eq!(due(None, Some(failed), START, later), failed + RETRY);
    assert_eq!(
        due(Some(START - 60), Some(failed), START, later),
        START - 60 + DAY
    );
}

#[test]
fn a_verified_answer_or_no_release_counts_as_the_check_of_the_day() {
    let release = |error| Err(FetchError::Release(error));
    assert_eq!(found(newer(), false), (Found::Newer(NEWER.into()), true));
    assert_eq!(found(newer(), true), (Found::Scoop(NEWER.into()), true));
    let same = Ok(("0.1.0-beta.8".into(), Offer::Nothing));
    assert_eq!(found(same, false), (Found::Newest, true));
    let refresh = Ok(("0.1.0-beta.8".into(), Offer::Refresh));
    assert_eq!(found(refresh, false), (Found::Newest, true));
    let expired = release(UpdateError::Expired);
    assert_eq!(found(expired, false), (Found::Unconfirmed, false));
    let forged = release(UpdateError::Malformed);
    assert_eq!(found(forged, false), (Found::Unverified, false));
    let no_keys = release(UpdateError::NoKeys);
    assert_eq!(found(no_keys, false), (Found::NoKeys, false));
    let missing = Err(FetchError::Server(404));
    assert_eq!(found(missing, false), (Found::Unpublished, true));
    for problem in [403, 429, 500, 503] {
        let problem = Err(FetchError::Server(problem));
        assert_eq!(found(problem, false), (Found::Unreachable, false));
    }
}

/// So it is between the first version with keys and its signed release.
#[test]
fn while_no_release_is_published_it_asks_once_a_day() {
    let pc = Fake::new(Some(true));
    pc.now.set(START + AFTER_START);
    let shared = Shared::default();
    let mut memory = Memory::new(START);
    pc.answers(Err(FetchError::Server(404)));
    assert_eq!(step(&pc, &shared, &mut memory, false), Some(DAY));
    assert_eq!(shared.state.lock().found, Found::Unpublished);
    assert_eq!(memory.failed, None);

    // Also after another start of the app on the same day.
    let start = START + AFTER_START + RETRY;
    pc.now.set(start + AFTER_START);
    let mut memory = Memory::new(start);
    let wait = step(&pc, &shared, &mut memory, false);
    assert_eq!(wait, Some(DAY - RETRY - AFTER_START));
    assert_eq!(pc.asked.get(), 1);

    pc.now.set(START + AFTER_START + DAY);
    pc.answers(newer());
    assert_eq!(step(&pc, &shared, &mut memory, false), Some(DAY));
    assert_eq!(shared.state.lock().found, Found::Newer(NEWER.into()));
}

#[test]
fn a_version_without_keys_asks_nobody() {
    let mut pc = Fake::new(Some(true));
    pc.keys = false;
    let shared = Shared::default();
    let mut memory = Memory::new(START);
    assert_eq!(step(&pc, &shared, &mut memory, true), None);
    assert_eq!(pc.asked.get(), 0);
    let now = shared.state.lock().clone();
    assert_eq!(now.found, Found::NoKeys);
    assert_eq!(now.allowed, Some(true));
}

#[test]
fn nothing_is_asked_without_a_yes() {
    for answer in [None, Some(false)] {
        let pc = Fake::new(answer);
        pc.now.set(START + DAY);
        let shared = Shared::default();
        let mut memory = Memory::new(START);
        assert_eq!(step(&pc, &shared, &mut memory, true), None);
        assert_eq!(pc.asked.get(), 0, "{answer:?}");
        assert_eq!(shared.state.lock().allowed, answer);
    }
}

#[test]
fn it_waits_for_its_time_unless_the_user_asks() {
    let pc = Fake::new(Some(true));
    let shared = Shared::default();
    let mut memory = Memory::new(START);
    // Just started: the first question comes after two minutes.
    assert_eq!(step(&pc, &shared, &mut memory, false), Some(AFTER_START));
    assert_eq!(pc.asked.get(), 0);

    pc.now.set(START + AFTER_START);
    pc.answers(newer());
    assert_eq!(step(&pc, &shared, &mut memory, false), Some(DAY));
    assert_eq!(pc.asked.get(), 1);
    assert_eq!(pc.checked.get(), Some(START + AFTER_START));
    assert_eq!(shared.state.lock().found, Found::Newer(NEWER.into()));
    assert_eq!(shared.state.lock().installs, Some(Installer::Setup));

    // An hour later the day has not passed, but "Check now" asks.
    pc.now.set(START + AFTER_START + RETRY);
    assert_eq!(step(&pc, &shared, &mut memory, false), Some(DAY - RETRY));
    assert_eq!(pc.asked.get(), 1);
    pc.answers(Ok(("0.1.0-beta.8".into(), Offer::Nothing)));
    assert_eq!(step(&pc, &shared, &mut memory, true), Some(DAY));
    assert_eq!(pc.asked.get(), 2);
    assert_eq!(shared.state.lock().found, Found::Newest);
    assert_eq!(memory.offer, None, "nothing to install any more");
}

#[test]
fn without_an_answer_it_asks_again_in_an_hour_and_keeps_the_day() {
    let pc = Fake::new(Some(true));
    pc.checked.set(Some(START - 2 * DAY));
    pc.now.set(START + AFTER_START);
    let shared = Shared::default();
    let mut memory = Memory::new(START);
    pc.answers(Err(FetchError::Server(503)));
    assert_eq!(step(&pc, &shared, &mut memory, false), Some(RETRY));
    assert_eq!(memory.failed, Some(START + AFTER_START));
    assert_eq!(
        pc.checked.get(),
        Some(START - 2 * DAY),
        "a failure is no check"
    );
    assert_eq!(shared.state.lock().found, Found::Unreachable);

    // Before the hour has passed, nothing is asked.
    pc.now.set(START + AFTER_START + 60);
    assert_eq!(step(&pc, &shared, &mut memory, false), Some(RETRY - 60));
    assert_eq!(pc.asked.get(), 1);
    pc.now.set(START + AFTER_START + RETRY);
    pc.answers(newer());
    assert_eq!(step(&pc, &shared, &mut memory, false), Some(DAY));
    assert_eq!(memory.failed, None);
}

#[test]
fn install_downloads_and_hands_the_package_to_setup() {
    let (mut pc, shared, mut memory) = found_newer();
    pc.progress = vec![(0, 200), (100, 200), (200, 200)];
    pc.downloads([Got::Package(package())]);
    let (wake, waiting) = async_channel::unbounded();
    shared.subscribers.lock().push(wake);
    assert!(!install(&pc, &shared, &mut memory));
    let wanted = [
        format!("download {NEWER}"),
        format!("setup {}", package().display()),
    ];
    assert_eq!(pc.calls(), wanted);
    // Setup did not install it, and has said why in its window.
    let not_installed = Some(Install::Failed(NotInstalled::Setup));
    assert_eq!(install_now(&shared), not_installed);
    // 0, 50 and 100 percent, setup, and its end: once each.
    assert_eq!(waiting.len(), 5);

    // The next try needs no download: setup checks the package again.
    assert!(!install(&pc, &shared, &mut memory));
    assert_eq!(pc.calls().len(), 3);
    assert_eq!(pc.calls()[2], wanted[1]);
}

#[test]
fn a_damaged_download_is_tried_once_more() {
    let (pc, shared, mut memory) = found_newer();
    pc.downloads([Got::Damaged, Got::Package(package())]);
    pc.setup.set(None);
    assert!(!install(&pc, &shared, &mut memory));
    assert_eq!(pc.calls().len(), 3, "{:?}", pc.calls());
    let no_setup = Some(Install::Failed(NotInstalled::NoSetup));
    assert_eq!(install_now(&shared), no_setup);

    let (pc, shared, mut memory) = found_newer();
    pc.downloads([Got::Damaged, Got::Damaged]);
    assert!(!install(&pc, &shared, &mut memory));
    assert_eq!(pc.calls().len(), 2, "never to setup");
    let damaged = Some(Install::Failed(NotInstalled::Damaged));
    assert_eq!(install_now(&shared), damaged);
    assert_eq!(memory.package, None);

    let (pc, shared, mut memory) = found_newer();
    pc.downloads([Got::Failed]);
    assert!(!install(&pc, &shared, &mut memory));
    let download = Some(Install::Failed(NotInstalled::Download));
    assert_eq!(install_now(&shared), download);
}

#[test]
fn cancel_stops_the_download_and_changes_nothing() {
    let (mut pc, shared, mut memory) = found_newer();
    pc.progress = vec![(0, 200), (100, 200)];
    pc.user_cancels = Some(shared.clone());
    pc.downloads([Got::Package(package())]);
    assert!(!install(&pc, &shared, &mut memory));
    assert_eq!(pc.calls(), [format!("download {NEWER}")], "never to setup");
    assert_eq!(install_now(&shared), None);
    assert_eq!(memory.package, None);

    // A Cancel from before does not stop the next download.
    pc.user_cancels = None;
    assert!(shared.cancel.load(Ordering::Relaxed));
    assert!(!install(&pc, &shared, &mut memory));
    assert_eq!(pc.calls().len(), 3, "{:?}", pc.calls());
    assert_eq!(memory.package, Some(package()));
}

#[test]
fn only_a_newer_version_for_this_copy_is_installed() {
    // Nothing found.
    let pc = Fake::new(Some(true));
    let shared = Shared::default();
    let mut memory = Memory::<String>::new(START);
    assert!(!install(&pc, &shared, &mut memory));
    assert!(pc.calls().is_empty());

    // Scoop updates this copy.
    let mut pc = Fake::new(Some(true));
    pc.scoop = true;
    pc.answers(newer());
    step(&pc, &shared, &mut memory, true);
    assert_eq!(shared.state.lock().found, Found::Scoop(NEWER.into()));
    assert!(!install(&pc, &shared, &mut memory));
    assert!(pc.calls().is_empty());

    // A build of the source, for example.
    let (mut pc, shared, mut memory) = found_newer();
    pc.installer = None;
    assert!(!install(&pc, &shared, &mut memory));
    assert!(pc.calls().is_empty());
    assert_eq!(install_now(&shared), None);
}

#[test]
fn setup_that_finds_nothing_to_install_leads_to_a_new_check() {
    let (pc, shared, mut memory) = found_newer();
    pc.downloads([Got::Package(package())]);
    pc.setup.set(Some(exit::OK));
    assert!(install(&pc, &shared, &mut memory));
    assert_eq!(install_now(&shared), None);
    // The check forgets the package: perhaps the release is another one now.
    pc.answers(newer());
    step(&pc, &shared, &mut memory, true);
    assert_eq!(memory.package, None);
    assert_eq!(memory.offer.as_deref(), Some(NEWER));
}

#[test]
fn a_copy_of_the_user_puts_the_package_in_place_itself() {
    let (mut pc, shared, mut memory) = found_newer();
    pc.installer = Some(Installer::App);
    let (wake, waiting) = async_channel::unbounded();
    shared.subscribers.lock().push(wake);
    pc.downloads([Got::Package(package())]);
    assert!(!install(&pc, &shared, &mut memory));
    let wanted = [
        format!("download {NEWER} for this copy"),
        format!("put in place {}", package().display()),
    ];
    assert_eq!(pc.calls(), wanted, "never to setup");
    // The new version did not work here, and this one is back.
    let back = Some(Install::Failed(NotInstalled::NotProven));
    assert_eq!(install_now(&shared), back);
    // 0 percent, the exchange, and its end.
    assert_eq!(waiting.len(), 3);

    // The files could not change places: the next try needs no download.
    pc.placed.set(Some(Placed::NotExchanged));
    assert!(!install(&pc, &shared, &mut memory));
    assert_eq!(pc.calls()[2], wanted[1]);
    let not_exchanged = Some(Install::Failed(NotInstalled::Exchange));
    assert_eq!(install_now(&shared), not_exchanged);

    // A package that is not ours any more goes, and the next try downloads again.
    pc.placed.set(Some(Placed::Damaged));
    assert!(!install(&pc, &shared, &mut memory));
    let damaged = Some(Install::Failed(NotInstalled::Damaged));
    assert_eq!(install_now(&shared), damaged);
    assert_eq!(memory.package, None);

    // The answer of the server has passed its time meanwhile: a new check comes.
    pc.downloads([Got::Package(package())]);
    pc.placed.set(Some(Placed::Again));
    assert!(install(&pc, &shared, &mut memory));
    assert_eq!(install_now(&shared), None);
}

#[test]
fn a_download_ends_one_way_or_another() {
    assert_eq!(got(Ok(package())), Got::Package(package()));
    assert_eq!(got(Err(FetchError::Cancelled)), Got::Cancelled);
    let hash = FetchError::Release(UpdateError::HashMismatch);
    assert_eq!(got(Err(hash)), Got::Damaged);
    assert_eq!(got(Err(FetchError::Server(404))), Got::Failed);
    assert_eq!(percent(0, 0), 0);
    assert_eq!(percent(50, 200), 25);
    assert_eq!(percent(u64::MAX, u64::MAX), 100);
    assert_eq!(percent(300, 200), 100);
}

#[test]
fn whoever_waits_hears_of_a_change_and_only_of_one() {
    let shared = Shared::default();
    let (wake, waiting) = async_channel::bounded(1);
    shared.subscribers.lock().push(wake);
    shared.change(|now| now.allowed = Some(true));
    assert!(waiting.try_recv().is_ok());
    shared.change(|now| now.allowed = Some(true));
    assert!(waiting.try_recv().is_err());
}

#[test]
fn news_wakes_the_thread_at_once() {
    let shared = Arc::new(Shared::default());
    shared.tell(News {
        ask: true,
        ..News::default()
    });
    shared.tell(News {
        install: true,
        ..News::default()
    });
    // News that came before the wait is not lost.
    let news = shared.wait(None);
    assert!(news.ask && news.install && !news.answer);
    assert_eq!(shared.wait(Some(0)), News::default());
}

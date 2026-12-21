use super::*;
use std::cell::{Cell, RefCell};

/// A PC on which nothing goes over the network: the answer of the server is set by the test.
struct Fake {
    now: Cell<i64>,
    keys: bool,
    answer: Option<bool>,
    checked: Cell<Option<i64>>,
    scoop: bool,
    server: RefCell<Option<Result<(String, Offer), FetchError>>>,
    asked: Cell<usize>,
}

impl Fake {
    fn new(answer: Option<bool>) -> Self {
        Self {
            now: Cell::new(START),
            keys: true,
            answer,
            checked: Cell::new(None),
            scoop: false,
            server: RefCell::new(None),
            asked: Cell::new(0),
        }
    }

    fn answers(&self, answer: Result<(String, Offer), FetchError>) {
        *self.server.borrow_mut() = Some(answer);
    }
}

impl Pc for Fake {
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

    fn check(&self, _: i64) -> Result<(String, Offer), FetchError> {
        self.asked.set(self.asked.get() + 1);
        self.server
            .borrow_mut()
            .take()
            .unwrap_or(Err(FetchError::Cancelled))
    }
}

const START: i64 = 1_797_800_000;

fn newer() -> Result<(String, Offer), FetchError> {
    Ok(("0.1.0-beta.9".into(), Offer::Install))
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
fn only_a_verified_answer_counts_as_the_check_of_the_day() {
    let release = |error| Err(FetchError::Release(error));
    assert_eq!(
        found(newer(), false),
        (Found::Newer("0.1.0-beta.9".into()), true)
    );
    assert_eq!(
        found(newer(), true),
        (Found::Scoop("0.1.0-beta.9".into()), true)
    );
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
    assert_eq!(found(missing, false), (Found::Unreachable, false));
}

#[test]
fn a_version_without_keys_asks_nobody() {
    let mut pc = Fake::new(Some(true));
    pc.keys = false;
    let shared = Shared::default();
    let mut failed = None;
    assert_eq!(step(&pc, &shared, START, &mut failed, true), None);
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
        let mut failed = None;
        assert_eq!(step(&pc, &shared, START, &mut failed, true), None);
        assert_eq!(pc.asked.get(), 0, "{answer:?}");
        assert_eq!(shared.state.lock().allowed, answer);
    }
}

#[test]
fn it_waits_for_its_time_unless_the_user_asks() {
    let pc = Fake::new(Some(true));
    let shared = Shared::default();
    let mut failed = None;
    // Just started: the first question comes after two minutes.
    assert_eq!(
        step(&pc, &shared, START, &mut failed, false),
        Some(AFTER_START)
    );
    assert_eq!(pc.asked.get(), 0);

    pc.now.set(START + AFTER_START);
    pc.answers(newer());
    assert_eq!(step(&pc, &shared, START, &mut failed, false), Some(DAY));
    assert_eq!(pc.asked.get(), 1);
    assert_eq!(pc.checked.get(), Some(START + AFTER_START));
    assert_eq!(
        shared.state.lock().found,
        Found::Newer("0.1.0-beta.9".into())
    );

    // An hour later the day has not passed, but "Check now" asks.
    pc.now.set(START + AFTER_START + RETRY);
    assert_eq!(
        step(&pc, &shared, START, &mut failed, false),
        Some(DAY - RETRY)
    );
    assert_eq!(pc.asked.get(), 1);
    pc.answers(Ok(("0.1.0-beta.8".into(), Offer::Nothing)));
    assert_eq!(step(&pc, &shared, START, &mut failed, true), Some(DAY));
    assert_eq!(pc.asked.get(), 2);
    assert_eq!(shared.state.lock().found, Found::Newest);
}

#[test]
fn without_an_answer_it_asks_again_in_an_hour_and_keeps_the_day() {
    let pc = Fake::new(Some(true));
    pc.checked.set(Some(START - 2 * DAY));
    pc.now.set(START + AFTER_START);
    let shared = Shared::default();
    let mut failed = None;
    pc.answers(Err(FetchError::Server(503)));
    assert_eq!(step(&pc, &shared, START, &mut failed, false), Some(RETRY));
    assert_eq!(failed, Some(START + AFTER_START));
    assert_eq!(
        pc.checked.get(),
        Some(START - 2 * DAY),
        "a failure is no check"
    );
    assert_eq!(shared.state.lock().found, Found::Unreachable);

    // Before the hour has passed, nothing is asked.
    pc.now.set(START + AFTER_START + 60);
    assert_eq!(
        step(&pc, &shared, START, &mut failed, false),
        Some(RETRY - 60)
    );
    assert_eq!(pc.asked.get(), 1);
    pc.now.set(START + AFTER_START + RETRY);
    pc.answers(newer());
    assert_eq!(step(&pc, &shared, START, &mut failed, false), Some(DAY));
    assert_eq!(failed, None);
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
        answer: false,
        ask: true,
    });
    // News that came before the wait is not lost.
    let news = shared.wait(None);
    assert!(news.ask && !news.answer);
    assert_eq!(shared.wait(Some(0)), News::default());
}

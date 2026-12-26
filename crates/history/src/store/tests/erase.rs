//! What the user deletes is gone from the bytes of every file, and not only from the answers.

use super::{pc::Load, *};
use crate::schema::{STEPS, open_to_read};

const SECRET: &str = "secret.exe";

/// Two hours in which an app ran that the user does not want to see in the history.
fn with_a_secret() -> Bench {
    let mut bench = Bench::new();
    bench.pc.cpu = Some(0.5);
    bench.pc.apps = vec![Load::new("a.exe", 0.1), Load::new(SECRET, 0.3)];
    bench.record(HOUR);
    bench.verdict = pc::headline(SECRET);
    bench.record(10 * MINUTE);
    bench.verdict = Verdict::checking();
    bench.record(50 * MINUTE);
    bench.save();
    assert!(!bench.files_with(SECRET).is_empty());
    assert_eq!(bench.store.verdicts(bench.last(DAY)).len(), 1);
    // The title of a window is on the way to the store too, but it stops there.
    assert!(bench.files_with(PRIVATE_TEXT).is_empty());
    bench
}

#[test]
fn delete_all_begins_anew() {
    let mut bench = with_a_secret();
    bench.record(100);
    bench.pc.apps.pop();
    assert!(bench.store.delete_all(LONG));
    bench.model.forget_all();
    assert!(bench.files_with(SECRET).is_empty());
    assert!(bench.store.minutes(bench.last(DAY)).is_empty());
    assert!(bench.store.app_totals(bench.last(DAY)).is_empty());
    bench.record(10 * MINUTE);
    bench.compare(0);
    assert_eq!(bench.store.minutes(bench.last(DAY)).len(), 10);
}

/// How long to wait for the answer. If it has to come, a slow machine gets its time.
fn patience(is_reading: bool) -> Duration {
    if is_reading {
        Duration::from_millis(1500)
    } else {
        LONG
    }
}

#[test]
fn delete_all_also_works_while_somebody_has_the_file_open() {
    for is_reading in [false, true] {
        let mut bench = with_a_secret();
        bench.pc.apps.pop();
        let reader = open_to_read(&bench.file(), STEPS).unwrap();
        let reading = reader.unchecked_transaction().unwrap();
        let count = "SELECT count(*) FROM app_1m";
        let count = || reading.query_row(count, (), |row| row.get::<_, i64>(0));
        if is_reading {
            assert!(count().unwrap() > 200);
        }
        let is_gone = bench.store.delete_all(patience(is_reading));
        bench.model.forget_all();
        // While somebody reads the old state, it is there. Nobody may say that it is gone.
        assert_eq!(is_gone, !is_reading);
        if is_reading {
            // The thread of the store may not have tried once yet when this wait ends.
            bench.wait_until(|status| status.is_deleting);
        }
        assert_eq!(bench.files_with(SECRET).is_empty(), !is_reading);
        assert_eq!(bench.store.status().is_deleting, is_reading);
        assert!(bench.store.minutes(bench.last(DAY)).is_empty());

        bench.record(5 * MINUTE);
        assert_eq!(bench.store.minutes(bench.last(DAY)).len(), 5);
        assert!(count().unwrap() > 200 || !is_reading);
        drop(reading);
        bench.wait_until(|status| !status.is_deleting);
        assert!(bench.files_with(SECRET).is_empty());
        bench.record(5 * MINUTE);
        bench.compare(0);
        drop(reader);
    }
}

#[test]
fn the_last_hour_takes_its_apps_with_it() {
    let mut bench = Bench::new();
    bench.pc.cpu = Some(0.5);
    bench.pc.apps = vec![Load::new("a.exe", 0.1), Load::new("old.exe", 0.2)];
    bench.verdict = pc::headline("a.exe");
    bench.record(2 * HOUR);
    bench.verdict = pc::headline(SECRET);
    bench.pc.apps = vec![Load::new("a.exe", 0.1), Load::new(SECRET, 0.3)];
    bench.record(40 * MINUTE);
    bench.verdict = Verdict::checking();
    bench.pc.apps.pop();
    bench.save();
    assert!(!bench.files_with(SECRET).is_empty());

    let range = bench.last(HOUR);
    assert!(bench.store.delete(range, LONG));
    bench.model.forget(range);
    assert!(bench.files_with(SECRET).is_empty());
    assert!(!bench.files_with("old.exe").is_empty());
    let left = bench.store.minutes(bench.last(DAY));
    assert!(left.iter().all(|minute| minute.t + MINUTE <= range.start));
    // The bucket of five minutes in which the hour began is gone too.
    assert_eq!(left.len(), 100);
    bench.record(7 * MINUTE);
    bench.compare(0);
    assert!(bench.files_with(SECRET).is_empty());
}

#[test]
fn an_app_that_is_left_out_counts_among_the_others() {
    let mut bench = with_a_secret();
    let secret: BTreeSet<AppKey> = [Load::new(SECRET, 0.).key()].into();
    let range = bench.last(DAY);
    let used = |bench: &Bench| {
        let totals = bench.store.app_totals(range).into_iter();
        totals.map(|total| total.cpu_ms).sum::<u64>()
    };
    let before = used(&bench);
    assert!(bench.store.leave_out(secret.clone(), LONG));
    bench.model.leave_out(secret.clone());
    assert!(bench.files_with(SECRET).is_empty());
    assert!(bench.store.verdicts(range).is_empty());
    assert_eq!(used(&bench), before);
    // It still runs.
    bench.record(10 * MINUTE);
    bench.compare(0);
    assert!(bench.files_with(SECRET).is_empty());

    // The user can also change the list while the file is closed.
    let a: BTreeSet<AppKey> = [Load::new("a.exe", 0.).key()].into();
    assert!(bench.store.close(LONG));
    assert!(bench.store.leave_out(a.clone(), LONG));
    bench.model.leave_out(a);
    bench.pc.apps.pop();
    assert!(!bench.files_with("a.exe").is_empty());
    bench.record(10 * MINUTE);
    bench.attach().unwrap();
    assert!(bench.files_with("a.exe").is_empty());
    bench.compare(0);
}

#[test]
fn the_next_start_finishes_what_was_not_possible() {
    let mut bench = with_a_secret();
    let secret: BTreeSet<AppKey> = [Load::new(SECRET, 0.).key()].into();
    let reader = open_to_read(&bench.file(), STEPS).unwrap();
    let reading = reader.unchecked_transaction().unwrap();
    reading
        .query_row("SELECT count(*) FROM app", (), |_| Ok(()))
        .unwrap();
    assert!(
        !bench
            .store
            .leave_out(secret.clone(), Duration::from_millis(500))
    );
    // The thread of the store may not have tried once yet when this wait ends, on a slow machine.
    bench.wait_until(|status| status.is_deleting);
    assert!(bench.store.close(LONG));
    drop(reading);
    drop(reader);
    assert!(!bench.files_with(SECRET).is_empty());
    bench.store = SqliteStore::with_limits(FACTS, bench.limits);
    bench.store.leave_out(secret, LONG);
    bench.first_look();
    bench.attach().unwrap();
    assert!(bench.files_with(SECRET).is_empty());
}

/// The user looks for a moment every day, and the hourly job never runs.
#[test]
fn short_visits_also_delete_what_is_too_old() {
    let mut bench = Bench::new();
    bench.pc.apps = vec![Load::new("old.exe", 0.2)];
    bench.verdict = pc::headline("old.exe");
    bench.record(90);
    let first = bench.last(HOUR);
    bench.verdict = Verdict::checking();
    let visits = |bench: &mut Bench, count| {
        for _ in 0..count {
            bench.restart(|pc| pc.off(20 * HOUR));
            bench.pc.apps = vec![Load::new("new.exe", 0.2)];
            bench.record(10);
        }
    };
    visits(&mut bench, 30);
    assert!(!bench.files_with("old.exe").is_empty(), "after 25 days");
    visits(&mut bench, 10);
    assert_eq!(bench.files_with("old.exe"), [""; 0], "after 33 days");
    assert!(!bench.files_with("new.exe").is_empty());
    let reader = bench.reader();
    assert!(reader.minutes(first).is_empty());
    assert_eq!(reader.verdicts(first), []);
    assert_eq!(reader.app_totals(bench.last(40 * DAY)).len(), 1);
    assert!(bench.is_in_use());
}

#[test]
fn off_leaves_no_file_behind() {
    for is_reading in [false, true] {
        let mut bench = with_a_secret();
        let reader = open_to_read(&bench.file(), STEPS).unwrap();
        let reading = reader.unchecked_transaction().unwrap();
        let count = || reading.query_row("SELECT count(*) FROM app", (), |_| Ok(()));
        if is_reading {
            count().unwrap();
        }
        let file = bench.file();
        assert_eq!(
            bench.store.turn_off(&file, patience(is_reading)),
            !is_reading
        );
        if is_reading {
            bench.wait_until(|status| status.is_deleting);
        }
        assert_eq!(bench.files_with(SECRET).is_empty(), !is_reading);
        assert_eq!(bench.store.status().is_deleting, is_reading);
        drop(reading);
        bench.wait_until(|status| !status.is_deleting);
        assert!(bench.files_with(SECRET).is_empty());
        // Without its rows the file is of no interest, so it can wait for its deletion.
        assert!(bench.file().exists());
        drop(reader);
        bench.record(5 * MINUTE);
        assert_eq!(bench.files(), [""; 0]);
        assert_eq!(bench.store.status(), Status::default());
        assert_eq!(bench.store.minutes(bench.last(5 * MINUTE)).len(), 5);

        // The user wants one again.
        bench.attach().unwrap();
        bench.record(5 * MINUTE);
        bench.save();
        assert!(bench.is_in_use());
        assert_eq!(bench.reader().minutes(bench.last(10 * MINUTE)).len(), 10);
    }
}

/// What an app did while the history was off, or before everything was deleted, is not in the file
/// later either: no finding that reaches back, and no processor time.
#[test]
fn the_file_says_nothing_about_the_time_before_it() {
    for is_off in [true, false] {
        let mut bench = Bench::new();
        bench.pc.apps = vec![Load::new("a.exe", 0.25)];
        bench.verdict = pc::grown("a.exe", Mono(bench.pc.mono_ms));
        bench.record(10 * MINUTE);
        assert_eq!(bench.store.verdicts(bench.last(DAY)).len(), 1);

        assert!(bench.store.delete_all(LONG));
        if is_off {
            assert!(bench.store.turn_off(&bench.file(), LONG));
            bench.pc.wait(5 * 3_600_000);
            bench.store.begin_anew();
            bench.attach().unwrap();
        }
        bench.record(5 * MINUTE);
        bench.save();
        let always = bench.last(DAY);
        assert_eq!(bench.store.verdicts(always), [], "{is_off}");
        assert_eq!(bench.reader().verdicts(always), [], "{is_off}");
        let totals = bench.reader().app_totals(always);
        assert_eq!(totals.len(), 1, "{totals:?}");
        // It takes one of the four processors.
        assert!(
            (290_000..=300_000).contains(&totals[0].cpu_ms),
            "{totals:?}"
        );

        bench.verdict = pc::grown("a.exe", Mono(bench.pc.mono_ms));
        bench.record(MINUTE);
        bench.save();
        assert_eq!(bench.reader().verdicts(bench.last(DAY)).len(), 1);
    }
}

#[test]
fn a_file_of_an_earlier_start_is_deleted_too() {
    let mut bench = with_a_secret();
    assert!(bench.store.close(LONG));
    bench.store = SqliteStore::with_limits(FACTS, bench.limits);
    bench.first_look();
    assert!(bench.store.turn_off(&bench.file(), LONG));
    assert_eq!(bench.files(), [""; 0]);
    // There is none, and that is fine.
    assert!(bench.store.turn_off(&bench.file(), LONG));
    assert!(bench.store.delete_all(LONG));
    assert_eq!(bench.files(), [""; 0]);
}

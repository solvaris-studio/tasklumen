//! The next time for each row of the timetable.

use smallvec::SmallVec;
use std::time::Duration;
use tasklumen_core::model::{Mono, Pace, Row, Timetable};

/// Some rows of the timetable.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Rows(u32);

impl Rows {
    pub(crate) fn contains(self, row: Row) -> bool {
        self.0 & Self::bit(row) != 0
    }

    pub(crate) fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub(crate) fn with(self, row: Row) -> Self {
        Self(self.0 | Self::bit(row))
    }

    fn bit(row: Row) -> u32 {
        1 << row as u32
    }
}

/// When one collector reads each of its rows next.
#[derive(Clone, Debug)]
pub(crate) struct Dues(SmallVec<[Due; 3]>);

#[derive(Clone, Copy, Debug)]
struct Due {
    row: Row,
    pace: Pace,
    last: Option<Mono>,
    next: Option<Mono>,
}

impl Dues {
    /// So much too early is early enough. Rows that are due at nearly the same time then share one
    /// wake-up.
    const EARLY: Duration = Duration::from_millis(20);

    /// A load over a shorter time than this would say little: a disk that did one thing in 10 ms
    /// would be fully busy.
    const SHORTEST: Duration = Duration::from_millis(250);

    pub(crate) fn new(rows: &[Row]) -> Self {
        let due = |row: &Row| Due {
            row: *row,
            pace: Pace::Idle,
            last: None,
            next: None,
        };
        Self(rows.iter().map(due).collect())
    }

    /// Takes over the periods of the table. Whatever has no reading yet, or waits for longer than
    /// the new period by now, is due at once.
    pub(crate) fn follow(&mut self, table: &Timetable, now: Mono) {
        for due in &mut self.0 {
            let pace = table.pace(due.row);
            if pace == due.pace {
                continue;
            }
            due.pace = pace;
            due.next = match (pace, due.last) {
                (Pace::Every(period), Some(last)) => Some(beat(last.plus(period), period).max(now)),
                (Pace::Every(_) | Pace::OnChange, None) => Some(now),
                (Pace::OnChange, Some(_)) | (Pace::Idle | Pace::Paused, _) => None,
            };
        }
    }

    /// The PC slept, so the last readings say nothing about now.
    pub(crate) fn restart(&mut self, now: Mono) {
        for due in &mut self.0 {
            if let Pace::Every(_) = due.pace {
                due.next = Some(now);
            }
        }
    }

    /// The user asked for new numbers. What was read just now is new enough.
    pub(crate) fn measure_now(&mut self, now: Mono) {
        for due in &mut self.0 {
            let new = due
                .last
                .is_some_and(|last| now.since(last) < Self::SHORTEST);
            if matches!(due.pace, Pace::Every(_)) && !new {
                due.next = Some(now);
            }
        }
    }

    /// Something changed, so whatever somebody needs is read now, and not only when its time comes.
    /// What has a period waits a moment if it was read just now.
    pub(crate) fn look_again(&mut self, now: Mono) {
        for due in self.0.iter_mut().filter(|due| !due.stopped()) {
            due.next = Some(match (due.pace, due.last) {
                (Pace::Every(period), Some(last)) => now.max(last.plus(shortest(period))),
                _ => now,
            });
        }
    }

    pub(crate) fn due(&self, now: Mono) -> Rows {
        let soon = now.plus(Self::EARLY);
        self.0
            .iter()
            .filter(|due| due.next.is_some_and(|next| next <= soon))
            .fold(Rows::default(), |rows, due| rows.with(due.row))
    }

    /// These rows were read. `now` is when that began. What was missed is not made up for, and after
    /// a late reading the next one does not follow at once.
    pub(crate) fn done(&mut self, rows: Rows, now: Mono) {
        for due in self.0.iter_mut().filter(|due| rows.contains(due.row)) {
            due.next = match due.pace {
                Pace::Every(period) => {
                    let next = beat(due.next.unwrap_or(now).plus(period), period);
                    let missed = next < now.plus(shortest(period));
                    Some(if missed {
                        beat(now.plus(period), period)
                    } else {
                        next
                    })
                }
                _ => None,
            };
            due.last = Some(now);
        }
    }

    /// Rows without a period are read again after this time, because a source did not answer.
    pub(crate) fn retry(&mut self, rows: Rows, at: Mono) {
        for due in self.0.iter_mut().filter(|due| rows.contains(due.row)) {
            if due.pace == Pace::OnChange {
                due.next = Some(at);
            }
        }
    }

    pub(crate) fn next(&self) -> Option<Mono> {
        self.0.iter().filter_map(|due| due.next).min()
    }

    /// Whether somebody needs one of the rows at the moment.
    pub(crate) fn needed(&self) -> bool {
        self.0.iter().any(|due| !due.stopped())
    }
}

/// The least time between two readings. The first two follow each other faster than others.
fn shortest(period: Duration) -> Duration {
    let half = period.checked_div(2).unwrap_or(period);
    Dues::SHORTEST.min(half)
}

/// The nearest common moment. Without it, every thread would have moments of its own: the processor
/// would wake up for each of them, and what was read just after a snapshot would wait for the next
/// one.
fn beat(at: Mono, period: Duration) -> Mono {
    const LONGEST: u64 = 1000;
    const SHORTEST: u64 = 500;
    let step = u64::try_from(period.as_millis()).map_or(LONGEST, |period| period.min(LONGEST));
    // The first two readings follow each other faster than that.
    if step < SHORTEST {
        return at;
    }
    let half = step.div_euclid(2);
    let beats = at.0.saturating_add(half).checked_div(step);
    beats.map_or(at, |beats| Mono(beats.saturating_mul(step)))
}

impl Due {
    fn stopped(&self) -> bool {
        matches!(self.pace, Pace::Idle | Pace::Paused)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECOND: Duration = Duration::from_secs(1);

    fn table(paces: &[(Row, Pace)]) -> Timetable {
        let mut table = Timetable::idle(Mono(0));
        for (row, pace) in paces {
            table.set(Mono(0), *row, *pace);
        }
        table
    }

    /// Reads whatever is due at this time, and says what that was.
    fn read(dues: &mut Dues, now: u64) -> Vec<Row> {
        let rows = dues.due(Mono(now));
        dues.done(rows, Mono(now));
        let all = Row::ALL.iter().copied();
        all.filter(|row| rows.contains(*row)).collect()
    }

    #[test]
    fn rows_that_nearly_meet_share_one_wake_up() {
        let table = table(&[
            (Row::Fast, Pace::Every(SECOND)),
            (Row::Sweep, Pace::Every(SECOND * 5)),
        ]);
        let mut dues = Dues::new(&[Row::Fast, Row::Sweep]);
        assert!(!dues.needed() && dues.next().is_none());
        dues.follow(&table, Mono(100));
        assert_eq!(read(&mut dues, 100), [Row::Fast, Row::Sweep]);
        assert_eq!(read(&mut dues, 979), []);
        // Nearly on time. The next one still comes at 2000, so the error does not add up.
        assert_eq!(read(&mut dues, 985), [Row::Fast]);
        assert_eq!(dues.next(), Some(Mono(2000)));
        for time in [2000, 3000, 4000] {
            assert_eq!(read(&mut dues, time), [Row::Fast]);
        }
        assert_eq!(read(&mut dues, 4990), [Row::Fast, Row::Sweep]);
    }

    #[test]
    fn whoever_begins_later_joins_the_others() {
        let table = table(&[
            (Row::Fast, Pace::Every(SECOND)),
            (Row::Space, Pace::Every(SECOND * 30)),
        ]);
        for (row, begin, next) in [
            (Row::Fast, 5430, 6000),
            (Row::Fast, 5500, 7000),
            (Row::Space, 5430, 35_000),
        ] {
            let mut dues = Dues::new(&[row]);
            dues.follow(&table, Mono(begin));
            assert_eq!(read(&mut dues, begin), [row]);
            assert_eq!(dues.next(), Some(Mono(next)));
        }
        // The second reading of all comes after 150 ms, and then 500 ms is the fastest speed.
        let quick = |ms| beat(Mono(1234), Duration::from_millis(ms));
        assert_eq!((quick(150), quick(500)), (Mono(1234), Mono(1000)));
    }

    #[test]
    fn what_was_missed_is_left_out() {
        let table = table(&[(Row::Fast, Pace::Every(SECOND))]);
        let mut dues = Dues::new(&[Row::Fast]);
        dues.follow(&table, Mono(0));
        read(&mut dues, 0);
        assert_eq!(read(&mut dues, 4600), [Row::Fast]);
        assert_eq!(dues.next(), Some(Mono(6000)));
    }

    #[test]
    fn after_a_late_reading_the_next_one_does_not_follow_at_once() {
        for (period, late, next) in [
            (1000, 1740, 2000),
            (1000, 1760, 3000),
            (1000, 1985, 3000),
            (1000, 2000, 3000),
            (500, 740, 1000),
            (500, 900, 1500),
            // The second reading of all.
            (150, 200, 300),
            (150, 290, 440),
        ] {
            let table = table(&[(Row::Fast, Pace::Every(Duration::from_millis(period)))]);
            let mut dues = Dues::new(&[Row::Fast]);
            dues.follow(&table, Mono(0));
            read(&mut dues, 0);
            assert_eq!(read(&mut dues, late), [Row::Fast]);
            assert_eq!(dues.next(), Some(Mono(next)), "{late} of {period}");
        }
    }

    #[test]
    fn a_change_just_after_a_reading_waits_a_moment() {
        let mut dues = Dues::new(&[Row::Fast, Row::Once]);
        dues.follow(&table(&[(Row::Fast, Pace::Every(SECOND))]), Mono(0));
        read(&mut dues, 0);
        read(&mut dues, 1000);
        dues.look_again(Mono(1010));
        assert_eq!(read(&mut dues, 1010), [Row::Once]);
        assert_eq!(dues.next(), Some(Mono(1250)));
        assert_eq!(read(&mut dues, 1250), [Row::Fast]);
        assert_eq!(dues.next(), Some(Mono(2000)));
    }

    #[test]
    fn a_shorter_period_counts_from_the_last_reading() {
        let mut dues = Dues::new(&[Row::Sweep]);
        dues.follow(&table(&[(Row::Sweep, Pace::Every(SECOND * 5))]), Mono(0));
        read(&mut dues, 0);
        let faster = table(&[(Row::Sweep, Pace::Every(SECOND))]);
        let mut late = dues.clone();
        dues.follow(&faster, Mono(400));
        assert_eq!(dues.next(), Some(Mono(1000)));
        late.follow(&faster, Mono(3000));
        assert_eq!(late.next(), Some(Mono(3000)));
        // The same table again changes nothing.
        read(&mut late, 3000);
        late.follow(&faster, Mono(3500));
        assert_eq!(late.next(), Some(Mono(4000)));
    }

    #[test]
    fn rows_without_a_period_are_read_once() {
        let on_change = table(&[]);
        let mut dues = Dues::new(&[Row::Once, Row::Space]);
        dues.follow(&on_change, Mono(0));
        assert!(dues.needed());
        assert_eq!(read(&mut dues, 0), [Row::Once]);
        assert_eq!(dues.next(), None);
        dues.restart(Mono(50));
        assert_eq!(dues.next(), None);
        // Unless it did not work.
        dues.retry(
            Rows::default().with(Row::Once).with(Row::Space),
            Mono(60_000),
        );
        assert_eq!(dues.next(), Some(Mono(60_000)));
        assert_eq!(read(&mut dues, 60_000), [Row::Once]);
        assert_eq!(dues.next(), None);
    }

    #[test]
    fn a_change_is_looked_at_only_if_somebody_needs_it() {
        let mut dues = Dues::new(&[Row::Once, Row::Minute, Row::Sessions]);
        dues.follow(&table(&[(Row::Minute, Pace::Every(SECOND * 60))]), Mono(0));
        read(&mut dues, 0);
        dues.look_again(Mono(7000));
        assert_eq!(read(&mut dues, 7000), [Row::Minute, Row::Once]);
        // The next minute begins with this reading.
        assert_eq!(dues.next(), Some(Mono(67_000)));
    }

    #[test]
    fn who_asks_for_new_numbers_gets_what_is_not_new() {
        let mut dues = Dues::new(&[Row::Fast, Row::Space, Row::Once]);
        dues.follow(
            &table(&[
                (Row::Fast, Pace::Every(SECOND)),
                (Row::Space, Pace::Every(SECOND * 60)),
            ]),
            Mono(0),
        );
        read(&mut dues, 0);
        read(&mut dues, 1000);
        // The processor was read just before. What is read only once does not come again.
        dues.measure_now(Mono(1200));
        assert_eq!(read(&mut dues, 1200), [Row::Space]);
        dues.measure_now(Mono(1300));
        assert_eq!(read(&mut dues, 1300), [Row::Fast]);
        // The key was held down.
        dues.measure_now(Mono(1330));
        assert_eq!(read(&mut dues, 1330), []);
        assert_eq!(dues.next(), Some(Mono(2000)));
    }

    #[test]
    fn after_sleep_everything_with_a_period_is_due() {
        let mut dues = Dues::new(&[Row::Space]);
        dues.follow(&table(&[(Row::Space, Pace::Every(SECOND * 60))]), Mono(0));
        read(&mut dues, 0);
        assert_eq!(read(&mut dues, 5000), []);
        dues.restart(Mono(5000));
        assert_eq!(read(&mut dues, 5000), [Row::Space]);
        assert_eq!(dues.next(), Some(Mono(65_000)));
    }
}

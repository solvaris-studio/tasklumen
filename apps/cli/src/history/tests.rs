use super::*;
use tasklumen_core::{
    history::{Gap, GapKind, MemStore},
    sim::{SimProbe, Story},
};

const NOW: i64 = 1_766_000_000;

fn last(name: &str) -> Last {
    Last::from_name(name).unwrap()
}

/// The invented 30 days of the demo.
fn store() -> MemStore {
    MemStore::with_past(SimProbe::new(Story::Calm, 7, NOW).past())
}

fn past(store: &MemStore, name: &str, since: Option<i64>) -> Past {
    let range = last_until(last(name), NOW);
    let seen = LookBack::read(store, range, store.gaps(range));
    Past::new(store, last(name), NOW, 2 * HOUR, seen, since)
}

#[test]
fn the_past_of_the_demo_can_be_printed() {
    let (texts, store) = (Texts::english(), store());
    for time in Last::ALL {
        let past = past(&store, time.name, None);
        let text = text::past(&past, &texts, 80);
        println!("--- {}\n{text}", time.name);
        assert!(text.contains(" in the last "), "{text}");
        // Every finding and every app has a line, and no value is missing a text.
        for verdict in past.findings() {
            assert!(text.contains(&texts.short_title(verdict)), "{text}");
        }
        let busy = past.processor.iter().filter(|app| app.mean >= 0.005);
        for app in busy.chain(&past.memory) {
            assert!(text.contains(&*app.name), "{text}");
        }
        assert!(!text.contains("  0%  "), "{text}");
        for rest in ["{", "}", "look-", "past-", "short-"] {
            assert!(!text.contains(rest), "{rest}: {text}");
        }

        let json: serde_json::Value =
            serde_json::from_str(&json::past(&past, &texts).unwrap()).unwrap();
        let findings = json["findings"].as_array().unwrap();
        assert_eq!(findings.len(), past.findings().count());
        for finding in findings {
            assert!(finding["start"].as_i64() <= finding["end"].as_i64());
            assert!(!finding["said"].as_str().unwrap().is_empty());
        }
        assert_eq!(json["format"], 1);
        assert_eq!(json["end"], NOW);
    }
    let month = past(&store, "30d", None);
    assert!(month.findings().count() > 3);
}

#[test]
fn the_days_are_those_of_this_pc_and_gaps_have_a_reason() {
    let texts = Texts::english();
    let store = store();
    let mut past = past(&store, "24h", Some(NOW - 5 * HOUR));
    // 19:33 UTC is 21:33 there.
    past.seen.verdicts.clear();
    past.seen.until = Some(NOW - HOUR);
    past.seen.gaps = vec![
        Gap {
            range: TimeRange {
                start: NOW - 22 * HOUR,
                end: NOW - 12 * HOUR,
            },
            why: GapKind::PcOff,
        },
        // Too short for a line.
        Gap {
            range: TimeRange {
                start: NOW - 3 * HOUR,
                end: NOW - 3 * HOUR + MINUTE,
            },
            why: GapKind::Asleep,
        },
    ];
    past.processor.clear();
    past.memory.clear();
    assert_eq!(
        text::past(&past, &texts, 80),
        "Nothing slowed your PC down in the last 24 hours.\n\
         \n\
         Yesterday\n\
         \x20 23:33 to 9:33  10 h  The PC was off\n\
         \n\
         Recorded since: Today 16:33\n\
         Recorded until: Today 20:33\n"
    );
}

#[test]
fn without_data_it_says_so() {
    let (texts, store) = (Texts::english(), MemStore::default());
    let nothing = "Nothing was recorded in this time.\n";
    assert_eq!(text::past(&past(&store, "7d", None), &texts, 80), nothing);
    let reading = Reading::new(&store, Metric::Cpu, last("1h"), MINUTE, NOW, 0);
    assert_eq!(text::reading(&reading, &texts), nothing);

    // Tasklumen has not run in this time, but before.
    let mut before = past(&store, "1h", None);
    before.seen.until = Some(NOW - 5 * HOUR);
    assert_eq!(
        text::past(&before, &texts, 80),
        format!("{nothing}Recorded until: Today 16:33\n")
    );
}

#[test]
fn every_reading_has_lines_for_people_and_points_for_scripts() {
    let (texts, store) = (Texts::english(), store());
    for &metric in Metric::ALL {
        for last in Last::ALL {
            for step_s in [last.line_s, last.point_s] {
                let reading = Reading::new(&store, metric, last, step_s, NOW, 0);
                let points = &reading.series.points;
                assert_eq!(i64::from(reading.series.step_s), step_s, "{}", last.name);
                assert_eq!(points.len() as i64, last.span_s / step_s, "{}", last.name);
                let newest = points.last().unwrap().0;
                assert!(newest <= NOW && newest + step_s > NOW);
                assert!(
                    points.iter().any(|(_, value)| value.is_some()),
                    "{metric:?}"
                );
            }
        }
        let reading = Reading::new(&store, metric, last("24h"), HOUR, NOW, 2 * HOUR);
        let text = text::reading(&reading, &texts);
        println!("--- {}\n{text}", metric.name());
        // 24 values, two days with a line each, and an empty line between them.
        assert_eq!(text.lines().count(), 27, "{text}");
        assert!(text.starts_with("Yesterday\n"), "{text}");
        let json: serde_json::Value =
            serde_json::from_str(&json::reading(&reading).unwrap()).unwrap();
        assert_eq!(json["metric"], metric.name());
        assert_eq!(json["points"].as_array().unwrap().len(), 24);
    }
}

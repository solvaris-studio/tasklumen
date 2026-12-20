use super::*;
use tasklumen_core::{
    model::Mono,
    sim::{SimProbe, Story},
};

/// The PC of a story, half a minute after its start.
fn snapshot(story: Story) -> Arc<Snapshot> {
    let source = SimProbe::new(story, 7, 1_766_000_000);
    let begins = source.begins().0;
    for second in 0..=30 {
        source.pump(Mono(begins + second * 1000));
    }
    source.latest().unwrap()
}

fn options(sort: Use) -> Options {
    Options {
        sort,
        top: Some(4),
        processes: false,
        json: false,
    }
}

fn found(story: Story, options: &Options) -> Table {
    table(&snapshot(story), options, &Texts::english()).unwrap()
}

#[test]
fn the_app_that_uses_the_most_comes_first() {
    for what in Use::ALL {
        let all = Options {
            top: None,
            ..options(what)
        };
        for processes in [false, true] {
            let all = Options { processes, ..all };
            let found = found(Story::CpuHog, &all);
            let key = |line: &Line| line.of(what).value.unwrap_or(-1.);
            assert!(
                found.lines.is_sorted_by(|a, b| key(a) >= key(b)),
                "{what:?}"
            );
            assert_eq!(found.more, 0);
        }
        assert_eq!(Use::from_name(what.name()), Some(what));
        assert_eq!(Use::ALL[what as usize], what);
    }
    let busy = found(Story::CpuHog, &options(Use::Processor));
    assert_eq!(busy.lines[0].name, "Lanternfish Video");
    let full = found(Story::MemoryPressure, &options(Use::Memory));
    assert_eq!(full.lines[0].name, "Northwind Browser");
}

#[test]
fn the_table_has_a_column_for_everything_that_is_known() {
    let texts = Texts::english();
    let mut apps = found(Story::CpuHog, &options(Use::Processor));
    let text = text::of(&apps, &texts);
    println!("{text}");
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines[0].starts_with("Processor  Memory "), "{text}");
    assert!(lines[0].ends_with("  Name"), "{text}");
    // Without the optional service there is no network for an app.
    assert!(!lines[0].contains("Network"), "{text}");
    assert!(lines[1].contains("  Lanternfish Video"), "{text}");
    // The head, four apps, an empty line and how many more there are.
    assert_eq!(lines.len(), 7, "{text}");
    assert!(lines[6].starts_with("There are "), "{text}");

    // A value that nobody could read is no 0, and a small one neither.
    apps.lines[0].amounts[0].value = None;
    apps.lines[1].amounts[0].value = Some(0.0002);
    apps.lines[2].amounts[0].value = Some(0.);
    let text = text::of(&apps, &texts);
    let begins: Vec<&str> = text
        .lines()
        .skip(1)
        .filter_map(|line| line.split_whitespace().next())
        .collect();
    assert_eq!(begins[..3], ["\u{2014}", "0.1%", "0"], "{text}");
}

#[test]
fn each_process_has_its_number() {
    let each = Options {
        processes: true,
        top: None,
        ..options(Use::Memory)
    };
    let snapshot = snapshot(Story::CpuHog);
    let found = table(&snapshot, &each, &Texts::english()).unwrap();
    let procs = snapshot.procs.data.value().unwrap();
    assert!(!found.lines.is_empty() && found.lines.len() <= procs.rows.len());
    for line in &found.lines {
        let [pid] = line.pids[..] else {
            panic!("{line:?}")
        };
        let row = procs.rows.iter().find(|row| row.id.pid == pid).unwrap();
        assert_eq!(line.name, *row.name);
    }
    let text = text::of(&found, &Texts::english());
    assert!(text.starts_with("PID "), "{text}");
    assert_eq!(text.lines().count(), found.lines.len() + 1);
}

#[test]
fn scripts_get_whole_numbers_and_null() {
    let mut apps = found(Story::CpuHog, &options(Use::Processor));
    apps.lines[1].amounts[2] = Amount {
        value: None,
        partial: false,
    };
    apps.lines[1].amounts[0].partial = true;
    let json: serde_json::Value = serde_json::from_str(&json::of(&apps).unwrap()).unwrap();
    assert_eq!(json["format"], 1);
    assert_eq!(json["more"], apps.more);
    let lines = json["apps"].as_array().unwrap();
    assert_eq!(lines.len(), 4);
    assert_eq!(lines[0]["name"], "Lanternfish Video");
    assert!(lines[0]["cpu"].as_f64().unwrap() > 0.5);
    assert!(lines[0]["memory"].as_u64().unwrap() > 1 << 20);
    assert_eq!(lines[0]["partial"], serde_json::json!([]));
    assert!(lines[1]["disk"].is_null());
    assert_eq!(lines[1]["partial"], serde_json::json!(["cpu"]));
}

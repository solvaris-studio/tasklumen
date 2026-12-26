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
        tree: false,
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
fn a_tree_has_each_process_below_the_one_that_started_it() {
    let tree = Options {
        processes: true,
        tree: true,
        top: None,
        ..options(Use::Memory)
    };
    let snapshot = snapshot(Story::CpuHog);
    let found = table(&snapshot, &tree, &Texts::english()).unwrap();
    let flat = Options {
        tree: false,
        ..tree
    };
    let flat = table(&snapshot, &flat, &Texts::english()).unwrap();
    let numbers = |table: &Table| {
        let pids = table.lines.iter().flat_map(|line| line.pids.clone());
        let mut pids: Vec<u32> = pids.collect();
        pids.sort_unstable();
        pids
    };
    assert_eq!(numbers(&found), numbers(&flat));

    // The lines from the edge down to this one.
    let mut above: Vec<&Line> = Vec::new();
    for line in &found.lines {
        above.truncate(line.depth);
        assert_eq!(above.len(), line.depth, "{line:?}");
        let parent = above.last().map(|parent| parent.pids[0]);
        if line.depth > 0 {
            assert_eq!(line.parent, parent, "{line:?}");
        }
        above.push(line);
    }
    let deepest = found.lines.iter().max_by_key(|line| line.depth).unwrap();
    assert!(deepest.depth > 0);

    let text = text::of(&found, &Texts::english());
    let name = format!("  {}{}", "  ".repeat(deepest.depth), deepest.name);
    assert!(text.lines().any(|line| line.ends_with(&name)), "{text}");
    let json: serde_json::Value = serde_json::from_str(&json::of(&found).unwrap()).unwrap();
    let lines = json["processes"].as_array().unwrap();
    for (line, json) in found.lines.iter().zip(lines) {
        assert_eq!(json["parent"], serde_json::json!(line.parent));
    }
}

#[test]
fn the_branch_that_uses_the_most_comes_first() {
    let line = |pid: u32, parent: Option<u32>, memory: Option<f64>| {
        let nothing = Amount {
            value: None,
            partial: false,
        };
        let mut amounts = [nothing; 5];
        amounts[Use::Memory as usize].value = memory;
        Line {
            name: pid.to_string(),
            pids: vec![pid],
            parent,
            depth: 0,
            amounts,
        }
    };
    let order = |lines: Vec<Line>| -> Vec<(u32, usize)> {
        let tree = tree::of(lines, Use::Memory);
        tree.iter().map(|line| (line.pids[0], line.depth)).collect()
    };
    let lines = vec![
        line(1, None, Some(50.)),
        line(2, Some(3), Some(40.)),
        // Nobody could read it, and it is the parent of the most.
        line(3, None, None),
        line(4, Some(3), Some(5.)),
        line(5, Some(4), Some(60.)),
        // Its parent has ended.
        line(6, Some(99), Some(1.)),
    ];
    let expected = [(3, 0), (4, 1), (5, 2), (2, 1), (1, 0), (6, 0)];
    assert_eq!(order(lines), expected);

    // This cannot be, but a list of processes is not made at one moment.
    let circle = vec![
        line(1, Some(2), Some(1.)),
        line(2, Some(1), Some(2.)),
        line(3, Some(3), Some(3.)),
        line(4, Some(2), Some(4.)),
    ];
    let mut pids: Vec<u32> = order(circle).iter().map(|(pid, _)| *pid).collect();
    pids.sort_unstable();
    assert_eq!(pids, [1, 2, 3, 4]);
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

#[test]
fn a_name_can_neither_hide_nor_write_a_line_of_its_own() {
    use tasklumen_core::model::{ProcList, ProcSnapshot, Sec};

    let mut snapshot = (*snapshot(Story::CpuHog)).clone();
    let procs = snapshot.procs.get().unwrap();
    let mut list = ProcList::from(procs.clone());
    for row in &mut list.rows {
        let name = "\u{202E}gpj.\u{200B}Sync\r\nPID 4\u{E0041}\u{2066}";
        row.name = format!("{name}{}", "W".repeat(300)).into();
    }
    snapshot.procs = Sec::new(snapshot.procs.at, ProcSnapshot::from(list));
    let each = Options {
        processes: true,
        ..options(Use::Memory)
    };
    let texts = output::texts(false);
    let found = table(&snapshot, &each, &texts).unwrap();
    let text = text::of(&found, &texts);
    let for_an_assistant = json::of(&found).unwrap();
    let whole = table(&snapshot, &each, &output::texts(true)).unwrap();
    let for_a_script = json::of(&whole).unwrap();
    for (words, is_whole) in [
        (text, false),
        (for_an_assistant, false),
        (for_a_script, true),
    ] {
        assert!(words.contains("gpj.Sync PID 4WWW"), "{words}");
        assert_eq!(words.contains(&"W".repeat(300)), is_whole, "{words}");
        assert_eq!(words.contains(&"W".repeat(64)), is_whole, "{words}");
        for hidden in ['\u{202E}', '\u{200B}', '\u{E0041}', '\u{2066}'] {
            assert!(!words.contains(hidden), "{hidden:?}");
        }
    }
}

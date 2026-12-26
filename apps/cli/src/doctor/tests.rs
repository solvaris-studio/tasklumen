use super::*;
use tasklumen_core::{
    model::{Collector, Mono},
    sim::{SimProbe, Story},
};

/// What the simulated PC says half a minute after its start.
fn found(app: App) -> Report {
    let source = SimProbe::new(Story::NoService, 7, 1_766_000_000);
    let begins = source.begins().0;
    for second in 0..=30 {
        source.pump(Mono(begins + second * 1000));
    }
    let snapshot = source.latest().unwrap();
    report(
        &snapshot,
        source.statics(),
        app,
        Duration::from_millis(3200),
    )
}

fn part(state: CollectorState, error: Option<u32>) -> CollectorCost {
    CollectorCost {
        collector: Collector::GpuSensors,
        device: Some(77_123),
        cost_ms: Sig::Value(1.),
        stretched: 1,
        state,
        error,
    }
}

#[test]
fn every_reading_is_counted_once() {
    let report = found(App::NotRunning);
    let missing: usize = REASONS.iter().map(|why| report.missing(*why).len()).sum();
    assert_eq!(report.working() + missing, asked().count());
    assert!(report.working() > asked().count() / 2);
    assert!(report.missing(Why::NeedsService).contains(&"proc.net"));
}

#[test]
fn the_report_says_what_is_missing_and_why() {
    let mut report = found(App::Running("0.1.0-beta.3".to_owned()));
    report.broken = vec![
        part(CollectorState::Retrying(3), Some(0x8007_0005)),
        part(CollectorState::Stuck, None),
        part(CollectorState::Retrying(1), Some(5)),
    ];
    let text = text::of_width(&report, 80);
    println!("{text}");
    for line in [
        "Tasklumen 0.1.0-beta.3 is running.",
        "Only the optional service can read it:",
        "  proc.net",
        "  GpuSensors: failed 3 times in a row, error 0x80070005",
        "  GpuSensors: does not answer",
        "  GpuSensors: failed once, error 0x00000005",
    ] {
        assert!(text.lines().any(|one| one == line), "{line}\n{text}");
    }
    assert!(
        text.lines().all(|line| line.chars().count() <= 80),
        "{text}"
    );
    // The number of a device tells one PC from another.
    assert!(!text.contains("77123"), "{text}");
}

/// It goes into public reports.
#[test]
fn it_names_no_app() {
    let source = SimProbe::new(Story::NoService, 7, 1_766_000_000);
    let begins = source.begins().0;
    for second in 0..=30 {
        source.pump(Mono(begins + second * 1000));
    }
    let snapshot = source.latest().unwrap();
    let report = report(
        &snapshot,
        source.statics(),
        App::NotRunning,
        Duration::default(),
    );
    let both = text::of_width(&report, 80) + &json::of(&report).unwrap();
    let procs = snapshot.procs.data.value().unwrap();
    assert!(!procs.rows.is_empty());
    for row in &procs.rows {
        assert!(!both.contains(&*row.name), "{}", row.name);
    }
}

#[test]
fn scripts_get_the_same_numbers() {
    let mut report = found(App::NotRunning);
    report.broken = vec![part(CollectorState::Retrying(2), Some(5))];
    report.disk_counters = Sig::Unavailable(Why::SourceFailed);
    let json: serde_json::Value = serde_json::from_str(&json::of(&report).unwrap()).unwrap();
    assert_eq!(json["format"], 1);
    assert_eq!(json["app"]["state"], "not_running");
    assert_eq!(json["readings"]["all"], asked().count());
    assert_eq!(json["readings"]["working"], report.working());
    assert!(json["disk_counters_right"].is_null());
    let problem = &json["problems"][0];
    assert_eq!(problem["part"], "GpuSensors");
    assert_eq!(
        (&problem["times"], &problem["error"]),
        (&2.into(), &5.into())
    );
}

#[test]
fn the_build_tells_the_versions_of_windows_apart() {
    assert_eq!(windows(19_045), "Windows 10");
    assert_eq!(windows(22_000), "Windows 11");
}

/// A part that has nothing to read on this PC says so each time, and that is no error.
#[test]
fn only_errors_are_problems() {
    let source = SimProbe::new(Story::Calm, 7, 1_766_000_000);
    source.pump(source.begins());
    let mut snapshot = (*source.latest().unwrap()).clone();
    snapshot.self_cost.collectors = vec![
        part(CollectorState::Working, None),
        part(CollectorState::Retrying(4), None),
        part(CollectorState::Retrying(2), Some(5)),
        part(CollectorState::Off, None),
    ];
    let report = report(
        &snapshot,
        source.statics(),
        App::NotRunning,
        Duration::default(),
    );
    let states: Vec<_> = report.broken.iter().map(|part| part.state).collect();
    assert_eq!(states, [CollectorState::Retrying(2), CollectorState::Off]);
    // Nobody has asked, so nobody says that this PC does not have it.
    let text = text::of_width(&report, 80);
    assert!(!text.contains(NOT_ASKED.name()), "{text}");
}

#[test]
fn a_long_name_of_a_device_is_whole_for_a_script() {
    let mut report = found(App::NotRunning);
    let raw = format!("Cobaltine\u{202E}\n{}", "W".repeat(100));
    let mut statics = (*report.statics).clone();
    statics.cpu.name = Sig::Value(raw.into());
    report.statics = Arc::new(statics);
    let whole = format!("Cobaltine {}", "W".repeat(100));
    let json: serde_json::Value = serde_json::from_str(&json::of(&report).unwrap()).unwrap();
    assert_eq!(json["processor"]["name"], whole);
    let text = text::of_width(&report, 200);
    assert!(
        text.contains("Cobaltine WWW") && !text.contains(&whole),
        "{text}"
    );
}

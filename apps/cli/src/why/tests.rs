use super::*;
use std::collections::BTreeSet;
use std::thread;
use std::time::Duration;
use tasklumen_core::model::{Mono, ProbeSource, Recording, SignalId};
use tasklumen_core::replay::Recorder;
use tasklumen_core::rules::{Basis, Evidence};
use tasklumen_core::sim::{Pc, Scenario, SimProbe, Story, pc, scenarios};
use tasklumen_ipc::instance::{AppReply, AppRequest, Packed};
use tasklumen_ipc::version::AppVersion;
use tasklumen_ipc::win::instance::claim_at;

/// What the rules say about a PC after so many seconds.
fn verdict(probe: &SimProbe, seconds: u64) -> Verdict {
    let begins = probe.begins().0;
    for second in 0..=seconds {
        probe.pump(Mono(begins + second * 1000));
    }
    let now = probe.latest().unwrap();
    Verdict::clone(now.verdict.as_ref().unwrap())
}

/// What the rules say about a story of the demo after so many seconds.
fn told(story: Story, seconds: u64) -> Verdict {
    verdict(&SimProbe::new(story, 7, 1_766_000_000), seconds)
}

/// The last verdict of every scenario.
fn everything() -> Vec<(&'static str, Verdict)> {
    thread::scope(|scope| {
        let play = |scenario: Scenario| {
            move || {
                let (name, length) = (scenario.name(), scenario.length_s());
                let probe = SimProbe::play(scenario, 7, 1_766_000_000);
                (name, verdict(&probe, length))
            }
        };
        let all = scenarios().into_iter();
        let threads: Vec<_> = all.map(|one| scope.spawn(play(one))).collect();
        let played = threads.into_iter().map(|thread| thread.join().unwrap());
        played.collect()
    })
}

fn by_app(verdict: Verdict) -> Answer {
    Answer {
        verdict,
        by: By::App,
    }
}

#[test]
fn every_answer_can_be_printed() {
    let texts = Texts::english();
    let all = everything();
    assert!(all.len() > 30, "{} scenarios", all.len());
    let mut with_a_table = 0;
    for (name, verdict) in all {
        let finding = verdict.headline.is_some();
        let also = verdict.also.len();
        let has_rows = verdict.headline.iter().any(|one| !one.evidence.is_empty());
        let answer = by_app(verdict);
        for width in [20, 40, 80, 200] {
            let text = text::of(&answer, &texts, width, false);
            let widest = text.lines().map(unicode_width::UnicodeWidthStr::width);
            // Only a word that is longer than the line makes it wider. These have none.
            assert!(
                width < 40 || widest.max().unwrap() <= width,
                "{name}: {text}"
            );
            assert!(!text.contains(['{', '}', '<', '>']), "{name}: {text}");
            assert_eq!(text.matches("\n- ").count(), also, "{name}: {text}");
            assert!(
                !text.contains("\n\n\n") && !text.ends_with("\n\n"),
                "{name}"
            );
        }
        let details = text::of(&answer, &texts, 80, true);
        if has_rows {
            with_a_table += 1;
            assert!(details.contains("\n\nReading"), "{name}: {details}");
            for evidence in answer.verdict.headline.iter().flat_map(|one| &one.evidence) {
                if let Evidence::Limit { signal, .. } = evidence {
                    assert!(!details.contains(signal.name()), "{name}: {details}");
                }
            }
        }

        let json: serde_json::Value =
            serde_json::from_str(&json::of(&answer, &texts).unwrap()).unwrap();
        assert_eq!(json["format"], 1);
        assert_eq!(json["measured_by"], "app");
        assert_eq!(json["headline"].is_object(), finding, "{name}");
        assert_eq!(json["also"].as_array().unwrap().len(), also, "{name}");
        assert_eq!(json["state"] == "finding", finding, "{name}");
        // The same sentence for people and for scripts.
        let sentence = json["sentence"]["text"].as_str().unwrap();
        let printed = text::of(&answer, &texts, 10_000, false).replace('\n', " ");
        assert!(printed.starts_with(sentence), "{name}: {printed}");
    }
    assert!(with_a_table > 10, "{with_a_table} with evidence");
}

#[test]
fn a_finding_looks_like_this() {
    let answer = by_app(told(Story::MemoryPressure, 40));
    let texts = Texts::english();
    let shown = text::of(&answer, &texts, 60, true);
    let expected = include_str!("memory.txt");
    assert_eq!(shown, expected.replace("\r\n", "\n"), "\n{shown}");
    let shown = json::of(&answer, &texts).unwrap();
    let shown = shown.replace(env!("CARGO_PKG_VERSION"), "1.2.3");
    let expected = include_str!("memory.json");
    assert_eq!(shown, expected.replace("\r\n", "\n"), "\n{shown}");
}

#[test]
fn a_reading_that_is_missing_is_named() {
    let scenario = Scenario::on(Pc::laptop(), "the memory cannot be read")
        .always(pc().hides(SignalId::MemAvailable));
    let answer = by_app(verdict(&SimProbe::play(scenario, 7, 1_766_000_000), 40));
    let texts = Texts::english();
    let text = text::of(&answer, &texts, 80, false);
    assert!(text.contains("\nMissing: memory.\n"), "{text}");
    let json: serde_json::Value =
        serde_json::from_str(&json::of(&answer, &texts).unwrap()).unwrap();
    assert_eq!(json["reason"]["name"], "why-unsure-missing");
    assert_eq!(json["reason"]["text"], "Missing: memory.");
}

#[test]
fn a_short_look_says_that_it_was_short() {
    let texts = Texts::english();
    let sure = |verdict: &Verdict, by| {
        let answer = Answer {
            verdict: verdict.clone(),
            by,
        };
        text::sure(&answer, &texts)
    };
    let here = By::Here { seconds: 10 };
    let calm = told(Story::Calm, 12);
    assert_eq!(calm.state, VerdictState::Calm);
    assert_eq!(sure(&calm, By::App), None);
    assert_eq!(
        sure(&calm, here).as_deref(),
        Some("Measured for 10 seconds.")
    );

    let early = Verdict {
        early: true,
        basis: Some(Basis::Measured {
            s: 10,
            of: Some(15),
        }),
        ..told(Story::MemoryPressure, 40)
    };
    assert_eq!(
        sure(&early, By::App).as_deref(),
        Some("Early result, still measuring: 10 of 15 seconds.")
    );
    assert_eq!(
        sure(&early, here).as_deref(),
        Some("Early result, measured for only 10 seconds.")
    );
}

#[test]
fn it_measures_until_there_is_an_answer() {
    let seconds = Duration::from_secs;
    let found = told(Story::MemoryPressure, 40);
    let ended = Verdict {
        ended: true,
        ..found.clone()
    };
    let early = Verdict {
        early: true,
        ..found.clone()
    };
    let is_over = measure::is_over;
    assert!(!is_over(&found, seconds(9)) && is_over(&found, seconds(10)));
    for open in [&Verdict::checking(), &early, &ended] {
        assert!(!is_over(open, seconds(19)) && is_over(open, seconds(20)));
    }
}

fn own_name(what: &str) -> String {
    format!(r"Local\Tasklumen.Tl.{what}.{}", std::process::id())
}

/// The whole verdict goes through the pipe, for every scenario.
#[test]
fn the_running_app_gives_the_answer() {
    let name = own_name("answer");
    assert_eq!(measure::ask_the_app(&name), None);
    let mut app = claim_at(&name, &AppVersion::this().unwrap())
        .unwrap()
        .unwrap();
    let all = everything();
    let kinds: BTreeSet<_> = all
        .iter()
        .flat_map(|(_, verdict)| verdict.headline.iter().chain(&verdict.also))
        .flat_map(|finding| &finding.evidence)
        .map(|evidence| match evidence {
            Evidence::Limit { .. } => "limit",
            Evidence::App { .. } => "app",
            Evidence::Process { .. } => "process",
        })
        .collect();
    let expected: Vec<_> = all.iter().map(|(_, verdict)| verdict.clone()).collect();
    let mut answers = expected.clone().into_iter();
    app.serve(move |request| match request {
        AppRequest::Why => Some(AppReply::Why(Packed::of(&answers.next()?)?)),
        _ => None,
    })
    .unwrap();
    for ((name_of, _), verdict) in all.iter().zip(expected) {
        assert_eq!(
            measure::ask_the_app(&name),
            Some(by_app(verdict)),
            "{name_of}"
        );
    }
    assert!(kinds.len() >= 2, "{kinds:?}");
}

#[test]
fn an_app_that_has_just_started_is_asked_again() {
    let name = own_name("again");
    let mut app = claim_at(&name, &AppVersion::this().unwrap())
        .unwrap()
        .unwrap();
    let calm = told(Story::Calm, 12);
    let mut answers = [Verdict::checking(), Verdict::checking(), calm.clone()].into_iter();
    app.serve(move |request| match request {
        AppRequest::Why => Some(AppReply::Why(Packed::of(&answers.next()?)?)),
        _ => None,
    })
    .unwrap();
    assert_eq!(measure::ask_the_app(&name), Some(by_app(calm)));
}

#[test]
fn another_version_is_not_asked() {
    let name = own_name("other");
    let mut app = claim_at(&name, &AppVersion::new("9.9.9").unwrap())
        .unwrap()
        .unwrap();
    app.serve(|_| panic!("nobody asks")).unwrap();
    assert_eq!(measure::ask_the_app(&name), None);
}

/// A recording of a story of the demo.
fn recorded(story: Story, seconds: u64) -> Recording {
    let probe = SimProbe::new(story, 7, 1_766_000_000);
    let begins = probe.begins().0;
    let mut recorder = Recorder::default();
    let snapshots: Vec<_> = (0..=seconds)
        .map(|second| {
            probe.pump(Mono(begins + second * 1000));
            recorder.anonymous(&probe.latest().unwrap())
        })
        .collect();
    Recording {
        header: Recorder::header(&probe.statics(), &snapshots[0]),
        snapshots,
    }
}

#[test]
fn a_recording_says_the_same_as_the_pc_did() {
    let texts = Texts::english();
    for story in [Story::Calm, Story::CpuHog, Story::MemoryPressure] {
        let played = play::play(recorded(story, 60)).unwrap();
        assert_eq!(played.seconds, 60);
        assert!(played.then.is_none(), "{story:?}: {:?}", played.then);
        let first = &played.moments[0];
        assert_eq!(first.at, 0);
        assert_eq!(first.answer.verdict.state, VerdictState::Checking);
        assert!(played.moments.is_sorted_by(|a, b| a.at < b.at), "{story:?}");
        let last = played.moments.last().unwrap();
        assert_eq!(
            last.answer.verdict.variant(),
            told(story, 60).variant(),
            "{story:?}"
        );
        let text = play::text(&played, &texts, 80);
        println!("{text}");
        assert!(text.starts_with("60 seconds on a PC with Windows build "));
        assert!(text.contains("\n   0 s  Checking"), "{text}");
        assert!(text.lines().all(|line| line.len() == line.trim_end().len()));
        assert!(!text.contains("\n\n\n") && text.ends_with('\n') && !text.ends_with("\n\n"));

        let json = json::of_recording(&played, &texts).unwrap();
        let json: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(json["recording"]["seconds"], 60);
        let moments = json["moments"].as_array().unwrap();
        assert_eq!(moments.len(), played.moments.len());
        assert_eq!(moments[0]["state"], "checking");
        assert_eq!(moments[0]["measured_by"], "recording");
        assert!(json["then"].is_null());
    }
}

#[test]
fn it_shows_where_other_rules_said_something_else() {
    let mut recording = recorded(Story::MemoryPressure, 60);
    // The Tasklumen that recorded this PC saw nothing wrong until half a minute had gone.
    let calm = told(Story::Calm, 60);
    for snapshot in &mut recording.snapshots[..30] {
        snapshot.verdict = Some(calm.clone().into());
    }
    let played = play::play(recording).unwrap();
    let then = played.then.as_ref().unwrap();
    // While the rules of today are still checking, nothing can be compared.
    assert!(then.at > 0 && then.at < 30, "{then:?}");
    assert_eq!(then.answer.verdict, calm);
    let text = play::text(&played, &Texts::english(), 200);
    let expected = format!(
        "\nWhile it was recorded, Tasklumen said something else at {} s: Your PC is running normally.",
        then.at
    );
    assert!(text.contains(&expected), "{text}");
}

#[test]
fn a_file_that_is_no_recording_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("recording.jsonl");
    let why = || format!("{:#}", play::read(&file).unwrap_err());
    assert!(why().starts_with("The recording could not be opened"));
    std::fs::write(&file, "Hello\n").unwrap();
    assert!(why().starts_with("This is no recording of Tasklumen: line 1"));
    let header = recorded(Story::Calm, 1).header.to_line().unwrap();
    std::fs::write(&file, header + "\n").unwrap();
    assert_eq!(why(), "Nothing was measured in this recording");
}

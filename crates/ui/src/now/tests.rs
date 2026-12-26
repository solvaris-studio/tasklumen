use super::{Chart, NAMED, aloud, block, chart, readings, sentence};
use std::sync::Arc;
use tasklumen_core::model::{GpuKind, Mono, ProbeSource, Ratio, Sec, Sig, SignalId, Why};
use tasklumen_core::rules::{Arg, Picture, Unsure, VerdictState};
use tasklumen_core::sim::{Pc, Scenario, SimProbe, Story, app, pc};
use tasklumen_i18n::Texts;

/// The simulated PC after this many seconds.
fn after(story: Story, seconds: u64) -> SimProbe {
    run(SimProbe::new(story, 7, 1_766_000_000), seconds)
}

fn run(source: SimProbe, seconds: u64) -> SimProbe {
    let begins = source.begins().0;
    for second in 0..=seconds {
        source.pump(Mono(begins + second * 1000));
    }
    source
}

#[test]
fn while_checking_the_block_counts_the_seconds() {
    let texts = Texts::english();
    let none = block(None, &texts);
    assert_eq!(none.progress, Some((0, 10)));
    assert!(none.button.is_none() && none.reason.is_none());
    let source = after(Story::Calm, 3);
    let snapshot = source.latest();
    let progress = block(snapshot.as_deref(), &texts).progress;
    assert!(
        matches!(progress, Some((count, 10 | 20)) if count >= 1),
        "{progress:?}"
    );
}

#[test]
fn a_finding_has_its_reason_how_sure_a_button_and_a_note() {
    let texts = Texts::english();
    let source = after(Story::CpuHog, 60);
    let snapshot = source.latest();
    let verdict = snapshot
        .as_ref()
        .and_then(|snapshot| snapshot.verdict.clone())
        .unwrap();
    assert_eq!(
        verdict.state,
        VerdictState::Finding,
        "{}",
        sentence(snapshot.as_deref(), &texts).plain()
    );
    let block = block(snapshot.as_deref(), &texts);
    assert!(block.reason.is_some());
    let sure = block.sure.unwrap();
    assert!(
        sure.ends_with("sure, measured for 45 seconds.") || sure.contains("sure, measured for"),
        "{sure}"
    );
    let button = block.button.unwrap();
    assert!(!button.outlined);
    assert!(
        !button.label.contains('{') && !button.label.starts_with("action-"),
        "{}",
        button.label
    );
    assert!(block.note.is_some_and(|note| !note.starts_with("note-")));
}

#[test]
fn the_calm_page_offers_to_say_that_it_still_feels_slow() {
    let texts = Texts::english();
    let source = after(Story::Calm, 40);
    let snapshot = source.latest();
    let block = block(snapshot.as_deref(), &texts);
    let button = block.button.unwrap();
    assert!(button.outlined);
    assert_eq!(button.label, texts.text("action-feels-slow", &[]).unwrap());
}

#[test]
fn every_reading_has_a_value_or_a_dash() {
    let texts = Texts::english();
    let source = after(Story::Calm, 5);
    let snapshot = source.latest();
    let readings = readings(snapshot.as_deref(), &texts);
    assert_eq!(readings[0].name, "Processor");
    for reading in &readings {
        assert!(!reading.value.is_empty());
        assert!(reading.fill.is_none_or(|fill| (0. ..=1.).contains(&fill)));
    }
    assert!(
        readings[1]
            .detail
            .as_ref()
            .is_some_and(|detail| detail.contains(" / "))
    );
    let empty = super::readings(None, &texts);
    assert!(empty.iter().all(|reading| reading.value == super::MISSING));
}

#[test]
fn apps_without_a_column_join_the_bundle() {
    let texts = Texts::english();
    let source = after(Story::MemoryPressure, 30);
    let snapshot = source.latest();
    let names = |named: usize| match chart(snapshot.as_deref(), &texts, named) {
        Some(Chart::Columns(bars)) => bars.into_iter().map(|bar| bar.name).collect::<Vec<_>>(),
        other => panic!("no columns: {other:?}"),
    };
    let (all, one) = (names(NAMED), names(1));
    assert_eq!(all.len(), NAMED + 2);
    assert_eq!(
        one,
        [all[0].clone(), all[NAMED].clone(), all[NAMED + 1].clone()]
    );
    assert_eq!(one[0], "Northwind Browser");
}

#[test]
fn the_line_of_a_reading_over_time_has_the_words_of_its_signal() {
    use SignalId::*;
    let texts = Texts::english();
    let mut snapshot = (*after(Story::CpuHog, 60).latest().unwrap()).clone();
    let mut line = |signal: SignalId, value: Arg| {
        let verdict = Arc::make_mut(snapshot.verdict.as_mut().unwrap());
        verdict.proof.as_mut().unwrap().picture = Picture::Series {
            signal,
            step_s: 1,
            values: vec![Some(0.01); 60],
            now: value.clone(),
            limit: Some(value),
        };
        match chart(Some(&snapshot), &texts, NAMED) {
            Some(Chart::Series { limit, .. }) => limit.map(|(_, words)| words),
            other => panic!("{signal:?}: {other:?}"),
        }
    };
    let share = |part: f32| Arg::Share(Ratio::try_from(part).unwrap());
    // What the rules show over time with a line.
    let shown = [
        (CpuInterrupts, share(0.15), "Too many from here: 15%"),
        (CpuLimit, share(1.), "Normal speed"),
        (ThermalLimit, share(1.), "Normal speed"),
        (DiskActive, share(0.9), "Very busy from here"),
        (GpuLoad, share(0.95), "Very busy from here"),
        (DiskLatency, Arg::Latency(0.025), "Slow from here: "),
        (NicRx, Arg::Bits(8e8), "Counts as full from here: "),
        (NicTx, Arg::Bits(8e8), "Counts as full from here: "),
        (TcpResent, share(0.02), "Unreliable from here: 2%"),
    ];
    for signal in SignalId::ALL {
        match shown.iter().find(|(of, ..)| of == signal) {
            Some((_, limit, expected)) => {
                let words = line(*signal, limit.clone()).unwrap();
                assert!(words.starts_with(expected), "{signal:?}: {words}");
                assert_eq!(words.len() > expected.len(), expected.ends_with(' '));
            }
            None => assert_eq!(line(*signal, share(0.5)), None, "{signal:?}"),
        }
    }
}

#[test]
fn a_reading_that_is_missing_is_named_in_every_language() {
    for (signal, name) in [
        (SignalId::CpuTotal, "reading-processor"),
        (SignalId::MemAvailable, "reading-memory"),
        (SignalId::DiskActive, "reading-disk"),
    ] {
        let scenario = Scenario::on(Pc::laptop(), "a reading fails").always(pc().hides(signal));
        let source = run(SimProbe::play(scenario, 7, 1_766_000_000), 40);
        let snapshot = source.latest();
        let state = super::verdict(snapshot.as_deref()).state;
        assert_eq!(state, VerdictState::NotSure(Unsure::Blind), "{signal}");
        for tag in ["en", "he", "de", "es", "fr", "pt", "ru", "zh", "ja"] {
            let texts = Texts::for_languages(&[tag]);
            assert!(texts.language().starts_with(tag));
            let reason = block(snapshot.as_deref(), &texts).reason.unwrap().plain();
            let name = tasklumen_i18n::unmarked(&texts.text(name, &[]).unwrap());
            assert!(reason.contains(&name), "{tag}: {reason}");
            let aloud = aloud(snapshot.as_deref(), &texts);
            assert!(!aloud.contains(['{', '$']), "{tag}: {aloud}");
        }
    }
}

#[test]
fn without_a_graphics_card_there_is_a_dash_and_not_zero() {
    let texts = Texts::english();
    let scenario = Scenario::on(Pc::laptop(), "only the AI processor works")
        .always(app("Orchardline Photos").takes_ai_processor(1.0));
    let source = run(SimProbe::play(scenario, 7, 1_766_000_000), 10);
    let mut snapshot = (*source.latest().unwrap()).clone();
    let mut gpus = snapshot.gpus.data.value().unwrap().to_vec();
    gpus.retain(|gpu| gpu.kind == GpuKind::Npu);
    assert!(gpus.len() == 1 && gpus[0].load.value().unwrap().get() > 0.9);
    snapshot.gpus = Sec::new(snapshot.gpus.at, gpus);
    let [.., graphics] = readings(Some(&snapshot), &texts);
    assert_eq!(graphics.value, super::MISSING);
    assert_eq!(graphics.fill, None);
}

#[test]
fn a_processor_for_ai_is_not_the_graphics() {
    let texts = Texts::english();
    let scenario = Scenario::on(Pc::laptop(), "the AI processor works")
        .always(app("Orchardline Photos").takes_ai_processor(1.0));
    let source = run(SimProbe::play(scenario, 7, 1_766_000_000), 10);
    let mut snapshot = (*source.latest().unwrap()).clone();
    let mut gpus = snapshot.gpus.data.value().unwrap().to_vec();
    let load = |kind| {
        let one = gpus.iter().find(|gpu| gpu.kind == kind).unwrap();
        one.load.value().unwrap().get()
    };
    let (card, other) = (load(GpuKind::Gpu), load(GpuKind::Npu));
    assert!(card < 0.5 && other > 0.9, "{card} and {other}");
    let shown = texts.units().share(card);
    assert_eq!(readings(Some(&snapshot), &texts)[4].value, shown);

    for gpu in gpus.iter_mut().filter(|gpu| gpu.kind == GpuKind::Npu) {
        gpu.load = Sig::Unavailable(Why::SourceFailed);
    }
    snapshot.gpus = Sec::new(snapshot.gpus.at, gpus);
    assert_eq!(readings(Some(&snapshot), &texts)[4].value, shown);
}

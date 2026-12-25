use super::*;
use std::sync::Arc;
use tasklumen_core::model::{Mono, ProbeSource};
use tasklumen_core::rules::{ArgName, Finding, VariantId, Verdict};
use tasklumen_core::sim::{SimProbe, Story, scenarios};

/// A simulated PC after this many seconds, and the last minute as the view keeps it.
fn after(story: Story, seconds: u64) -> (SimProbe, Recent) {
    let source = SimProbe::new(story, 7, 1_766_000_000);
    let begins = source.begins().0;
    let mut recent = Recent::default();
    for second in 0..=seconds {
        source.pump(Mono(begins + second * 1000));
        if let Some(snapshot) = source.latest() {
            recent.push(&snapshot);
        }
    }
    (source, recent)
}

#[test]
fn the_last_minute_has_sixty_columns_and_forgets_older_ones() {
    let (_, recent) = after(Story::CpuHog, 90);
    let cpu = recent.series(|moment| moment.cpu);
    assert_eq!(cpu.len(), SECONDS);
    assert!(cpu.iter().all(Option::is_some), "{cpu:?}");
    assert!(recent.moments.len() <= SECONDS);

    // A second that is not there stays empty instead of being drawn at zero.
    let (_, mut short) = after(Story::Calm, 5);
    let newest = short.moments.back().unwrap().clone();
    short.moments.push_back(Moment {
        second: newest.second + 3,
        ..newest
    });
    let cpu = short.series(|moment| moment.cpu);
    assert!(cpu[SECONDS - 1].is_some());
    assert!(cpu[SECONDS - 2].is_none() && cpu[SECONDS - 3].is_none());
    assert!(cpu[SECONDS - 4].is_some());
}

#[test]
fn a_scale_by_value_ends_at_one_two_or_five_with_two_to_five_steps() {
    let scale = |highest| {
        let scale = Scale::by_value(highest, 0.);
        (scale.top, (scale.top / scale.step).round())
    };
    assert_eq!(scale(0.9), (1., 5.));
    assert_eq!(scale(1.9), (2., 4.));
    assert_eq!(scale(3.), (5., 5.));
    assert_eq!(scale(4.9), (10., 5.));
    assert_eq!(scale(700.), (1000., 5.));
    // A quiet chart keeps its least scale.
    let quiet = Scale::by_value(0., 1e6);
    assert_eq!(quiet.top, 1e6);
    for highest in [0.013, 0.2, 7.5, 61., 333., 12_345.] {
        let (top, steps) = scale(highest);
        assert!(top >= highest * 1.05 * 0.999, "{highest} {top}");
        assert!((2. ..=5.).contains(&steps), "{highest} {steps}");
    }
}

#[test]
fn the_list_has_every_device_with_its_reading_and_lights_only_what_a_rule_reports() {
    let texts = Texts::english();
    let (source, _) = after(Story::CpuHog, 40);
    let snapshot = source.latest();
    let entries = entries(snapshot.as_deref(), &source.statics(), &texts);
    assert_eq!(entries[0].view, PerfView::Cpu);
    assert_eq!(entries[0].name, "Processor");
    assert!(entries[0].reading.ends_with('%'));
    assert_eq!(entries[1].view, PerfView::Memory);
    assert!(entries[1].reading.contains(" / "), "{}", entries[1].reading);
    let disk = entries
        .iter()
        .find(|entry| matches!(entry.view, PerfView::Disk(_)))
        .expect("the PC has a disk");
    assert!(disk.name.starts_with("Disk "), "{}", disk.name);
    assert!(
        entries
            .iter()
            .all(|entry| entry.fill.is_none_or(|fill| (0. ..=1.).contains(&fill)))
    );
    assert!(entries.iter().filter(|entry| entry.lit).count() <= 1);
}

fn plain(sentence: &Sentence) -> String {
    sentence
        .paragraphs
        .iter()
        .flatten()
        .map(|span| span.text.as_str())
        .collect()
}

#[test]
fn each_page_begins_with_the_sentence_of_the_engine_and_the_name_of_its_device() {
    let texts = Texts::english();
    let (source, _) = after(Story::CpuHog, 40);
    let snapshot = source.latest();
    let statics = source.statics();
    let processor = head(PerfView::Cpu, snapshot.as_deref(), &statics, &texts);
    let processor = plain(&processor);
    assert!(processor.starts_with("The processor is "), "{processor}");
    for entry in entries(snapshot.as_deref(), &statics, &texts) {
        let marked = head(entry.view, snapshot.as_deref(), &statics, &texts);
        let words = plain(&marked);
        assert!(!words.contains("head-") && !words.contains('{'), "{words}");
        // The word for the device is marked, so that it can be strong.
        let res = marked.paragraphs.iter().flatten().any(|span| span.res);
        assert!(res, "{words}");
    }
}

#[test]
fn the_chart_of_the_processor_counts_to_100_percent_with_the_line_of_the_rules() {
    let texts = Texts::english();
    let (source, recent) = after(Story::CpuHog, 70);
    let snapshot = source.latest();
    let charts = charts(PerfView::Cpu, snapshot.as_deref(), &recent, &texts);
    let chart = &charts[0];
    assert_eq!(chart.height, 240.);
    let ticks: Vec<&str> = chart.ticks.iter().map(|tick| tick.1.as_str()).collect();
    assert_eq!(ticks, ["0", "20", "40", "60", "80", "100"]);
    assert_eq!(chart.unit, "%");
    let (at, words) = chart.limit.clone().expect("a rule counts from 85%");
    assert!((at - 0.85).abs() < 0.01, "{at}");
    assert_eq!(words, "Very busy from here");
    let line = &chart.lines[0];
    assert_eq!(line.values.len(), SECONDS);
    let inside = |value: &f32| (0. ..=1.).contains(value);
    assert!(line.values.iter().flatten().all(inside));
    assert_eq!(line.now, line.values[SECONDS - 1]);
    let stat = chart.stat.clone().unwrap();
    assert!(
        stat.starts_with("Lowest ") && stat.contains("highest"),
        "{stat}"
    );
}

#[test]
fn every_device_has_its_charts_and_facts_and_no_fact_is_zero_when_it_is_missing() {
    let texts = Texts::english();
    let (source, recent) = after(Story::MemoryPressure, 30);
    let snapshot = source.latest();
    let statics = source.statics();
    for entry in entries(snapshot.as_deref(), &statics, &texts) {
        let drawn = charts(entry.view, snapshot.as_deref(), &recent, &texts);
        assert!(!drawn.is_empty(), "{:?}", entry.view);
        let two = matches!(entry.view, PerfView::Nic(_));
        assert_eq!(drawn[0].lines.len(), if two { 2 } else { 1 });
        for fact in facts(entry.view, snapshot.as_deref(), &statics, &texts) {
            assert!(!fact.name.starts_with("fact-"), "{}", fact.name);
            match &fact.why {
                Some(why) => {
                    assert_eq!(fact.value, MISSING);
                    assert!(!why.starts_with("missing-"));
                }
                None => assert_ne!(fact.value, MISSING),
            }
        }
    }
}

#[test]
fn the_busiest_apps_are_compared_with_the_first() {
    let texts = Texts::english();
    let (source, _) = after(Story::CpuHog, 40);
    let snapshot = source.latest();
    let busy = busiest(PerfView::Cpu, snapshot.as_deref(), &texts, 3).unwrap();
    assert_eq!(busy.len(), 3);
    assert_eq!(busy[0].name, "Lanternfish Video");
    assert_eq!(busy[0].share, 1.);
    assert!(busy.windows(2).all(|pair| pair[0].share >= pair[1].share));
}

#[test]
fn the_cores_show_each_load_with_the_highest_of_the_minute() {
    let texts = Texts::english();
    let (source, recent) = after(Story::CpuHog, 40);
    let snapshot = source.latest();
    let cores = cores(snapshot.as_deref(), &source.statics(), &recent, &texts).unwrap();
    assert!(!cores.loads.is_empty());
    assert!(cores.loads.iter().all(|(now, high)| now <= high));
    assert!(cores.heading.contains("cores"), "{}", cores.heading);
}

#[test]
fn squarified_tiles_fill_their_place_in_proportion_without_overlapping() {
    let within = Rect {
        x: 10.,
        y: 0.,
        w: 400.,
        h: 180.,
    };
    let values = [50., 30., 10., 6., 3., 1.];
    let tiles = squarify(&values, within);
    assert_eq!(tiles.len(), values.len());
    let total: f32 = values.iter().sum();
    for (tile, value) in tiles.iter().zip(values) {
        let share = tile.w * tile.h / (within.w * within.h);
        assert!((share - value / total).abs() < 1e-3, "{tile:?}");
        assert!(tile.x >= within.x - 1e-3 && tile.x + tile.w <= within.x + within.w + 1e-3);
        assert!(tile.y >= -1e-3 && tile.y + tile.h <= within.h + 1e-3);
    }
    for (at, a) in tiles.iter().enumerate() {
        for b in &tiles[at + 1..] {
            let apart = a.x + a.w <= b.x + 1e-3
                || b.x + b.w <= a.x + 1e-3
                || a.y + a.h <= b.y + 1e-3
                || b.y + b.h <= a.y + 1e-3;
            assert!(apart, "{a:?} {b:?}");
        }
    }
}

#[test]
fn the_memory_map_is_as_wide_as_the_memory_in_use_and_ends_with_what_is_free() {
    let texts = Texts::english();
    let (source, _) = after(Story::MemoryPressure, 30);
    let snapshot = source.latest();
    let map = map(snapshot.as_deref(), &texts, 656., 186.).unwrap();
    let names: Vec<&str> = map.groups.iter().map(|group| group.name.as_str()).collect();
    assert_eq!(names, ["Apps", "Background", "Windows"]);
    let mut x = 0.;
    for group in &map.groups {
        assert!((group.x - x).abs() < 1e-3);
        x += group.w;
        for tile in &group.tiles {
            assert!(tile.at.x >= group.x - 1e-3);
            assert!(tile.at.x + tile.at.w <= group.x + group.w + 1e-2);
        }
    }
    assert!((map.free.0 - x).abs() < 1e-3 && x <= 656.);
    let mem = snapshot.as_ref().unwrap().mem.get().unwrap();
    let used = (mem.total - mem.available) as f32 / mem.total as f32 * 656.;
    assert!((x - used).abs() < 2., "{x} {used}");
    assert_eq!(map.ticks.first().unwrap().0, 0.);
    let last = map.ticks.last().unwrap().1.clone();
    assert!(last.is_some_and(|words| words.ends_with("GB")));
}

#[test]
fn a_chart_in_words_never_says_zero_for_a_second_without_a_reading() {
    let texts = Texts::english();
    let title = || "Speed in the last minute".to_owned();
    let write = |value: f32| Unit::Share.write(&texts, value);
    let heard = |values: &[Option<f32>], limit: Option<f32>| {
        let now = values.last().copied().flatten().map(write);
        heard_series(&texts, title(), values, now, limit.map(write), write)
    };
    let values = [None, Some(1.), Some(0.6), Some(0.62)];
    assert_eq!(
        heard(&values, None),
        "Speed in the last minute. Now 62%, lowest 60%, highest 100%."
    );
    assert_eq!(
        heard(&values, Some(0.85)),
        "Speed in the last minute. Now 62%, lowest 60%, highest 100%. The mark is at 85%."
    );
    assert_eq!(
        heard(&[Some(0.6), Some(0.62), None], None),
        "Speed in the last minute. Now no reading, lowest 60%, highest 62%."
    );
    assert_eq!(
        heard(&[None, None], Some(0.85)),
        "Speed in the last minute. No reading in this time."
    );
}

#[test]
fn a_missing_value_says_why_in_every_language() {
    let english = Texts::english();
    let said = |why| super::heard(&english, "Temperature", Err(why));
    assert_eq!(
        said(Why::NotSupported),
        "Temperature cannot be read, not available on this PC"
    );
    assert_eq!(said(Why::NotSampledYet), "Temperature, measuring");
    for language in [
        "en-US", "de-DE", "es-ES", "fr-FR", "he-IL", "ja-JP", "pt-BR", "ru-RU", "zh-CN",
    ] {
        let texts = Texts::for_languages(&[language]);
        assert_eq!(texts.language(), language);
        let name = text(&texts, "fact-temperature");
        let mut all = Vec::new();
        for why in [
            Why::NotSampledYet,
            Why::NotSupported,
            Why::NeedsService,
            Why::AccessDenied,
            Why::SourceFailed,
            Why::Paused,
        ] {
            let words = super::heard(&texts, &name, Err(why));
            assert!(words.contains(&name), "{words}");
            assert!(words.chars().count() > name.chars().count() + 2, "{words}");
            assert!(!words.contains(MISSING) && !words.contains('{'), "{words}");
            // Each reason has words of its own, and names keep their capital within a line.
            assert!(
                !words.contains("windows") && !words.contains("tasklumen"),
                "{words}"
            );
            assert!(!all.contains(&words), "{words}");
            all.push(words);
        }
    }
}

#[test]
fn every_part_of_a_page_has_words_for_the_reader() {
    let texts = Texts::english();
    let (source, recent) = after(Story::MemoryPressure, 30);
    let snapshot = source.latest();
    let statics = source.statics();
    for entry in entries(snapshot.as_deref(), &statics, &texts) {
        assert!(entry.heard.contains(&entry.name), "{}", entry.heard);
        for chart in charts(entry.view, snapshot.as_deref(), &recent, &texts) {
            // One sentence for each series, and one for the mark.
            assert_eq!(chart.heard.matches(". Now ").count(), chart.lines.len());
            assert_eq!(
                chart.heard.contains("The mark is at"),
                chart.limit.is_some()
            );
        }
        for fact in facts(entry.view, snapshot.as_deref(), &statics, &texts) {
            assert!(fact.heard.starts_with(&fact.name), "{}", fact.heard);
            assert!(!fact.heard.contains(MISSING), "{}", fact.heard);
        }
    }
    let cores = cores(snapshot.as_deref(), &statics, &recent, &texts).unwrap();
    assert_eq!(cores.heard.len(), cores.loads.len().div_ceil(cores.threads));
    let map = map(snapshot.as_deref(), &texts, 656., 186.).unwrap();
    let tiles: usize = map.groups.iter().map(|group| group.tiles.len()).sum();
    assert_eq!(map.heard.len(), tiles + map.groups.len() + 1);
}

/// Little memory, with a sentence about it, and the same moment to change its verdict.
fn low_memory() -> (Snapshot, Arc<Statics>) {
    let (source, _) = after(Story::MemoryPressure, 60);
    let snapshot = source.latest().unwrap();
    let verdict = snapshot.verdict.as_ref().unwrap();
    assert_eq!(verdict.headline.as_ref().unwrap().rule, RuleId::R01);
    assert_eq!(verdict.standing(PerfView::Memory), Some(Standing::Over));
    ((*snapshot).clone(), source.statics())
}

fn verdict(snapshot: &mut Snapshot) -> &mut Verdict {
    Arc::make_mut(snapshot.verdict.as_mut().unwrap())
}

/// The sentence is now about another app, which no longer answers. What it said before comes back.
fn hangs(snapshot: &mut Snapshot, app: &str) -> Finding {
    let texts = Texts::english();
    let mut groups = snapshot.apps.data.value().unwrap().iter();
    let group = groups.find(|group| texts.title(&group.title) == app);
    let group = group.unwrap();
    let app = Arg::App {
        group: group.id,
        key: group.key.clone(),
        title: group.title.clone(),
    };
    let verdict = verdict(snapshot);
    verdict.proof = None;
    verdict.also.clear();
    let before = verdict.headline.clone().unwrap();
    verdict.headline = Some(Finding {
        rule: RuleId::R12,
        variant: VariantId::HungNamed,
        args: Args::from([(ArgName::App, app)]),
        action: None,
        ..before.clone()
    });
    before
}

#[test]
fn the_map_lights_the_app_of_the_sentence_only_if_it_is_about_the_memory() {
    let texts = Texts::english();
    let lit = |snapshot: &Snapshot| {
        let map = map(Some(snapshot), &texts, 656., 186.).unwrap();
        let tiles = map.groups.into_iter().flat_map(|group| group.tiles);
        let lit = tiles.filter(|tile| tile.lit).map(|tile| tile.name);
        lit.collect::<Vec<_>>()
    };
    let (mut snapshot, _) = low_memory();
    assert_eq!(lit(&snapshot), ["Northwind Browser"]);
    // The memory is still low, but the sentence is about something else.
    hangs(&mut snapshot, "Fernwhistle Chat");
    assert!(lit(&snapshot).is_empty(), "{:?}", lit(&snapshot));
    let (source, _) = after(Story::CpuHog, 60);
    assert!(lit(&source.latest().unwrap()).is_empty());

    // An app takes more and more, while there is still enough.
    let mut scenarios = scenarios().into_iter();
    let grows = scenarios
        .find(|one| one.name() == "an app that has been growing for more than two hours")
        .unwrap();
    let length = grows.length_s();
    let source = SimProbe::play(grows, 7, 1_766_000_000);
    for second in 0..=length {
        source.pump(Mono(source.begins().0 + second * 1000));
    }
    let snapshot = source.latest().unwrap();
    let memory = snapshot.verdict.as_ref().unwrap();
    assert_ne!(memory.standing(PerfView::Memory), Some(Standing::Over));
    assert_eq!(lit(&snapshot), ["Fernwhistle Chat"]);
}

#[test]
fn of_several_devices_the_one_that_now_is_about_has_the_light() {
    let texts = Texts::english();
    let (mut snapshot, statics) = low_memory();
    // The lit device, and whether the reader hears that it is on the page Now.
    let lit = |snapshot: &Snapshot| {
        let entries = entries(Some(snapshot), &statics, &texts);
        let on_now = |entry: &Entry| entry.heard.ends_with(", reported on the page Now");
        assert!(entries.iter().all(|entry| entry.lit || !on_now(entry)));
        let lit = entries.iter().filter(|entry| entry.lit);
        lit.map(|entry| (entry.view, on_now(entry)))
            .collect::<Vec<_>>()
    };
    let set = |snapshot: &mut Snapshot, view, standing| {
        let mut devices = verdict(snapshot).devices.iter_mut();
        let device = devices.find(|device| device.view == view);
        device.unwrap().standing = Some(standing);
    };
    set(&mut snapshot, PerfView::Cpu, Standing::Over);
    assert_eq!(lit(&snapshot), [(PerfView::Memory, true)]);

    // Now does not name any of them: the first has the light, and no words that are not true.
    let memory = hangs(&mut snapshot, "Fernwhistle Chat");
    assert_eq!(lit(&snapshot), [(PerfView::Cpu, false)]);
    // The memory stands under "Also".
    verdict(&mut snapshot).also.push(memory);
    assert_eq!(lit(&snapshot), [(PerfView::Memory, true)]);
}

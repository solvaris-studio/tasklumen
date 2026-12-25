//! What a screen reader finds on the page Performance, and in the picture on Now (`system.md` 15).

use super::reader::{in_front, nodes, told, with_role};
use super::{draw, every_scenario, open, open_in, run_until, scenarios, sim};
use crate::{Page, now, performance};
use gpui_kit::{TestAppContext, VisualTestContext, base::LayoutDirection};
use serde_json::Value;
use std::sync::Arc;
use tasklumen_core::history::NoFile;
use tasklumen_core::model::{PerfView, ProbeSource as _};
use tasklumen_core::sim::{SimProbe, Story};
use tasklumen_i18n::{Texts, unmarked};

/// The page Performance with this device after a minute of the simulated PC, as the reader has it.
fn on_performance(
    story: Story,
    device: PerfView,
    cx: &mut TestAppContext,
) -> (Arc<SimProbe>, &mut VisualTestContext) {
    cx.update(gpui_kit::init);
    let source = sim(story);
    let (view, cx, _) = open(source.clone(), cx);
    in_front(cx);
    run_until(&source, 60);
    view.update(cx, |view, cx| {
        view.page = Page::Performance(device);
        cx.notify();
    });
    draw(cx);
    (source, cx)
}

fn labels<'a>(nodes: &'a [Value], role: &str) -> Vec<&'a str> {
    let found = with_role(nodes, role);
    let labels = found.into_iter().map(|node| node["label"].as_str());
    labels.map(|label| label.expect("a name")).collect()
}

fn one<'a>(nodes: &'a [Value], role: &str, label: &str) -> &'a Value {
    let found = with_role(nodes, role);
    let mut found = found.into_iter().filter(|node| node["label"] == label);
    let node = found.next();
    assert!(found.next().is_none(), "two {role} {label}");
    node.unwrap_or_else(|| panic!("no {role} {label}: {:?}", labels(nodes, role)))
}

#[gpui_kit::test]
fn the_devices_are_a_list_that_says_which_is_open(cx: &mut TestAppContext) {
    let (source, cx) = on_performance(Story::MemoryPressure, PerfView::Memory, cx);
    let nodes = nodes(cx);
    let count = performance::entries(
        source.latest().as_deref(),
        &source.statics(),
        &Texts::english(),
    )
    .len();
    let list = one(&nodes, "ListBox", "Devices");
    assert_eq!(list["size_of_set"], count);
    let devices = with_role(&nodes, "ListBoxOption");
    assert_eq!(devices.len(), count);
    let mut places: Vec<_> = devices
        .iter()
        .map(|device| device["position_in_set"].as_u64().unwrap())
        .collect();
    places.sort_unstable();
    assert_eq!(places, (0..count as u64).collect::<Vec<_>>());

    let open: Vec<_> = devices
        .iter()
        .filter(|device| device["selected"] == true)
        .collect();
    assert_eq!(open.len(), 1, "{open:?}");
    // The device that Now is about says so, as its tube has the light.
    let memory = open[0]["label"].as_str().unwrap();
    assert!(memory.starts_with("Memory, "), "{memory}");
    assert!(memory.contains(" GB of 16.0 GB"), "{memory}");
    assert!(memory.ends_with(", reported on the page Now"), "{memory}");
    // An adapter says its two arrows in words.
    let names = labels(&nodes, "ListBoxOption");
    let adapter = names.iter().find(|name| name.contains(", received "));
    assert!(
        adapter.expect("an adapter").contains(", sent "),
        "{names:?}"
    );
    assert!(names.iter().all(|name| !name.contains(['↓', '↑', '—'])));
}

#[gpui_kit::test]
fn the_ranges_say_which_is_chosen_and_which_come_later(cx: &mut TestAppContext) {
    let (_, cx) = on_performance(Story::Calm, PerfView::Cpu, cx);
    let nodes = nodes(cx);
    assert_eq!(one(&nodes, "RadioGroup", "Time shown")["size_of_set"], 4);
    let ranges = with_role(&nodes, "RadioButton");
    assert_eq!(ranges.len(), 4, "{ranges:?}");
    let later = Texts::english().text("range-later", &[]).unwrap();
    for range in ranges {
        let chosen = range["position_in_set"] == 0;
        assert_eq!(range["toggled"], if chosen { "True" } else { "False" });
        assert_eq!(range["description"] == later.as_str(), !chosen, "{range}");
    }
}

#[gpui_kit::test]
fn every_chart_is_one_item_with_all_that_it_shows(cx: &mut TestAppContext) {
    let (source, cx) = on_performance(Story::CpuHog, PerfView::Cpu, cx);
    let nodes = nodes(cx);
    let charts = labels(&nodes, "Image");
    assert_eq!(charts.len(), 1, "{charts:?}");
    let chart = charts[0];
    assert!(
        chart.starts_with("Processor in the last minute. Now "),
        "{chart}"
    );
    assert!(chart.contains("%, lowest ") && chart.contains("%, highest "));
    assert!(chart.ends_with("%. The mark is at 85%."), "{chart}");

    // The sentence of the page, its cores, and the three busiest with the link to the others.
    let headings = with_role(&nodes, "Heading");
    assert_eq!(headings.len(), 1, "{headings:?}");
    let heading = headings[0]["label"].as_str().unwrap();
    assert!(heading.starts_with("The processor is "), "{heading}");
    let lists = labels(&nodes, "List");
    assert!(lists.contains(&"Busiest right now"), "{lists:?}");
    assert!(lists.contains(&"Processor"), "the facts: {lists:?}");
    assert!(lists.iter().any(|list| list.contains("cores")), "{lists:?}");
    let items = labels(&nodes, "ListItem");
    assert!(
        items
            .iter()
            .any(|item| item.starts_with("Lanternfish Video, ") && item.ends_with('%')),
        "{items:?}"
    );
    assert!(
        items
            .iter()
            .any(|item| item.starts_with("Core 0, ") && item.contains(", highest ")),
        "{items:?}"
    );
    let link = Texts::english().text("performance-show-processes", &[]);
    one(&nodes, "Link", &link.unwrap());
    drop(source);
}

#[gpui_kit::test]
fn the_page_of_an_adapter_says_both_series(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let source = sim(Story::Calm);
    run_until(&source, 5);
    let adapter = source.latest().unwrap().nics.get().unwrap()[0].id;
    let (_, cx) = on_performance(Story::Calm, PerfView::Nic(adapter), cx);
    let nodes = nodes(cx);
    let charts = labels(&nodes, "Image");
    assert_eq!(charts.len(), 1, "{charts:?}");
    let sent = charts[0].find(" Sent in the last minute. Now ");
    assert!(charts[0].starts_with("Received in the last minute. Now "));
    assert!(sent.is_some(), "{charts:?}");
}

#[gpui_kit::test]
fn the_memory_says_its_map_and_its_facts(cx: &mut TestAppContext) {
    let (_, cx) = on_performance(Story::MemoryPressure, PerfView::Memory, cx);
    let nodes = nodes(cx);
    let lists = labels(&nodes, "List");
    let map = Texts::english().text("performance-map", &[]).unwrap();
    assert!(lists.contains(&map.as_str()), "{lists:?}");
    let items = labels(&nodes, "ListItem");
    let at = |start: &str| {
        let found = items.iter().find(|item| item.starts_with(start));
        *found.unwrap_or_else(|| panic!("no {start}: {items:?}"))
    };
    for group in ["Apps, ", "Background, ", "Windows, "] {
        assert!(at(group).ends_with(" of 16.0 GB"), "{}", at(group));
    }
    assert!(at("Northwind Browser, ").ends_with(" GB, named in the sentence"));
    assert!(at("Free, ").ends_with(" MB"), "{}", at("Free, "));
    // Where the page draws a dash, the reader says why.
    assert!(items.iter().all(|item| !item.contains('—')), "{items:?}");
}

#[gpui_kit::test]
fn on_every_device_a_missing_value_says_why(cx: &mut TestAppContext) {
    let texts = Texts::english();
    cx.update(gpui_kit::init);
    // Nothing in it measures heat.
    let mut scenarios = scenarios().into_iter();
    let scenario = scenarios.find(|one| one.name() == "a small virtual machine");
    let source = Arc::new(SimProbe::play(scenario.unwrap(), 7, 1_766_000_000));
    let (view, cx, _) = open(source.clone(), cx);
    in_front(cx);
    run_until(&source, 60);
    let entries = performance::entries(source.latest().as_deref(), &source.statics(), &texts);
    let mut missing = Vec::new();
    for entry in entries {
        view.update(cx, |view, cx| {
            view.page = Page::Performance(entry.view);
            cx.notify();
        });
        draw(cx);
        let nodes = nodes(cx);
        for node in &nodes {
            let label = node["label"].as_str().unwrap_or_default();
            assert!(!label.contains('—'), "{label}");
        }
        assert!(!with_role(&nodes, "Image").is_empty(), "{:?}", entry.view);
        let items = labels(&nodes, "ListItem");
        let why = items
            .iter()
            .filter(|item| item.contains(" cannot be read, "));
        missing.extend(why.map(|item| (*item).to_owned()));
    }
    let expected = "Temperature cannot be read, not available on this PC";
    assert!(missing.iter().any(|item| item == expected), "{missing:?}");
}

#[gpui_kit::test]
fn new_values_are_not_told(cx: &mut TestAppContext) {
    let (source, cx) = on_performance(Story::MemoryPressure, PerfView::Cpu, cx);
    let before = nodes(cx);
    let first = told(&before);
    run_until(&source, 66);
    draw(cx);
    let after = nodes(cx);
    assert_eq!(told(&after), first);
    assert_ne!(labels(&before, "Image"), labels(&after, "Image"));
    let live = |nodes: &[Value]| {
        let live = nodes.iter().filter(|node| !node["live"].is_null());
        live.filter(|node| node["role"] != "Status").count()
    };
    assert_eq!(live(&after), 0);
}

#[gpui_kit::test]
fn the_picture_on_now_has_a_name_and_a_minute_is_one_item(cx: &mut TestAppContext) {
    let texts = Texts::english();
    cx.update(gpui_kit::init);
    let mut minutes = 0;
    for (name, source) in every_scenario() {
        let snapshot = source.latest();
        let heard = now::heard_picture(snapshot.as_deref(), &texts);
        if name == "an app that has been growing for more than two hours" {
            let title = "Memory of Fernwhistle Chat over 2 hours. Now ";
            assert!(heard.starts_with(title), "{heard}");
            // The same values say the same after a sleep of eight hours.
            let mut later = (**snapshot.as_ref().unwrap()).clone();
            later.unix_s += 8 * 3600;
            assert_eq!(now::heard_picture(Some(&later), &texts), heard);
        }
        let chart = now::chart(snapshot.as_deref(), &texts, now::NAMED);
        match chart {
            None => {}
            Some(now::Chart::Columns(_)) => {
                assert!(!heard.is_empty() && !heard.contains(['{', '—']), "{name}");
            }
            Some(now::Chart::Series { now, .. }) => {
                let says = format!(". Now {now}, lowest ");
                assert!(heard.contains(&says), "{name}: {heard}");
                assert!(!heard.contains(['{', '—']), "{name}: {heard}");
                minutes += 1;
                if minutes > 1 {
                    continue;
                }
                let (_, cx, _) = open(source.clone(), cx);
                in_front(cx);
                draw(cx);
                let nodes = nodes(cx);
                assert_eq!(labels(&nodes, "Image"), [heard.as_str()], "{name}");
                assert!(with_role(&nodes, "Figure").is_empty(), "{name}");
            }
        }
    }
    assert!(minutes > 3, "{minutes} pictures over time");
}

#[gpui_kit::test]
fn in_hebrew_a_chart_begins_with_what_it_shows(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let source = sim(Story::CpuHog);
    let texts = Arc::new(Texts::hebrew());
    let (none, admin) = (Arc::new(NoFile::default()), Arc::new(crate::NoAdmin));
    let (replacement, updates) = (Arc::new(crate::NoReplacement), Arc::new(crate::NoUpdates));
    let (view, cx, _) = open_in(texts, source.clone(), none, admin, replacement, updates, cx);
    in_front(cx);
    run_until(&source, 60);
    view.update(cx, |view, cx| {
        view.page = Page::Performance(PerfView::Cpu);
        cx.notify();
    });
    draw(cx);
    let nodes = nodes(cx);
    let charts = labels(&nodes, "Image");
    let chart = unmarked(charts[0]);
    let parts: Vec<_> = [
        "מעבד בדקה האחרונה. עכשיו ",
        "%, הנמוך ביותר ",
        "%, הגבוה ביותר ",
        "%. הסימון ב־85%.",
    ]
    .into_iter()
    .map(|part| chart.find(part))
    .collect();
    assert_eq!(parts[0], Some(0), "{chart}");
    assert!(
        parts.is_sorted() && parts.iter().all(Option::is_some),
        "{chart}"
    );
    cx.update(|_, cx| crate::direction::set(LayoutDirection::Ltr, cx));
    draw(cx);
}

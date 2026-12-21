//! What a screen reader finds in the window (`system.md` 15).

use super::{draw, open, run_until, sentence_of, sim};
use gpui_kit::{TestAppContext, VisualTestContext};
use serde_json::Value;
use tasklumen_core::sim::Story;

/// What the screen reader was given with the last frame: the role, name and states of each node.
fn nodes(cx: &mut VisualTestContext) -> Vec<Value> {
    let json = cx.update(|window, _| window.debug_a11y_tree_json());
    let tree: Value = serde_json::from_str(&json.expect("a tree for the reader")).unwrap();
    let nodes = tree["nodes"].as_object().expect("nodes").values();
    nodes.map(|node| node["aria"].clone()).collect()
}

fn with_role<'a>(nodes: &'a [Value], role: &str) -> Vec<&'a Value> {
    nodes.iter().filter(|node| node["role"] == role).collect()
}

/// The window in front, with a screen reader.
fn in_front(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
}

/// The words that the reader told by itself, if any.
fn told(nodes: &[Value]) -> Option<String> {
    let status = with_role(nodes, "Status");
    assert_eq!(status.len(), 1, "one region that tells: {status:?}");
    status[0]["label"].as_str().map(str::to_owned)
}

#[gpui_kit::test]
fn the_reader_finds_the_pages_the_sentence_and_the_readings(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let source = sim(Story::MemoryPressure);
    let (view, cx, _) = open(source.clone(), cx);
    in_front(cx);
    run_until(&source, 60);
    draw(cx);
    let nodes = nodes(cx);

    let lists = with_role(&nodes, "TabList");
    assert_eq!(lists.len(), 1, "{lists:?}");
    assert_eq!(lists[0]["label"], "Pages");
    let tabs = with_role(&nodes, "Tab");
    assert_eq!(tabs.len(), 9, "{tabs:?}");
    for tab in &tabs {
        assert_eq!(tab["size_of_set"], 9, "{tab}");
    }
    let open: Vec<_> = tabs.iter().filter(|tab| tab["selected"] == true).collect();
    assert_eq!(open.len(), 1, "{open:?}");
    assert_eq!(open[0]["label"], "Now");
    assert_eq!(open[0]["position_in_set"], 1);
    let settings = tabs.iter().find(|tab| tab["label"] == "Settings");
    assert_eq!(settings.expect("Settings")["position_in_set"], 9);
    assert_eq!(with_role(&nodes, "Main").len(), 1);

    let sentence = cx.update(|_, cx| sentence_of(view.read(cx)).plain());
    assert!(sentence.contains("memory"), "{sentence}");
    let headings = with_role(&nodes, "Heading");
    assert_eq!(headings.len(), 1, "{headings:?}");
    assert_eq!(headings[0]["level"], 1);
    assert_eq!(headings[0]["label"], sentence.as_str());

    let meters = with_role(&nodes, "Meter");
    assert_eq!(meters.len(), 5, "{meters:?}");
    assert!(
        meters[0]["label"]
            .as_str()
            .unwrap()
            .starts_with("Processor, ")
    );
    let memory = meters.iter().find(|meter| {
        let label = meter["label"].as_str().unwrap_or_default();
        label.starts_with("Memory, ")
    });
    let memory = memory.expect("the memory");
    let full = memory["numeric_value"].as_f64().expect("how full");
    assert!((0. ..=100.).contains(&full), "{memory}");
    assert_eq!(memory["max_numeric_value"], 100.);
    assert!(
        memory["description"].as_str().unwrap().contains(" GB"),
        "{memory}"
    );

    // The finding is told once, the sentence and then the reason.
    let words = told(&nodes).expect("the finding is told");
    assert!(words.starts_with(&sentence), "{words}");
    assert!(words.len() > sentence.len() + 10, "{words}");
}

#[gpui_kit::test]
fn a_finding_is_told_once_and_not_again_for_new_numbers(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let source = sim(Story::MemoryPressure);
    let (_, cx, _) = open(source.clone(), cx);
    in_front(cx);
    draw(cx);
    assert_eq!(told(&nodes(cx)), None, "nothing while it checks");
    run_until(&source, 60);
    draw(cx);
    let first = told(&nodes(cx)).expect("the finding is told");
    run_until(&source, 120);
    draw(cx);
    assert_eq!(told(&nodes(cx)), Some(first));
}

#[gpui_kit::test]
fn nothing_is_told_while_another_window_is_active(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let source = sim(Story::MemoryPressure);
    let (_, cx, _) = open(source.clone(), cx);
    in_front(cx);
    cx.deactivate_window();
    run_until(&source, 60);
    draw(cx);
    assert_eq!(told(&nodes(cx)), None);
}

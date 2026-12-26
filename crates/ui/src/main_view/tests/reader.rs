//! What a screen reader finds in the window (`system.md` 15).

use super::{draw, open, open_with, run_until, sentence_of, sim};
use gpui_kit::{TestAppContext, VisualTestContext};
use serde_json::Value;
use std::sync::Arc;
use tasklumen_core::history::{Choices, NoFile};
use tasklumen_core::model::{ProbeSource as _, RowRef};
use tasklumen_core::sim::Story;
use tasklumen_i18n::Texts;

/// What the screen reader was given with the last frame: the role, name and states of each node.
pub(super) fn nodes(cx: &mut VisualTestContext) -> Vec<Value> {
    let json = cx.update(|window, _| window.debug_a11y_tree_json());
    let tree: Value = serde_json::from_str(&json.expect("a tree for the reader")).unwrap();
    let nodes = tree["nodes"].as_object().expect("nodes").values();
    nodes.map(|node| node["aria"].clone()).collect()
}

pub(super) fn with_role<'a>(nodes: &'a [Value], role: &str) -> Vec<&'a Value> {
    nodes.iter().filter(|node| node["role"] == role).collect()
}

/// What the reader stands on: what has the keyboard, or in a list the entry that is chosen.
pub(super) fn focused(cx: &mut VisualTestContext) -> Value {
    let json = cx.update(|window, _| window.debug_a11y_tree_json());
    let tree: Value = serde_json::from_str(&json.expect("a tree for the reader")).unwrap();
    let entry = tree["active_descendant_focus"].as_str();
    let node = entry.or(tree["gpui_focus"].as_str());
    node.map_or(Value::Null, |node| tree["nodes"][node]["aria"].clone())
}

/// The window in front, with a screen reader.
pub(super) fn in_front(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
}

/// The words that the reader told by itself, if any.
pub(super) fn told(nodes: &[Value]) -> Option<String> {
    let status = with_role(nodes, "Status");
    assert_eq!(status.len(), 1, "one region that tells: {status:?}");
    status[0]["label"].as_str().map(str::to_owned)
}

/// It is all that the page has then.
#[gpui_kit::test]
fn the_reader_finds_why_settings_is_empty(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let source = sim(Story::Calm);
    let history = Arc::new(NoFile::with_choices(Choices::Unknown));
    let (view, cx, _) = open_with(source.clone(), history, cx);
    in_front(cx);
    run_until(&source, 5);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_page(crate::Page::Settings, window, cx);
        });
    });
    draw(cx);
    let nodes = nodes(cx);
    let headings = with_role(&nodes, "Heading");
    assert_eq!(headings.len(), 1, "{headings:?}");
    assert_eq!(headings[0]["label"], "Settings");
    let said = Texts::english().text("settings-unreadable", &[]).unwrap();
    let sentences = with_role(&nodes, "Paragraph");
    assert_eq!(sentences.len(), 1, "{sentences:?}");
    assert_eq!(sentences[0]["label"], said.as_str());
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
    assert_eq!(lists[0]["size_of_set"], 9);
    let tabs = with_role(&nodes, "Tab");
    assert_eq!(tabs.len(), 9, "{tabs:?}");
    let open: Vec<_> = tabs.iter().filter(|tab| tab["selected"] == true).collect();
    assert_eq!(open.len(), 1, "{open:?}");
    assert_eq!(open[0]["label"], "Now");
    // The library counts places and levels from 0, and Windows adds the one.
    assert_eq!(open[0]["position_in_set"], 0);
    let settings = tabs.iter().find(|tab| tab["label"] == "Settings");
    assert_eq!(settings.expect("Settings")["position_in_set"], 8);
    assert_eq!(with_role(&nodes, "Main").len(), 1);
    assert_eq!(with_role(&nodes, "Navigation").len(), 1);

    let sentence = cx.update(|_, cx| sentence_of(view.read(cx)).plain());
    assert!(sentence.contains("memory"), "{sentence}");
    let headings = with_role(&nodes, "Heading");
    assert_eq!(headings.len(), 1, "{headings:?}");
    assert_eq!(headings[0]["level"], 0);
    assert_eq!(headings[0]["label"], sentence.as_str());
    // The words of the sentence that lead somewhere say where.
    let leads: Vec<_> = with_role(&nodes, "Link")
        .into_iter()
        .filter_map(|link| link["label"].as_str())
        .filter(|label| label.contains(", show in "))
        .collect();
    assert!(leads.contains(&"memory, show in Performance"), "{leads:?}");
    assert!(
        leads
            .iter()
            .any(|label| label.ends_with(", show in Processes")),
        "{leads:?}"
    );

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
    // The value is the number that the name says.
    for meter in &meters {
        if let Some(value) = meter["numeric_value"].as_f64() {
            let label = meter["label"].as_str().unwrap();
            assert!(label.contains(&format!(", {value}%")), "{meter}");
        }
    }
    // "Memory, 97%, 15.5 GB of 16.0 GB", as `system.md` 15 writes it.
    let label = memory["label"].as_str().unwrap();
    assert!(
        label.contains(" GB of ") && label.ends_with(" GB"),
        "{memory}"
    );

    // The picture is a figure in which every column says what it is.
    let figures = with_role(&nodes, "Figure");
    assert_eq!(figures.len(), 1);
    assert_eq!(figures[0]["label"], "Memory by app");
    let columns = with_role(&nodes, "ListItem");
    assert!(columns.len() >= 3, "{columns:?}");
    let lit: Vec<_> = columns
        .iter()
        .filter_map(|column| column["label"].as_str())
        .filter(|label| label.ends_with(", named in the sentence"))
        .collect();
    assert_eq!(lit.len(), 1, "{columns:?}");
    assert!(lit[0].contains(" GB"), "{lit:?}");
    let labels: Vec<_> = columns
        .iter()
        .filter_map(|column| column["label"].as_str())
        .collect();
    assert!(
        labels.iter().any(|label| label.starts_with("Free, ")),
        "{labels:?}"
    );
    // The main button and the quiet link have their words as names.
    let buttons = with_role(&nodes, "Button");
    let named = |node: &&Value| {
        node["label"]
            .as_str()
            .is_some_and(|label| label.starts_with("Ask "))
    };
    assert!(buttons.iter().any(named), "{buttons:?}");
    let links = with_role(&nodes, "Link");
    assert!(
        links.iter().any(|link| link["label"]
            .as_str()
            .is_some_and(|label| !label.is_empty())),
        "{links:?}"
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

#[gpui_kit::test]
fn a_question_is_an_alert_with_its_reason_and_named_buttons(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let source = sim(Story::CpuHog);
    let (view, cx, _) = open(source.clone(), cx);
    in_front(cx);
    run_until(&source, 40);
    let texts = Texts::english();
    let snapshot = source.latest();
    let hog = snapshot
        .as_ref()
        .and_then(|snapshot| snapshot.apps.data.value())
        .and_then(|apps| {
            let hog = apps
                .iter()
                .find(|group| texts.title(&group.title) == "Lanternfish Video");
            hog.map(|group| group.id)
        })
        .unwrap();
    let target = crate::processes::target(snapshot.as_deref(), RowRef::App(hog), &texts).unwrap();
    view.update(cx, |view, cx| {
        view.page = crate::Page::Processes;
        view.table.selected = Some(RowRef::App(hog));
        view.question = Some(target);
        cx.notify();
    });
    draw(cx);
    let nodes = nodes(cx);
    let alerts = with_role(&nodes, "AlertDialog");
    assert_eq!(alerts.len(), 1, "{alerts:?}");
    let title = alerts[0]["label"].as_str().unwrap();
    assert!(title.contains("Lanternfish Video"), "{title}");
    assert!(!alerts[0]["description"].as_str().unwrap().is_empty());
    let buttons: Vec<_> = with_role(&nodes, "Button")
        .into_iter()
        .filter_map(|button| button["label"].as_str())
        .collect();
    for words in ["Cancel", "End task"] {
        assert!(buttons.contains(&words), "{words}: {buttons:?}");
    }
}

#[gpui_kit::test]
fn the_table_is_a_tree_grid_whose_rows_say_where_they_stand(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let source = sim(Story::CpuHog);
    let (view, cx, _) = open(source.clone(), cx);
    in_front(cx);
    run_until(&source, 40);
    view.update(cx, |view, cx| {
        view.page = crate::Page::Processes;
        cx.notify();
    });
    draw(cx);
    let nodes = nodes(cx);
    let grids = with_role(&nodes, "TreeGrid");
    assert_eq!(grids.len(), 1, "{grids:?}");
    assert_eq!(grids[0]["label"], "Processes");
    let heads = with_role(&nodes, "ColumnHeader");
    assert!(heads.len() >= 2, "{heads:?}");
    assert_eq!(heads[0]["label"], "Name");
    let sorted: Vec<_> = heads
        .iter()
        .filter_map(|head| head["description"].as_str())
        .filter(|words| words.starts_with("Sorted by "))
        .collect();
    assert_eq!(sorted.len(), 1, "{sorted:?}");
    let order = sorted[0];
    assert!(
        order.starts_with("Sorted by Memory, largest first, ") && order.ends_with(" gigabytes"),
        "{order}"
    );
    // The rows: the sections, then the apps under them, with the finding said in words.
    let rows = with_role(&nodes, "Row");
    assert!(rows.len() > 3, "{rows:?}");
    assert_eq!(rows[1]["level"], 0);
    let lit: Vec<_> = rows
        .iter()
        .filter_map(|row| row["label"].as_str())
        .filter(|label| label.ends_with(", named in the sentence"))
        .collect();
    assert_eq!(lit, ["Lanternfish Video, named in the sentence"]);
    let app = rows.iter().find(|row| row["level"] == 1).expect("an app");
    assert!(app["position_in_set"].as_u64().is_some(), "{app}");
    assert!(app["size_of_set"].as_u64().is_some(), "{app}");
    // Every row has a head with its name and cells with the numbers.
    assert!(with_role(&nodes, "RowHeader").len() >= rows.len() - 1);
    let cells = with_role(&nodes, "Cell");
    assert!(
        cells.iter().any(|cell| {
            let words = cell["label"].as_str().unwrap_or_default();
            words.ends_with(" gigabytes")
        }),
        "{cells:?}"
    );
}

//! What a screen reader finds on the pages with a table, and in the search field (`system.md` 15).

use super::{
    draw, open, open_all, open_with,
    reader::{in_front, nodes, with_role},
    run_until, services, sim, startup,
};
use crate::{Grant, Page, details::Cell, main_view::MainView, speed::Held, spoken, startup_apps};
use gpui_kit::{
    Entity, Modifiers, MouseButton, ScrollStrategy, TestAppContext, VisualTestContext, px, size,
};
use serde_json::Value;
use std::{sync::Arc, time::Duration};
use tasklumen_core::{
    history::{MemStore, NoFile},
    model::{
        Impact, ProbeSource as _, Sec, Sig, SignalId, Snapshot, Speed, StartupItem, StartupSource,
        Why,
    },
    sim::{Pc, Scenario, SimProbe, Story, pc},
};
use tasklumen_i18n::Texts;

/// The page of a simulated PC after 40 seconds, with a screen reader.
fn reader(
    page: Page,
    story: Story,
    cx: &mut TestAppContext,
) -> (Arc<SimProbe>, Entity<MainView>, &mut VisualTestContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(story);
    run_until(&source, 40);
    let (view, cx, _) = open(source.clone(), cx);
    in_front(cx);
    turn(page, &view, cx);
    (source, view, cx)
}

fn turn(page: Page, view: &Entity<MainView>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| view.update(cx, |view, cx| view.open_page(page, window, cx)));
    draw(cx);
    draw(cx);
}

fn press(key: &str, cx: &mut VisualTestContext) {
    cx.simulate_keystrokes(key);
    draw(cx);
}

/// The one node with this role.
fn the(nodes: &[Value], role: &str) -> Value {
    let found = with_role(nodes, role);
    assert_eq!(found.len(), 1, "{role}: {found:?}");
    found[0].clone()
}

fn named(nodes: &[Value], role: &str, name: &str) -> Value {
    let found = with_role(nodes, role);
    let node = found.iter().find(|node| node["label"] == name);
    let node = node.unwrap_or_else(|| panic!("no {role} {name}: {found:?}"));
    (*node).clone()
}

fn labels<'a>(nodes: &'a [Value], role: &str) -> Vec<&'a str> {
    let found = with_role(nodes, role).into_iter();
    found.filter_map(|node| node["label"].as_str()).collect()
}

fn words<'a>(node: &'a Value, what: &str) -> &'a str {
    node[what].as_str().unwrap_or_default()
}

/// The rows without the row of the heads.
pub(super) fn rows(nodes: &[Value]) -> Vec<Value> {
    let rows = with_role(nodes, "Row").into_iter();
    let mut rows: Vec<Value> = rows.filter(|row| row["row_index"] != 0).cloned().collect();
    rows.sort_by_key(|row| row["row_index"].as_u64());
    rows
}

/// What the reader follows: the node of the keyboard, or the row that this one points to. With its
/// id: when that is another one, the reader says the node anew.
fn followed_node(cx: &mut VisualTestContext) -> (String, Value) {
    let json = cx.update(|window, _| window.debug_a11y_tree_json());
    let tree: Value = serde_json::from_str(&json.expect("a tree for the reader")).unwrap();
    let id = tree["active_descendant_focus"]
        .as_str()
        .or(tree["gpui_focus"].as_str())
        .expect("the reader follows something");
    let node = &tree["nodes"][id];
    // The names in this tree are new each time; this is the id that Windows gets.
    let real = node["accesskit_id"].as_str().expect("an id");
    (real.to_owned(), node["aria"].clone())
}

fn followed(cx: &mut VisualTestContext) -> Value {
    followed_node(cx).1
}

/// The grid says how many rows and columns there are, and every row where it stands.
fn stands(nodes: &[Value], role: &str, name: &str, columns: u64) -> Vec<Value> {
    let grid = the(nodes, role);
    assert_eq!(grid["label"], name);
    assert_eq!(grid["column_count"], columns, "{grid}");
    assert_eq!(with_role(nodes, "ColumnHeader").len() as u64, columns);
    let rows = rows(nodes);
    assert!(!rows.is_empty());
    assert!(
        grid["row_count"].as_u64() > Some(rows.len() as u64),
        "{grid}"
    );
    for row in &rows {
        assert!(!words(row, "label").is_empty(), "{row}");
        assert!(row["level"].as_u64().is_some(), "{row}");
        let (at, of) = (&row["position_in_set"], &row["size_of_set"]);
        assert!(at.as_u64().is_some() && at.as_u64() < of.as_u64(), "{row}");
    }
    assert_eq!(with_role(nodes, "RowHeader").len(), rows.len());
    for cell in with_role(nodes, "Cell") {
        let words = words(cell, "label");
        assert!(!words.is_empty() && !words.contains('—'), "{cell}");
    }
    rows
}

/// How many cells the rows have, without those with their names.
fn cells(nodes: &[Value]) -> u64 {
    with_role(nodes, "Cell").len() as u64
}

#[gpui_kit::test]
fn details_is_a_grid_that_says_its_order_and_its_units(cx: &mut TestAppContext) {
    let (source, view, cx) = reader(Page::Details, Story::MemoryPressure, cx);
    let nodes = nodes(cx);
    let columns = with_role(&nodes, "ColumnHeader").len() as u64;
    let shown = stands(&nodes, "Grid", "Details", columns);
    assert_eq!(cells(&nodes), shown.len() as u64 * (columns - 1));
    let procs = source
        .latest()
        .unwrap()
        .procs
        .data
        .value()
        .unwrap()
        .rows
        .len();
    assert_eq!(the(&nodes, "Grid")["row_count"], procs as u64 + 1);
    assert_eq!(shown[0]["size_of_set"], procs as u64);
    assert_eq!(shown[0]["level"], 0);

    // The unit in the head of the screen is a word in each cell instead.
    let memory = named(&nodes, "ColumnHeader", "Memory");
    let order = words(&memory, "description");
    assert!(
        order.starts_with("Sorted by Memory, largest first, "),
        "{memory}"
    );
    assert!(order.ends_with(" gigabytes"), "{memory}");
    let name = named(&nodes, "ColumnHeader", "Name");
    assert_eq!(words(&name, "description"), format!("{procs} processes"));
    let cells = labels(&nodes, "Cell");
    for unit in [" megabytes", " percent", " seconds"] {
        assert!(
            cells.iter().any(|cell| cell.ends_with(unit)),
            "{unit}: {cells:?}"
        );
    }

    // The keyboard is on the table, which says its name; then the reader follows the row.
    let table = followed(cx);
    assert_eq!(
        (&table["role"], &table["label"]),
        (&"Group".into(), &"Details".into())
    );
    press("down", cx);
    let row = followed(cx);
    assert_eq!(row["role"], "Row");
    assert_eq!(row["selected"], true);
    assert_eq!(row["label"], shown[0]["label"]);
    let values = words(&row, "description");
    assert!(
        values.contains("Memory ") && values.contains(" megabytes"),
        "{row}"
    );
    let title = the(&self::nodes(cx), "Heading");
    assert!(words(&title, "label").contains(" is using "), "{title}");

    // Sorted by name, the order is that of the letters.
    view.update(cx, |view, cx| {
        view.details.sort = crate::details::Sort::Name;
        cx.notify();
    });
    draw(cx);
    let name = named(&self::nodes(cx), "ColumnHeader", "Name");
    let order = words(&name, "description");
    assert!(order.starts_with("Sorted by Name, from A to Z, "), "{name}");
}

#[gpui_kit::test]
fn details_says_in_words_that_nothing_matches(cx: &mut TestAppContext) {
    let (_, view, cx) = reader(Page::Details, Story::Calm, cx);
    view.update(cx, |view, cx| view.filter("zebra".into(), cx));
    draw(cx);
    let nodes = nodes(cx);
    assert!(
        with_role(&nodes, "Grid").is_empty(),
        "no table without rows"
    );
    let texts: Vec<_> = with_role(&nodes, "Label");
    let none = texts
        .iter()
        .any(|node| words(node, "value").contains("zebra"));
    assert!(none, "{texts:?}");
}

#[gpui_kit::test]
fn the_selected_row_changes_its_words_at_most_every_five_seconds(cx: &mut TestAppContext) {
    let (source, _, cx) = reader(Page::Details, Story::MemoryPressure, cx);
    press("down", cx);
    let first = words(&followed(cx), "description").to_owned();
    assert!(!first.is_empty());
    let mut changes = Vec::new();
    let mut last = first.clone();
    for second in 41..=70 {
        run_until(&source, second);
        draw(cx);
        let row = followed(cx);
        let now = words(&row, "description");
        if now != last {
            changes.push(second);
            last = now.to_owned();
        }
    }
    assert!(!changes.is_empty(), "new numbers come through");
    let apart = changes.windows(2).map(|two| two[1] - two[0]);
    assert!(apart.min().is_none_or(|least| least >= 5), "{changes:?}");
    // Another row says its words at once.
    press("down", cx);
    assert_ne!(words(&followed(cx), "description"), last);
}

#[gpui_kit::test]
fn the_reader_stays_on_the_selected_row_when_it_moves(cx: &mut TestAppContext) {
    let (source, view, cx) = reader(Page::Details, Story::MemoryPressure, cx);
    // Every row is drawn, wherever the selected one goes.
    cx.simulate_resize(size(px(1120.), px(12_000.)));
    for (page, second) in [
        (Page::Details, 46),
        (Page::Processes, 52),
        (Page::Users, 58),
        (Page::Startup, 64),
        (Page::Services, 70),
    ] {
        turn(page, &view, cx);
        // Who is signed in is read only while the page is open, and what starts with Windows is
        // asked for then.
        run_until(&source, second);
        view.update(cx, |view, _| view.take_answers());
        draw(cx);
        press("down", cx);
        let (node, row) = followed_node(cx);
        assert_eq!(row["role"], "Row", "{page:?}: {row}");
        view.update(cx, |view, cx| {
            match page {
                Page::Details => view.details.sort = crate::details::Sort::Name,
                Page::Processes => view.table.sort = None,
                Page::Startup => is_not_measured(view),
                Page::Services => a_service_comes_above(view, cx),
                // The apps above the row go.
                _ => view.users.open.clear(),
            }
            cx.notify();
        });
        draw(cx);
        let (same, moved) = followed_node(cx);
        assert_eq!(moved["label"], row["label"], "{page:?}");
        assert_ne!(moved["row_index"], row["row_index"], "{page:?}: {row}");
        assert_eq!(same, node, "{page:?}: another node for the same row");
    }
}

/// The selected app goes to the end of its group: no impact is known any more.
fn is_not_measured(view: &mut MainView) {
    let selected = view.startup.selected.clone().expect("a selected app");
    let Some(Ok(items)) = &mut view.startup.items else {
        panic!("a list");
    };
    let mut items = items.iter_mut();
    let item = items.find(|item| startup_apps::key(item) == selected);
    item.unwrap().impact = Sig::Unavailable(Why::NotSampledYet);
}

fn a_service_comes_above(view: &mut MainView, cx: &mut gpui_kit::Context<MainView>) {
    let mut snapshot = Snapshot::clone(&view.latest().unwrap());
    let mut services = snapshot.services.get().unwrap().clone();
    let mut new = services[0].clone();
    (new.name, new.display_name) = ("New".into(), "0 is before every letter".into());
    services.push(new);
    snapshot.services = Sec::new(snapshot.at, services);
    // The window keeps this picture.
    view.choose_speed(Speed::Paused, cx);
    view.held = Some(Held::new(Some(Arc::new(snapshot)), view.recent.clone()));
}

/// An app that starts with Windows. All of them have the same command.
pub(super) fn starts(name: &str, entry: &str, source: StartupSource) -> StartupItem {
    StartupItem {
        name: name.into(),
        entry: entry.into(),
        publisher: Sig::Value("Harbor".into()),
        command: r"C:\Harbor\harbor.exe".into(),
        source,
        enabled: Sig::Value(true),
        disabled_at: None,
        running: None,
        needs_admin: false,
        impact: Sig::Value(Impact::Low),
    }
}

/// The id that Windows gets for the switch of this app.
fn switch_id(name: &str, cx: &mut VisualTestContext) -> String {
    let json = cx.update(|window, _| window.debug_a11y_tree_json());
    let tree: Value = serde_json::from_str(&json.expect("a tree for the reader")).unwrap();
    let mut nodes = tree["nodes"].as_object().expect("nodes").values();
    let label = format!("{name} starts with Windows");
    let node = nodes.find(|node| node["aria"]["label"] == label.as_str());
    let id = node.expect("the switch")["accesskit_id"].as_str();
    id.expect("an id").to_owned()
}

#[gpui_kit::test]
fn a_press_never_reaches_the_app_that_took_the_place(cx: &mut TestAppContext) {
    let (_, view, cx) = startup::startup(cx);
    in_front(cx);
    view.update(cx, |view, cx| {
        let of_user = |name| starts(name, name, StartupSource::UserRun);
        view.startup.items = Some(Ok(vec![of_user("Alder"), of_user("Birch")]));
        cx.notify();
    });
    draw(cx);
    let [alder, birch] = ["Alder", "Birch"].map(|name| switch_id(name, cx));
    let place = cx.debug_bounds("startup-switch-Alder").unwrap().center();
    cx.simulate_mouse_down(place, MouseButton::Left, Modifiers::default());
    // Alder goes to the apps that do not start, while the button is down.
    view.update(cx, |view, cx| {
        let Some(Ok(items)) = &mut view.startup.items else {
            panic!("a list");
        };
        items[0].enabled = Sig::Value(false);
        cx.notify();
    });
    draw(cx);
    let now = cx.debug_bounds("startup-switch-Birch").unwrap().center();
    assert_eq!(now, place);
    cx.simulate_mouse_up(place, MouseButton::Left, Modifiers::default());
    draw(cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.startup.note, None);
        assert_eq!(view.startup.selected, None);
    });
    // A reader presses by the id.
    assert_eq!(switch_id("Birch", cx), birch);
    assert_ne!(birch, alder);

    // A whole press does reach it. The simulated PC does not know this app, and the page says so.
    cx.simulate_click(place, Modifiers::default());
    draw(cx);
    view.read_with(cx, |view, _| {
        let note = view.startup.note.as_deref().unwrap();
        assert!(note.starts_with("Birch is not in the list"), "{note}");
    });
}

#[gpui_kit::test]
fn two_startup_tasks_of_one_app_are_two_rows(cx: &mut TestAppContext) {
    let (_, view, cx) = startup::startup(cx);
    in_front(cx);
    view.update(cx, |view, cx| {
        let task = |entry| starts("Harbor", entry, StartupSource::Package);
        let tasks = [r"Harbor_1\Sync", r"Harbor_1\Tray"].map(task);
        view.startup.items = Some(Ok(tasks.into()));
        cx.notify();
    });
    draw(cx);
    let mut ids = Vec::new();
    for at in 1..=2 {
        press("down", cx);
        let (id, row) = followed_node(cx);
        assert_eq!(row["row_index"], at, "{row}");
        ids.push(id);
        let rows = rows(&nodes(cx));
        assert_eq!(rows.len(), 2);
        let selected = rows.iter().filter(|row| row["selected"] == true);
        assert_eq!(selected.count(), 1, "{rows:?}");
    }
    assert_ne!(ids[0], ids[1]);
}

#[gpui_kit::test]
fn a_table_says_its_name_while_the_selected_row_is_out_of_sight(cx: &mut TestAppContext) {
    let (_, view, cx) = reader(Page::Details, Story::MemoryPressure, cx);
    cx.simulate_resize(size(px(1120.), px(500.)));
    for (page, name) in [(Page::Details, "Details"), (Page::Processes, "Processes")] {
        turn(page, &view, cx);
        press("down", cx);
        press("end", cx);
        draw(cx);
        assert_eq!(followed(cx)["role"], "Row", "{name}");
        view.update(cx, |view, cx| {
            for list in [&view.details_scroll, &view.scroll] {
                list.scroll_to_item(0, ScrollStrategy::Top);
            }
            cx.notify();
        });
        draw(cx);
        let table = followed(cx);
        assert_eq!(
            (&table["role"], &table["label"]),
            (&"Group".into(), &name.into())
        );
    }
}

#[gpui_kit::test]
fn the_head_has_the_number_of_the_search_at_once_also_while_paused(cx: &mut TestAppContext) {
    let (_, view, cx) = reader(Page::Processes, Story::CpuHog, cx);
    for speed in [Speed::Normal, Speed::Paused] {
        view.update(cx, |view, cx| view.choose_speed(speed, cx));
        for letters in ["l", "lantern"] {
            view.update(cx, |view, cx| view.filter(letters.into(), cx));
            draw(cx);
            let count = view.read_with(cx, |view, _| view.hits(view.latest().as_deref()));
            let head = named(&nodes(cx), "ColumnHeader", "Name");
            assert_eq!(head["description"].as_str(), count.as_deref(), "{letters}");
        }
    }
}

#[gpui_kit::test]
fn a_total_that_cannot_be_read_says_why_in_its_head(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    // Every app still says its memory, so no cell has the reason.
    let blind = Scenario::on(Pc::laptop(), "the memory of the PC cannot be read")
        .always(pc().hides(SignalId::MemTotal));
    let source = Arc::new(SimProbe::play(blind, 7, 1_766_000_000));
    run_until(&source, 40);
    let (view, cx, _) = open(source, cx);
    in_front(cx);
    turn(Page::Processes, &view, cx);
    let nodes = nodes(cx);
    let head = named(&nodes, "ColumnHeader", "Memory");
    let words = words(&head, "description");
    assert!(words.contains(", Memory cannot be read, "), "{head}");
    let cells = labels(&nodes, "Cell");
    assert!(
        cells.iter().any(|cell| cell.ends_with(" gigabytes")),
        "{cells:?}"
    );
}

#[gpui_kit::test]
fn processes_says_the_values_of_the_row_that_the_keys_select(cx: &mut TestAppContext) {
    let (_, _, cx) = reader(Page::Processes, Story::CpuHog, cx);
    let table = followed(cx);
    assert_eq!(
        (&table["role"], &table["label"]),
        (&"Group".into(), &"Processes".into())
    );
    // An app with more than one process says how many. On the screen that is "(4)".
    let opens = |row: &&Value| row["expanded"].as_bool().is_some();
    let nodes = nodes(cx);
    let app = rows(&nodes).iter().find(opens).cloned();
    let app = app.expect("an app that opens");
    assert!(words(&app, "description").ends_with(" processes"), "{app}");
    press("down", cx);
    let row = followed(cx);
    assert_eq!(row["role"], "Row");
    let values = words(&row, "description");
    assert!(
        values.contains("Memory ") && values.contains(" gigabytes"),
        "{row}"
    );
    assert!(
        values.contains("Processor ") && values.contains(" percent"),
        "{row}"
    );
}

#[gpui_kit::test]
fn services_is_a_grid_and_its_buttons_name_the_service(cx: &mut TestAppContext) {
    let (_, cx, name) = services::services(Arc::new(crate::NoAdmin), cx);
    in_front(cx);
    draw(cx);
    let nodes = nodes(cx);
    let columns = with_role(&nodes, "ColumnHeader").len() as u64;
    let shown = stands(&nodes, "Grid", "Services", columns);
    assert_eq!(cells(&nodes), shown.len() as u64 * (columns - 1));
    let head = named(&nodes, "ColumnHeader", "Name");
    let order = words(&head, "description");
    assert!(order.starts_with("Sorted by Name, from A to Z, "), "{head}");
    let row = named(&nodes, "Row", &name);
    assert_eq!(row["selected"], true);
    assert!(words(&row, "description").starts_with("Running, "), "{row}");
    for action in ["Start", "Stop", "Restart"] {
        named(&nodes, "Button", &format!("{action}, {name}"));
    }
    assert_eq!(
        the(&nodes, "Heading")["label"],
        format!("{name} is running.")
    );
    // The mark before the state has no text, and a service that does not run says why it has no PID.
    let cells = labels(&nodes, "Cell");
    assert!(cells.contains(&"Running"), "{cells:?}");
}

#[gpui_kit::test]
fn users_is_a_tree_whose_people_open(cx: &mut TestAppContext) {
    let (source, _, cx) = reader(Page::Users, Story::MemoryPressure, cx);
    // Who is signed in is read only while the page is open.
    run_until(&source, 46);
    draw(cx);
    let nodes = nodes(cx);
    let columns = with_role(&nodes, "ColumnHeader").len() as u64;
    let shown = stands(&nodes, "TreeGrid", "Users", columns);
    // Only the person has a time of signing in.
    let people = 1;
    let blank = shown.len() as u64 - people;
    assert_eq!(cells(&nodes), shown.len() as u64 * (columns - 1) - blank);
    let grid = the(&nodes, "TreeGrid");
    assert_eq!(grid["row_count"], shown.len() as u64 + 1);
    let person = &shown[0];
    assert_eq!(person["level"], 0);
    // Until the user chooses, that person is selected, and the reader follows their row.
    assert_eq!(followed(cx)["label"], person["label"]);
    assert_eq!(person["selected"], true);
    let values = words(person, "description");
    assert!(values.starts_with("You, "), "{person}");
    assert!(values.contains(" processes, Signed in "), "{person}");
    assert!(values.contains("Memory "), "{person}");
    let opened = person["expanded"].as_bool().expect("a person opens");
    assert_eq!(opened, shown[1]["level"] == 1, "{shown:?}");
    // The largest number of a column is only bold on the screen; the head has the total in words.
    let memory = named(&nodes, "ColumnHeader", "Memory");
    assert!(
        words(&memory, "description").ends_with(" gigabytes"),
        "{memory}"
    );
    let cells = labels(&nodes, "Cell");
    for unit in [
        " gigabytes",
        " percent",
        " megabytes per second",
        " megabits per second",
    ] {
        assert!(
            cells.iter().any(|cell| cell.ends_with(unit)),
            "{unit}: {cells:?}"
        );
    }

    // The buttons that come later say so, and whom they are about.
    let name = words(person, "label");
    let sign_out = named(&nodes, "Button", &format!("Sign out, {name}"));
    assert!(
        words(&sign_out, "description").contains("later version"),
        "{sign_out}"
    );

    // The keys go to the next row beside the person, past the apps. Then the person says only what
    // stands beside the name.
    press("down", cx);
    let row = followed(cx);
    assert_eq!(row["label"], "Windows and services");
    assert!(words(&row, "description").contains("Memory "), "{row}");
    let person = named(&self::nodes(cx), "Row", name);
    assert_eq!(person["selected"], false);
    let beside = words(&person, "description");
    assert!(beside.ends_with(" processes"), "{person}");
}

#[gpui_kit::test]
fn startup_apps_are_switches_with_their_state(cx: &mut TestAppContext) {
    let (_, view, cx) = startup::startup(cx);
    in_front(cx);
    draw(cx);
    let nodes = nodes(cx);
    let columns = with_role(&nodes, "ColumnHeader").len() as u64;
    let shown = stands(&nodes, "Grid", "Startup apps", columns);
    assert_eq!(cells(&nodes), shown.len() as u64 * (columns - 1));
    let grid = the(&nodes, "Grid");
    assert_eq!(grid["row_count"], shown.len() as u64 + 1);
    let impact = named(&nodes, "ColumnHeader", "Slows the start");
    let order = "Sorted by Slows the start, largest first";
    assert_eq!(words(&impact, "description"), order);
    // Each group has its title and counts its own rows.
    let groups = view.read_with(cx, |view, _| {
        match startup_apps::page(&view.startup, &view.texts) {
            startup_apps::Page::Table { groups, .. } => groups,
            _ => panic!("a table"),
        }
    });
    for group in &groups {
        let node = named(&nodes, "RowGroup", &group.title);
        assert_eq!(node["size_of_set"], group.rows.len() as u64);
    }
    for row in groups.iter().flat_map(|group| &group.rows) {
        let switch = named(
            &nodes,
            "Switch",
            &format!("{} starts with Windows", row.name),
        );
        let state = row.on.map(|on| if on { "True" } else { "False" });
        assert_eq!(switch["toggled"].as_str(), state, "{switch}");
        // Whose switch cannot be used says why.
        if let Some(why) = &row.locked {
            assert_eq!(words(&switch, "description"), why);
        }
    }
    let cells = labels(&nodes, "Cell");
    assert!(cells.contains(&"On") && cells.contains(&"Off"), "{cells:?}");

    // The keyboard moves the selected row, and the space bar switches it at once.
    press("down", cx);
    let row = followed(cx);
    assert_eq!(row["role"], "Row");
    assert!(words(&row, "description").contains("Starts O"), "{row}");
}

#[gpui_kit::test]
fn startup_apps_says_its_name_when_the_selected_entry_is_gone(cx: &mut TestAppContext) {
    let (_, view, cx) = startup::startup(cx);
    in_front(cx);
    view.update(cx, |view, cx| {
        view.startup.selected = Some("removed since".into());
        cx.notify();
    });
    draw(cx);
    let table = followed(cx);
    assert_eq!(
        (&table["role"], &table["label"]),
        (&"Group".into(), &"Startup apps".into())
    );
}

#[gpui_kit::test]
fn a_paused_window_says_at_once_what_a_later_answer_brings(cx: &mut TestAppContext) {
    let (_, view, cx) = startup::startup(cx);
    in_front(cx);
    press("down", cx);
    let before = followed(cx);
    assert!(words(&before, "description").contains("Publisher "));
    view.update(cx, |view, cx| {
        view.choose_speed(Speed::Paused, cx);
        let Some(Ok(items)) = &mut view.startup.items else {
            panic!("a list");
        };
        for item in items {
            item.publisher = Sig::Value("Notepad++".into());
        }
        cx.notify();
    });
    draw(cx);
    // The plus is a part of the name. It does not say that something could not be read.
    let row = followed(cx);
    assert_eq!(row["label"], before["label"]);
    let words = words(&row, "description");
    assert!(words.contains("Publisher Notepad++, "), "{row}");
    let cells = nodes(cx);
    assert!(labels(&cells, "Cell").contains(&"Notepad++"));
}

#[gpui_kit::test]
fn a_switch_of_every_user_says_that_windows_will_ask(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::Calm);
    run_until(&source, 5);
    let fake = Arc::new(services::Fake::default());
    let history = Arc::new(NoFile::default());
    let (view, cx, _) = open_all(source.clone(), history, fake.clone(), cx);
    in_front(cx);
    startup::show(Page::Startup, &source, &view, cx);
    let asks = |cx: &mut VisualTestContext| {
        let nodes = nodes(cx);
        let switches = with_role(&nodes, "Switch").into_iter();
        let words = switches.filter_map(|switch| switch["description"].as_str());
        words
            .filter(|words| *words == "Windows will ask you to approve")
            .count()
    };
    assert!(asks(cx) > 0);
    // Not while the approval lasts.
    fake.set(|admin| admin.grant = Grant::Active);
    draw(cx);
    assert_eq!(asks(cx), 0);
}

#[gpui_kit::test]
fn app_history_is_a_grid_with_times_in_words(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::Calm);
    let history = Arc::new(NoFile::with_past(MemStore::with_past(source.past())));
    let (view, cx, _) = open_with(source.clone(), history, cx);
    in_front(cx);
    run_until(&source, 5);
    draw(cx);
    turn(Page::AppHistory, &view, cx);
    let nodes = nodes(cx);
    let columns = with_role(&nodes, "ColumnHeader").len() as u64;
    let shown = stands(&nodes, "Grid", "App history", columns);
    assert_eq!(cells(&nodes), shown.len() as u64 * (columns - 1));
    // Its rows cannot be selected.
    assert!(shown.iter().all(|row| row["selected"].is_null()));
    let head = named(&nodes, "ColumnHeader", "Processor time, approximate");
    let order = words(&head, "description");
    assert_eq!(
        order,
        "Sorted by Processor time, approximate, largest first"
    );
    let cells = labels(&nodes, "Cell");
    let time = |cell: &&&str| cell.ends_with(" minutes") || cell.ends_with(" hours");
    assert!(cells.iter().any(|cell| time(&cell)), "{cells:?}");
    let ranges = the(&nodes, "RadioGroup");
    assert_eq!(ranges["size_of_set"], 3);
    let chosen: Vec<_> = with_role(&nodes, "RadioButton")
        .into_iter()
        .filter(|range| range["toggled"] == "True")
        .collect();
    assert_eq!(chosen.len(), 1, "{chosen:?}");
}

#[test]
fn a_dash_says_what_cannot_be_read_and_why() {
    let texts = Texts::english();
    let said = |cell: Cell| cell.said("Memory", &texts, |written| spoken::aloud(&texts, written));
    assert_eq!(
        said(Cell::unread("For the tooltip.".into(), Why::AccessDenied)),
        "Memory cannot be read, Windows does not allow this"
    );
    // This one explains itself.
    let none = Cell::missing("There is no PID.".into());
    assert_eq!(said(none), "There is no PID.");
    // A part of it could not be read.
    let part = Cell::at_least("3 MB");
    assert_eq!(part.text, "3 MB+");
    assert_eq!(said(part), "At least 3 megabytes");
}

#[gpui_kit::test]
fn the_search_field_tells_its_hits_when_the_typing_rests(cx: &mut TestAppContext) {
    let (_, view, cx) = reader(Page::Processes, Story::CpuHog, cx);
    let field = |cx: &mut VisualTestContext| the(&nodes(cx), "SearchInput");
    assert_eq!(field(cx)["label"], "Search processes");
    press("ctrl-f", cx);
    cx.simulate_input("lantern");
    draw(cx);
    // Every key would bring a number of its own.
    assert_eq!(field(cx)["label"], "Search processes");
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    draw(cx);
    let count = view.read_with(cx, |view, _| {
        let latest = view.latest();
        crate::processes::table(latest.as_deref(), &view.table, &view.texts)
            .unwrap()
            .count
    });
    assert!(count.contains(" of "), "{count}");
    let name = format!("Search processes, {count}");
    assert_eq!(field(cx)["label"], name.as_str());
    named(&nodes(cx), "Button", "Clear search");
    press("escape", cx);
    assert_eq!(field(cx)["label"], "Search processes");
}

#[gpui_kit::test]
fn the_search_field_never_keeps_an_old_number(cx: &mut TestAppContext) {
    let (_, view, cx) = reader(Page::Processes, Story::CpuHog, cx);
    let field = |cx: &mut VisualTestContext| {
        let field = the(&nodes(cx), "SearchInput");
        words(&field, "label").to_owned()
    };
    let rest = |cx: &mut VisualTestContext| {
        cx.executor().advance_clock(Duration::from_secs(2));
        cx.run_until_parked();
        draw(cx);
    };
    // A letter typed in the table goes into the field, which sends no event of a change for it.
    press("l", cx);
    rest(cx);
    let one = field(cx);
    assert!(one.contains(" of "), "{one}");

    // Details counts its own rows.
    turn(Page::Details, &view, cx);
    let hits = view.read_with(cx, |view, _| {
        let latest = view.latest();
        let procs = latest.as_deref().unwrap().procs.data.value().unwrap();
        let table = view.details_table(latest.as_deref()).unwrap();
        format!("{} of {}", table.rows.len(), procs.rows.len())
    });
    assert_eq!(field(cx), format!("Search processes, {hits}"));
    // Processes finds others with this letter, and the number on the screen is that of the ear.
    assert_ne!(field(cx), one);
    let drawn = format!("search-hits-{hits}").leak();
    assert!(cx.debug_bounds(drawn).is_some(), "{hits} is not drawn");

    // Other parts of the window empty the search without the field.
    view.update(cx, |view, cx| view.filter(String::new(), cx));
    draw(cx);
    assert_eq!(field(cx), "Search processes");
    rest(cx);
    assert_eq!(field(cx), "Search processes");
}

use super::{Does, Entry, Heading, Kind, Open, State, entries, place, remembered, step};
use crate::palette::Command;
use tasklumen_core::model::{GroupId, Mono, Page, ProbeSource};
use tasklumen_core::sim::{SimProbe, Story};
use tasklumen_i18n::Texts;

/// A history is kept, and the numbers move.
const KEPT: State = State {
    history: true,
    paused: false,
    records: false,
};

fn after(story: Story, seconds: u64) -> SimProbe {
    let source = SimProbe::new(story, 7, 1_766_000_000);
    let begins = source.begins().0;
    for second in 0..=seconds {
        source.pump(Mono(begins + second * 1000));
    }
    source
}

fn typed(query: &str, source: &SimProbe, texts: &Texts) -> Open {
    let mut open = Open::default();
    open.typed(query, source.latest().as_deref(), texts);
    open
}

fn words(list: &[Entry]) -> Vec<&str> {
    list.iter().map(|entry| entry.words.as_str()).collect()
}

#[test]
fn nothing_typed_offers_the_last_commands_then_the_pages() {
    let texts = Texts::english();
    let source = after(Story::Calm, 5);
    let snapshot = source.latest();
    let open = Open::default();
    let list = entries(&open, snapshot.as_deref(), &[], KEPT, &texts);
    assert_eq!(
        words(&list),
        [
            "Now",
            "Look back",
            "Processes",
            "Find who is using a file, folder or port",
            "Performance",
            "App history",
            "Startup apps",
            "Users",
            "Details",
            "Services",
            "Settings",
        ]
    );
    assert!(list.iter().all(|entry| entry.on && entry.typed.is_none()));
    assert!(list.iter().all(|entry| entry.heading == Heading::Pages));

    // The last two, newest first, and a page only once.
    let last = [
        Does::Page(Page::Services),
        Does::Command(Command::PauseHour),
        Does::Page(Page::Users),
    ];
    let list = entries(&open, snapshot.as_deref(), &last, KEPT, &texts);
    assert_eq!(
        words(&list)[..3],
        ["Services", "Pause the history for an hour", "Now"]
    );
    assert_eq!(
        list.iter()
            .filter(|entry| entry.words == "Services")
            .count(),
        1
    );
    let headings: Vec<Heading> = list.iter().map(|entry| entry.heading).collect();
    assert_eq!(
        headings[..3],
        [Heading::Last, Heading::Last, Heading::Pages]
    );
    // Without a history its commands are not offered.
    let list = entries(&open, snapshot.as_deref(), &last, State::default(), &texts);
    assert_eq!(words(&list)[..2], ["Services", "Now"]);
    assert!(!remembered(&Does::End(GroupId(1))));
    assert!(remembered(&Does::Show(GroupId(1))));
}

#[test]
fn an_app_comes_first_with_its_commands_and_ends_nothing_itself() {
    let texts = Texts::english();
    let source = after(Story::CpuHog, 20);
    let snapshot = source.latest();
    let open = typed("lantern", &source, &texts);
    let list = entries(&open, snapshot.as_deref(), &[], KEPT, &texts);
    let first = &list[0];
    assert_eq!(first.words, "Lanternfish Video");
    assert_eq!(first.kind, Kind::App);
    assert!(matches!(first.does, Does::Show(_)));
    assert_eq!(first.typed, Some(0..7));
    // Its memory and its processes, as in the table.
    let fact = first.fact.clone().unwrap();
    assert!(fact.contains(" GB, ") && fact.contains("process"), "{fact}");
    let kinds: Vec<Kind> = list
        .iter()
        .take_while(|entry| entry.does.group().is_some())
        .map(|entry| entry.kind)
        .collect();
    assert!(kinds.contains(&Kind::End), "{kinds:?}");
    let end = list.iter().find(|entry| entry.kind == Kind::End).unwrap();
    assert_eq!(end.words, "End Lanternfish Video…");
    assert_eq!(end.typed, Some(4..11));
    // A page and a command are found by a part of their words, whatever its case.
    let list = entries(
        &typed("COPY", &source, &texts),
        snapshot.as_deref(),
        &[],
        KEPT,
        &texts,
    );
    assert_eq!(list[0].words, "Save a copy of the history");
    assert!(list[1..].iter().all(|entry| entry.kind == Kind::Service));
    let list = entries(
        &typed("serv", &source, &texts),
        snapshot.as_deref(),
        &[],
        KEPT,
        &texts,
    );
    let page = list
        .iter()
        .position(|entry| entry.does == Does::Page(Page::Services))
        .unwrap();
    assert!(
        list[..page]
            .iter()
            .all(|entry| entry.does.group().is_some())
    );
}

#[test]
fn a_service_is_found_by_either_name_and_says_its_state() {
    let texts = Texts::english();
    let source = after(Story::Calm, 5);
    let snapshot = source.latest();
    let services = snapshot.as_ref().unwrap().services.data.value().unwrap();
    let row = services.iter().find(|row| &*row.name == "Spooler").unwrap();
    let list = entries(
        &typed("spooler", &source, &texts),
        snapshot.as_deref(),
        &[],
        KEPT,
        &texts,
    );
    let found = list
        .iter()
        .find(|entry| entry.kind == Kind::Service)
        .unwrap();
    assert_eq!(found.does, Does::Service(row.name.clone()));
    assert_eq!(found.words, &*row.display_name);
    assert_eq!(found.fact, Some(crate::services::state(&texts, row.state)));
}

#[test]
fn an_app_that_ended_stays_off_and_says_so() {
    let texts = Texts::english();
    let source = after(Story::Calm, 5);
    let snapshot = source.latest();
    let gone = GroupId(u32::MAX);
    let open = Open {
        query: "harbor".into(),
        apps: vec![
            Entry {
                does: Does::Show(gone),
                kind: Kind::App,
                heading: Heading::Apps,
                words: "Harbor Sync".into(),
                typed: Some(0..6),
                fact: Some("2.0%".into()),
                on: true,
            },
            Entry {
                does: Does::End(gone),
                kind: Kind::End,
                heading: Heading::Commands,
                words: "End Harbor Sync…".into(),
                typed: Some(4..10),
                fact: None,
                on: true,
            },
        ],
        ..Open::default()
    };
    let list = entries(&open, snapshot.as_deref(), &[], KEPT, &texts);
    assert_eq!(words(&list)[..2], ["Harbor Sync", "End Harbor Sync…"]);
    assert!(!list[0].on && !list[1].on);
    assert_eq!(list[0].fact.as_deref(), Some("Ended"));
    assert_eq!(list[1].fact, None);
}

#[test]
fn the_keys_skip_what_is_off_and_stop_at_the_ends() {
    let entry = |on| Entry {
        does: Does::Page(Page::Now),
        kind: Kind::Page,
        heading: Heading::Pages,
        words: String::new(),
        typed: None,
        fact: None,
        on,
    };
    let list = [entry(false), entry(true), entry(false), entry(true)];
    assert_eq!(step(&list, 0, 0), 1);
    assert_eq!(step(&list, 1, 1), 3);
    assert_eq!(step(&list, 3, 1), 3);
    assert_eq!(step(&list, 3, -1), 1);
    assert_eq!(step(&list, 1, -1), 1);
    assert_eq!(step(&[entry(false)], 0, 1), 0);
}

#[test]
fn nothing_found_is_an_empty_list() {
    let texts = Texts::english();
    let source = after(Story::Calm, 5);
    let snapshot = source.latest();
    let list = entries(
        &typed("wednesday", &source, &texts),
        snapshot.as_deref(),
        &[],
        KEPT,
        &texts,
    );
    assert!(list.is_empty());
}

#[test]
fn many_apps_leave_room_and_only_the_first_brings_its_commands() {
    let texts = Texts::english();
    let source = after(Story::Calm, 5);
    let snapshot = source.latest();
    let list = entries(
        &typed("serv", &source, &texts),
        snapshot.as_deref(),
        &[],
        KEPT,
        &texts,
    );
    let apps = list.iter().filter(|entry| entry.kind == Kind::App).count();
    assert!(apps <= 5, "{apps}");
    // The parts come in their order, each once.
    let mut parts: Vec<Heading> = list.iter().map(|entry| entry.heading).collect();
    parts.dedup();
    let order = [
        Heading::Apps,
        Heading::Commands,
        Heading::Pages,
        Heading::History,
        Heading::Services,
    ];
    let expected: Vec<Heading> = order
        .into_iter()
        .filter(|part| parts.contains(part))
        .collect();
    assert_eq!(parts, expected);
    assert!(parts.contains(&Heading::Pages) && parts.contains(&Heading::Services));
    // Commands belong to the first app only.
    let first = list[0].does.group();
    assert!(
        list.iter()
            .filter(|entry| entry.heading == Heading::Commands)
            .all(|entry| entry.does.group() == first)
    );
}

#[test]
fn the_place_of_an_entry_counts_the_headings_over_it() {
    let entry = |heading| Entry {
        does: Does::Page(Page::Now),
        kind: Kind::Page,
        heading,
        words: String::new(),
        typed: None,
        fact: None,
        on: true,
    };
    let list = [
        entry(Heading::Apps),
        entry(Heading::Apps),
        entry(Heading::Pages),
        entry(Heading::Services),
    ];
    assert_eq!(place(&list, 0), 1);
    assert_eq!(place(&list, 1), 2);
    assert_eq!(place(&list, 2), 4);
    assert_eq!(place(&list, 3), 6);
}

#[test]
fn a_path_or_a_port_offers_to_look_for_its_app_first() {
    let texts = Texts::english();
    let source = after(Story::Calm, 5);
    let snapshot = source.latest();
    let first = |query: &str| {
        let open = typed(query, &source, &texts);
        let list = entries(&open, snapshot.as_deref(), &[], KEPT, &texts);
        list.into_iter()
            .next()
            .filter(|entry| entry.kind == Kind::Find)
    };
    let port = first("5173").unwrap();
    assert_eq!(port.words, "Which app is using port 5173?");
    assert_eq!(port.does, Does::Find("5173".into()));
    let path = first(r"D:\Posters\Harvest.pdf").unwrap();
    assert_eq!(path.words, "Which app is using this file or folder?");
    assert_eq!(path.fact.as_deref(), Some("Harvest.pdf"));
    assert!(first("harbor").is_none());
    // What somebody looked for is not offered again.
    assert!(!remembered(&path.does));
}

#[test]
fn the_numbers_can_be_measured_paused_and_let_go_on_also_without_a_history() {
    let texts = Texts::english();
    let source = after(Story::Calm, 5);
    let snapshot = source.latest();
    let offered = |query: &str, paused| {
        let now = State {
            history: false,
            paused,
            records: false,
        };
        let open = typed(query, &source, &texts);
        let list = entries(&open, snapshot.as_deref(), &[], now, &texts);
        let commands = list.into_iter().filter(|one| one.kind == Kind::Command);
        let commands = commands.filter(|one| one.heading == Heading::Numbers);
        commands.map(|one| (one.does, one.fact)).collect::<Vec<_>>()
    };
    let measure = (Does::Command(Command::Measure), Some("F5".to_owned()));
    let pause = (Does::Command(Command::Pause), None);
    let go_on = (Does::Command(Command::GoOn), None);
    assert_eq!(offered("measure", false), [measure]);
    assert_eq!(offered("numbers", false), [pause]);
    assert_eq!(offered("numbers", true), [go_on]);
}

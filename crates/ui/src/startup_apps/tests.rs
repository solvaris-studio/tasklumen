use super::*;
use tasklumen_core::model::{Consumer, Mono, ProbeSource, Query, Why};
use tasklumen_core::sim::{SimProbe, Story};

fn item(name: &str, enabled: Sig<bool>, impact: Sig<Impact>, source: StartupSource) -> StartupItem {
    StartupItem {
        name: name.into(),
        entry: name.into(),
        publisher: Sig::Unavailable(Why::NotSupported),
        command: format!("C:\\{name}.exe").into(),
        source,
        enabled,
        disabled_at: None,
        running: None,
        needs_admin: false,
        impact,
    }
}

fn answered(items: Vec<StartupItem>) -> Asked {
    let mut asked = Asked {
        id: Some(RequestId(1)),
        ..Asked::default()
    };
    asked.take(Answer {
        done: true,
        result: Ok(Found::Startup(items)),
    });
    asked
}

#[test]
fn the_apps_that_start_come_first_and_the_heaviest_lead_each_group() {
    let texts = Texts::english();
    let asked = answered(vec![
        item(
            "Linden Mail",
            Sig::Value(false),
            Sig::Value(Impact::High),
            StartupSource::UserRun,
        ),
        item(
            "Merrow Updater",
            Sig::Value(true),
            Sig::Value(Impact::Low),
            StartupSource::ScheduledTask,
        ),
        item(
            "Harbor Sync",
            Sig::Value(true),
            Sig::Value(Impact::High),
            StartupSource::UserRun,
        ),
        item(
            "Kestrel Audio",
            Sig::Value(true),
            Sig::Unavailable(Why::NotSampledYet),
            StartupSource::MachineRun,
        ),
    ]);
    assert_eq!(asked.id, None);
    let Page::Table {
        title,
        count,
        groups,
    } = page(&asked, &texts)
    else {
        panic!("a table");
    };
    assert_eq!(title, "3 apps start with Windows.");
    assert_eq!(count, "4 entries");
    assert_eq!(groups.len(), 2);
    let names: Vec<&str> = groups[0].rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(names, ["Harbor Sync", "Merrow Updater", "Kestrel Audio"]);
    assert_eq!(groups[0].rows[1].kind.as_deref(), Some("Scheduled task"));
    assert_eq!(groups[1].rows[0].on, Some(false));
    let unmeasured = &groups[0].rows[2].impact;
    assert_eq!(unmeasured.text, crate::now::MISSING);
    assert!(unmeasured.why.is_some());
    assert!(groups[0].rows[0].publisher.why.is_some());
}

#[test]
fn a_switched_row_stays_in_its_group_until_the_page_opens_again() {
    let texts = Texts::english();
    let low = || Sig::Value(Impact::Low);
    let mut asked = answered(vec![
        item(
            "Harbor Sync",
            Sig::Value(true),
            low(),
            StartupSource::UserRun,
        ),
        item(
            "Linden Mail",
            Sig::Value(false),
            low(),
            StartupSource::UserFolder,
        ),
    ]);
    let table = |asked: &Asked| {
        let Page::Table { title, groups, .. } = page(asked, &texts) else {
            panic!("a table");
        };
        let rows = |group: &Group| -> Vec<(String, Option<bool>)> {
            let rows = group.rows.iter();
            rows.map(|row| (row.name.clone(), row.on)).collect()
        };
        (title, groups.iter().map(rows).collect::<Vec<_>>())
    };
    let harbor = keys(&asked, &texts)[0].clone();
    let (item, on) = asked.turn(&harbor).unwrap();
    assert_eq!((&*item.entry, on), ("Harbor Sync", false));
    asked.has_switched(harbor.clone(), false);
    let mail = ("Linden Mail".to_owned(), Some(false));
    let (title, groups) = table(&asked);
    assert_eq!(title, "No app starts with Windows.");
    assert_eq!(groups[0], [("Harbor Sync".to_owned(), Some(false))]);
    assert_eq!(groups[1], std::slice::from_ref(&mail));
    // The next click turns it back, and its group is still the one that it had.
    assert!(asked.turn(&harbor).unwrap().1);
    asked.has_switched(harbor.clone(), true);
    assert_eq!(table(&asked).0, "One app starts with Windows.");
    asked.has_switched(harbor, false);
    assert_eq!(table(&asked).1.len(), 2);
    // Opened again, it is with those that do not start, before Windows has answered.
    asked.settle();
    let (_, groups) = table(&asked);
    assert_eq!(groups, [[("Harbor Sync".to_owned(), Some(false)), mail]]);
}

#[test]
fn a_switch_that_cannot_be_used_says_why() {
    let texts = Texts::english();
    let on = || Sig::Value(true);
    let low = || Sig::Value(Impact::Low);
    let mut elevated = item("Elevated", on(), low(), StartupSource::UserRun);
    elevated.needs_admin = true;
    let unknown = Sig::Unavailable(Why::SourceFailed);
    let items = vec![
        item("Of the user", on(), low(), StartupSource::UserFolder),
        item("Of the PC", on(), low(), StartupSource::MachineRun),
        item("Task", on(), low(), StartupSource::ScheduledTask),
        item("Store", on(), low(), StartupSource::Package),
        item("Unknown", unknown, low(), StartupSource::UserRun),
        elevated,
    ];
    let asked = answered(items.clone());
    let why = |name: &str| {
        let item = items.iter().find(|item| *item.name == *name).unwrap();
        let locked = row(&asked, item, &texts).locked;
        // What says why it cannot be used is never switched.
        assert_eq!(locked.is_some(), asked.turn(&key(item)).is_none(), "{name}");
        locked.unwrap_or_default()
    };
    assert_eq!(why("Of the user"), "");
    // The service of Tasklumen switches it.
    assert_eq!(why("Of the PC"), "");
    assert!(why("Elevated").starts_with("Only an administrator"));
    assert!(why("Task").contains("Task Scheduler"));
    assert!(why("Store").contains("Windows Settings"));
    assert!(why("Unknown").starts_with("Windows did not say"));
}

#[test]
fn an_app_of_every_user_waits_for_a_copy_that_can_ask_the_service() {
    let texts = Texts::english();
    let on = || Sig::Value(true);
    let low = || Sig::Value(Impact::Low);
    let unknown = Sig::Unavailable(Why::SourceFailed);
    let items = vec![
        item("Run", on(), low(), StartupSource::MachineRun),
        item("Run32", on(), low(), StartupSource::MachineRun32),
        item("Folder", on(), low(), StartupSource::CommonFolder),
        item("Unknown", unknown, low(), StartupSource::MachineRun),
        item("Mine", on(), low(), StartupSource::UserRun),
    ];
    let mut asked = answered(items.clone());
    let locked = |asked: &Asked, name: &str| {
        let item = items.iter().find(|item| *item.name == *name).unwrap();
        let locked = row(asked, item, &texts).locked;
        assert_eq!(locked.is_some(), asked.turn(&key(item)).is_none(), "{name}");
        locked
    };
    for name in ["Run", "Run32", "Folder", "Mine"] {
        assert_eq!(locked(&asked, name), None, "{name}");
    }
    assert!(locked(&asked, "Unknown").is_some());
    for (missing, words) in [
        (Missing::NotThisCopy, "setup installed"),
        (Missing::NotInstalled, "Tasklumen service"),
    ] {
        asked.admin = Some(missing);
        for name in ["Run", "Run32", "Folder"] {
            let why = locked(&asked, name).unwrap();
            assert!(why.contains(words), "{name}: {why}");
        }
        // The user's own apps need nobody.
        assert_eq!(locked(&asked, "Mine"), None);
    }
}

#[test]
fn before_the_answer_it_reads_and_an_empty_list_says_so() {
    let texts = Texts::english();
    assert!(matches!(page(&Asked::default(), &texts), Page::Reading(_)));
    assert_eq!(
        page(&answered(Vec::new()), &texts),
        Page::Nothing("No app starts with Windows.".into())
    );
    let mut refused = Asked::default();
    refused.take(Answer {
        done: true,
        result: Err(Refused::AccessDenied),
    });
    assert!(matches!(page(&refused, &texts), Page::Failed(_)));
}

#[test]
fn the_simulated_pc_answers_and_the_selection_is_kept_by_its_key() {
    let texts = Texts::english();
    let source = SimProbe::new(Story::Calm, 7, 1_766_000_000);
    let id = source.request(Consumer::Window, Query::StartupItems);
    source.pump(Mono(source.begins().0));
    let mut asked = Asked {
        id: Some(id),
        ..Asked::default()
    };
    asked.take(source.take(id).expect("an answer"));
    let keys = keys(&asked, &texts);
    assert!(!keys.is_empty());
    asked.selected = Some(keys[0].clone());
    let Page::Table { groups, .. } = page(&asked, &texts) else {
        panic!("a table");
    };
    let chosen: Vec<&Row> = groups
        .iter()
        .flat_map(|group| &group.rows)
        .filter(|row| row.selected)
        .collect();
    assert_eq!(chosen.len(), 1);
    assert_eq!(chosen[0].key, keys[0]);
}

#[test]
fn two_entries_with_the_same_command_are_two_entries() {
    let texts = Texts::english();
    let twin = |entry: &str, source| StartupItem {
        entry: entry.into(),
        command: "C:\\sync.exe".into(),
        ..item(
            "Harbor Sync",
            Sig::Value(true),
            Sig::Value(Impact::Low),
            source,
        )
    };
    // Two values of one registry key, and two shortcuts in one folder.
    for (source, names) in [
        (StartupSource::UserRun, ["Sync", "Sync at sign-in"]),
        (StartupSource::UserFolder, ["Sync.lnk", "Sync (2).lnk"]),
    ] {
        let mut asked = answered(names.map(|name| twin(name, source)).into());
        let both = keys(&asked, &texts);
        assert_eq!(both.len(), 2);
        assert_ne!(both[0], both[1]);

        // A click on the second switches the second, and the first stays as it is.
        let second = key(&twin(names[1], source));
        let (item, on) = asked.turn(&second).expect("it can be switched");
        assert_eq!((&*item.entry, on), (names[1], false));
        asked.has_switched(second.clone(), false);
        asked.selected = Some(second);
        let Page::Table { groups, .. } = page(&asked, &texts) else {
            panic!("a table");
        };
        let rows: Vec<&Row> = groups.iter().flat_map(|group| &group.rows).collect();
        let on: Vec<_> = rows.iter().map(|row| row.on).collect();
        assert_eq!(on, [Some(true), Some(false)]);
        assert_eq!(rows.iter().filter(|row| row.selected).count(), 1);
    }
}

use super::*;
use tasklumen_core::model::{
    ColumnSet, Consumer, Demand, Locker, Page, ProbeSource, Query, SignalSet, Surface,
};
use tasklumen_core::sim::{SimProbe, Story};

fn run(source: &SimProbe, from: u64, to: u64) {
    let begins = source.begins().0;
    for second in from..=to {
        source.pump(Mono(begins + second * 1000));
    }
}

fn after(seconds: u64) -> SimProbe {
    let source = SimProbe::new(Story::CpuHog, 7, 1_766_000_000);
    source.set_demand(
        Consumer::Window,
        Demand {
            surface: Surface::Visible,
            page: Page::Ports,
            columns: ColumnSet::EMPTY,
            rows: Vec::new().into_iter().collect(),
            signals: SignalSet::EMPTY,
        },
    );
    run(&source, 0, seconds);
    source
}

/// The page after the simulated PC has answered.
fn ask(source: &SimProbe, path: &str, network_ok: bool) -> (Search, Shown) {
    let query = Query::FileLockers {
        path: path.to_owned(),
        network_ok,
        below: true,
    };
    let id = source.request(Consumer::Window, query);
    let mut search = Search::new(path.to_owned(), network_ok, id);
    let snapshot = source.latest();
    search.take(source.take(id).unwrap(), snapshot.as_deref());
    let asked = Asked::new(What::Path(search.clone()));
    let shown = page(&asked, snapshot.as_deref(), &Texts::english());
    (search, shown)
}

fn port(source: &SimProbe, port: u16) -> Shown {
    let asked = Asked::new(What::Port(port));
    page(&asked, source.latest().as_deref(), &Texts::english())
}

fn notes(shown: &Shown) -> String {
    let lines = shown.notes.iter().flat_map(|note| {
        let head = note.head.iter().cloned();
        head.chain([note.text.clone()]).collect::<Vec<_>>()
    });
    lines.collect::<Vec<_>>().join(" ")
}

fn cells(row: &Row) -> Vec<&str> {
    row.cells.iter().map(|cell| cell.text.as_str()).collect()
}

/// The process of an app of this name.
fn process(source: &SimProbe, name: &str) -> ProcId {
    let (texts, snapshot) = (Texts::english(), source.latest().unwrap());
    let apps = snapshot.apps.data.value().unwrap();
    apps.iter()
        .find(|group| texts.title(&group.title) == name)
        .map(|group| group.lead)
        .unwrap()
}

fn locker(proc: ProcId, file: &str, likely: bool) -> Locker {
    Locker {
        proc,
        file: file.into(),
        service: None,
        likely,
    }
}

/// The page for an answer that was made by hand.
fn shown(source: &SimProbe, lockers: Lockers, change: impl FnOnce(&mut Search)) -> Shown {
    let mut search = Search::new(r"D:\Posters".to_owned(), false, RequestId(1));
    let snapshot = source.latest();
    let answer = Answer {
        done: true,
        result: Ok(Found::Lockers(lockers)),
    };
    search.take(answer, snapshot.as_deref());
    change(&mut search);
    let asked = Asked::new(What::Path(search));
    page(&asked, snapshot.as_deref(), &Texts::english())
}

#[test]
fn digits_are_a_port_and_a_drive_or_a_server_is_a_path() {
    for (typed, port) in [("5173", 5173), (" 1 ", 1), ("65535", 65535)] {
        assert_eq!(meaning(typed), Meaning::Port(port), "{typed}");
    }
    for (typed, path) in [
        (r"D:\Posters\Harvest.pdf", r"D:\Posters\Harvest.pdf"),
        (
            "\"D:\\Posters\\Two words.pdf\"",
            r"D:\Posters\Two words.pdf",
        ),
        ("d:/Posters/Harvest.pdf", r"d:\Posters\Harvest.pdf"),
        ("D:", r"D:\"),
        (r"\\files-01\shared", r"\\files-01\shared"),
        ("//files-01/shared", r"\\files-01\shared"),
    ] {
        assert_eq!(meaning(typed), Meaning::Path(path.to_owned()), "{typed}");
    }
    for typed in [
        "0",
        "65536",
        "99999999999999999999",
        "harvest.pdf",
        "-1",
        "80 443",
        "C:plan",
    ] {
        assert_eq!(meaning(typed), Meaning::Neither, "{typed}");
    }
    for typed in ["", "   ", "\"\""] {
        assert_eq!(meaning(typed), Meaning::Nothing, "{typed}");
    }
}

#[test]
fn the_page_begins_with_what_can_be_typed() {
    let texts = Texts::english();
    let start = page(&Asked::default(), None, &texts);
    assert_eq!(start.title.plain(), "Which app is using it?");
    assert!(start.start && !start.wrong && start.table.is_none());
    let wrong = page(&Asked::new(What::Neither("harvest".into())), None, &texts);
    assert!(wrong.start && wrong.wrong);
}

#[test]
fn the_title_names_the_app_that_has_the_file_open() {
    let source = after(30);
    let (_, shown) = ask(&source, r"C:\Films\harvest.mp4", false);
    assert_eq!(shown.title.plain(), "Lanternfish Video has this file open.");
    let table = shown.table.as_ref().unwrap();
    assert_eq!((table.count.as_str(), table.rows.len()), ("1 entry", 1));
    let row = &table.rows[0];
    assert_eq!(row.name.text, "Lanternfish Video");
    assert_eq!(cells(row)[..2], ["harvest.mp4", "Certain"]);
    assert_eq!(row.cells[0].tip.as_deref(), Some(r"C:\Films\harvest.mp4"));
    assert!(row.proc.is_some() && shown.again && !shown.looking);
    assert_eq!(shown.location.as_deref(), Some(r"C:\Films\harvest.mp4"));
    // Nothing in the list is only likely, so the word is not explained.
    assert_eq!(notes(&shown), "");

    let (_, nobody) = ask(&source, r"C:\Films\notes.txt", false);
    assert_eq!(nobody.title.plain(), "No app has this file open.");
    assert!(nobody.table.is_none() && nobody.again);
    assert!(notes(&nobody).contains("permissions of the file"));
}

#[test]
fn a_folder_counts_the_apps_and_names_the_files_from_there() {
    let source = after(30);
    let (video, sync) = (
        process(&source, "Lanternfish Video"),
        process(&source, "Harbor Sync"),
    );
    let folder = r"D:\Posters";
    let lockers = Lockers {
        found: vec![
            locker(sync, folder, true),
            locker(video, r"D:\Posters\films\harvest.mp4", true),
            locker(video, r"d:\posters\spring.mp4", false),
        ],
        folder: Some(folder.into()),
        complete: true,
    };
    let page = shown(&source, lockers.clone(), |_| {});
    assert_eq!(
        page.title.plain(),
        "2 apps are using something in this folder."
    );
    let rows = &page.table.as_ref().unwrap().rows;
    // The certain one first, and one row for a process with two files.
    let names: Vec<&str> = rows.iter().map(|row| row.name.text.as_str()).collect();
    assert_eq!(names, ["Lanternfish Video", "Harbor Sync"]);
    assert_eq!(
        cells(&rows[0])[..2],
        [r"films\harvest.mp4 and 1 more", "Certain"]
    );
    assert_eq!(
        rows[0].cells[0].tip.as_deref(),
        Some("films\\harvest.mp4\nspring.mp4")
    );
    assert_eq!(cells(&rows[1])[..2], ["The folder itself", "Likely"]);
    assert!(notes(&page).starts_with("Likely means"), "{}", notes(&page));

    // While more can come there is no "has", only how many so far.
    let looking = shown(&source, lockers, |search| search.id = Some(RequestId(1)));
    assert_eq!(
        looking.title.plain(),
        "Looking for apps that use this folder…"
    );
    assert_eq!(looking.table.as_ref().unwrap().count, "2 so far");
    assert!(looking.looking && !looking.again && looking.location.is_none());
    assert_eq!(notes(&looking), "This takes 3 seconds at most.");
}

#[test]
fn a_list_with_gaps_never_says_that_no_app_has_it_open() {
    let source = after(30);
    let gaps = |folder: Option<&str>| Lockers {
        folder: folder.map(Into::into),
        ..Lockers::default()
    };
    for folder in [None, Some(r"D:\Posters")] {
        let page = shown(&source, gaps(folder), |_| {});
        assert_eq!(page.title.plain(), "No app was found.");
        assert!(notes(&page).starts_with("The list may not be complete. Some processes"));
    }
    let stopped = Lockers {
        complete: true,
        ..gaps(Some(r"D:\Posters"))
    };
    let page = shown(&source, stopped, |search| search.stopped = true);
    assert_eq!(page.title.plain(), "No app was found.");
    assert!(notes(&page).contains("stopped"), "{}", notes(&page));
    // Nothing is said to be missing from a full answer.
    let full = Lockers {
        complete: true,
        ..gaps(Some(r"D:\Posters"))
    };
    let page = shown(&source, full, |_| {});
    assert_eq!(page.title.plain(), "No app is using this folder.");
}

#[test]
fn a_process_that_ended_leaves_the_list() {
    let source = after(30);
    let gone = ProcId {
        pid: 64_000,
        start: 5,
    };
    let video = process(&source, "Lanternfish Video");
    let lockers = Lockers {
        found: vec![
            locker(video, r"D:\harvest.mp4", false),
            locker(gone, r"D:\harvest.mp4", false),
        ],
        folder: None,
        complete: true,
    };
    // Right after the answer it may have just started: a dash with the reason, and no commands.
    let now = shown(&source, lockers.clone(), |_| {});
    assert_eq!(now.title.plain(), "2 apps have this file open.");
    let rows = &now.table.as_ref().unwrap().rows;
    let row = rows.iter().find(|row| row.key == Key::File(gone)).unwrap();
    assert!(row.name.missing && row.name.tip.is_some() && row.proc.is_none());
    // A later list of processes does not have it.
    let later = shown(&source, lockers, |search| {
        search.known = search.known.map(|at| Mono(at.0 - 1));
    });
    assert_eq!(later.title.plain(), "Lanternfish Video has this file open.");
}

#[test]
fn another_computer_is_named_before_anything_is_asked_of_it() {
    let source = after(5);
    let (_, shown) = ask(&source, r"\\files-01\shared\Harvest.pdf", false);
    assert_eq!(
        shown.title.plain(),
        "This path leads to another computer, files-01."
    );
    assert_eq!(shown.server.as_deref(), Some("files-01"));
    assert!(notes(&shown).contains("Windows signs in to files-01 with your name"));
    assert!(!shown.again && shown.location.is_none() && shown.table.is_none());
    // Agreed, the place is still not opened in Explorer.
    let (_, agreed) = ask(&source, r"\\files-01\shared\Harvest.pdf", true);
    assert!(agreed.server.is_none() && agreed.location.is_none());

    // What cannot be seen, turns the text around or opens a mark is drawn as "?".
    assert_eq!(plain_name("files-01"), "files-01");
    assert_eq!(plain_name("מחשב"), "מחשב");
    assert_eq!(
        plain_name("a\u{202e}b\u{200b}c\u{2066}d<b>\u{feff}\n"),
        "a?b?c?d?b???"
    );
}

#[test]
fn a_path_that_cannot_be_looked_at_says_why() {
    let texts = Texts::english();
    let source = after(5);
    let (_, wrong) = ask(&source, r"C:\what?.pdf", false);
    assert!(wrong.wrong && wrong.start);
    let (_, missing) = ask(&source, r"Q:\plan.pdf", false);
    assert_eq!(missing.title.plain(), "There is nothing at this path.");
    for (refused, says) in [
        (Refused::AccessDenied, "Windows does not let Tasklumen look"),
        (Refused::Failed(1117), "Tasklumen could not look at it."),
        (Refused::Ended, "Tasklumen could not look at it."),
    ] {
        let mut search = Search::new(r"C:\plan.pdf".to_owned(), false, RequestId(1));
        let answer = Answer {
            done: true,
            result: Err(refused),
        };
        search.take(answer, None);
        let shown = page(&Asked::new(What::Path(search)), None, &texts);
        assert!(shown.title.plain().starts_with(says));
        assert!(shown.again && !shown.looking);
    }
}

#[test]
fn a_port_names_its_app_and_the_state() {
    let source = after(30);
    let database = port(&source, 7432);
    assert_eq!(
        database.title.plain(),
        "Bluethistle Database 18 is using port 7432."
    );
    let table = database.table.as_ref().unwrap();
    assert_eq!(table.rows.len(), 1);
    let row = &table.rows[0];
    assert_eq!(cells(row)[0], "Waiting for connections");
    assert_eq!(cells(row)[1..4], ["TCP", "0.0.0.0:7432", MISSING]);
    assert!(
        row.cells[3]
            .tip
            .as_ref()
            .unwrap()
            .starts_with("There is no other side yet")
    );
    assert!(row.proc.is_some());

    let names = port(&source, 5353);
    let row = &names.table.as_ref().unwrap().rows[0];
    assert_eq!(cells(row)[..2], ["Open", "UDP"]);
    assert!(row.cells[3].tip.as_ref().unwrap().starts_with("UDP"));

    let nobody = port(&source, 5173);
    assert_eq!(nobody.title.plain(), "No app is using port 5173.");
    assert!(nobody.table.is_none() && !nobody.again);
}

#[test]
fn a_connection_inside_this_pc_shows_both_ends() {
    let source = after(30);
    let mut snapshot = (*source.latest().unwrap()).clone();
    let (video, sync) = (
        process(&source, "Lanternfish Video"),
        process(&source, "Harbor Sync"),
    );
    let here = |port: u16| SocketAddr::from(([127, 0, 0, 1], port));
    let row = |local, remote, state, owner: Option<ProcId>| PortRow {
        proto: Proto::Tcp,
        local: here(local),
        remote,
        state: Some(state),
        pid: owner.map_or(0, |id| id.pid),
        owner,
        services: Vec::new(),
    };
    let listen = row(5173, None, TcpState::Listen, Some(video));
    let served = row(5173, Some(here(58214)), TcpState::Established, Some(video));
    let guest = row(58214, Some(here(5173)), TcpState::Established, Some(sync));
    let other = row(58215, Some(here(443)), TcpState::Established, Some(sync));
    let left = row(5173, Some(here(58300)), TcpState::TimeWait, None);
    let at = snapshot.at;
    let show = |rows: Vec<PortRow>, snapshot: &mut Snapshot| {
        snapshot.ports = Some(tasklumen_core::model::Sec::new(at, rows));
        page(
            &Asked::new(What::Port(5173)),
            Some(&*snapshot),
            &Texts::english(),
        )
    };
    let all = vec![served, listen.clone(), guest, other, left.clone()];
    let shown = show(all, &mut snapshot);
    // Only the app that has the port is in the title, and what Windows keeps is no app.
    assert_eq!(shown.title.plain(), "Lanternfish Video is using port 5173.");
    let table = shown.table.unwrap();
    let rows: Vec<(&str, &str)> = table
        .rows
        .iter()
        .map(|row| (row.name.text.as_str(), row.cells[0].text.as_str()))
        .collect();
    assert_eq!(
        rows,
        [
            ("Lanternfish Video", "Waiting for connections"),
            ("Lanternfish Video", "Connected"),
            ("Harbor Sync", "Connected"),
        ]
    );
    let shown = show(vec![left], &mut snapshot);
    assert_eq!(shown.title.plain(), "No app is using port 5173.");
    assert!(notes(&shown).contains("reserved"), "{}", notes(&shown));
    let two = PortRow {
        owner: Some(sync),
        pid: sync.pid,
        ..listen.clone()
    };
    let shown = show(vec![listen, two], &mut snapshot);
    assert_eq!(shown.title.plain(), "2 apps are using port 5173.");

    snapshot.ports = None;
    let waiting = page(
        &Asked::new(What::Port(5173)),
        Some(&snapshot),
        &Texts::english(),
    );
    assert_eq!(
        waiting.title.plain(),
        "Looking for the app that uses port 5173…"
    );
}

#[test]
fn the_first_row_is_selected_once_and_the_selection_never_moves_by_itself() {
    let source = after(30);
    let (video, sync) = (
        process(&source, "Lanternfish Video"),
        process(&source, "Harbor Sync"),
    );
    let lockers = |ids: &[ProcId]| Lockers {
        found: ids
            .iter()
            .map(|id| locker(*id, r"D:\harvest.mp4", false))
            .collect(),
        folder: None,
        complete: true,
    };
    let mut asked = Asked::new(What::Nothing);
    asked.settle(&shown(&source, lockers(&[]), |_| {}));
    assert_eq!(asked.selected, None);
    asked.settle(&shown(&source, lockers(&[video]), |search| {
        search.id = Some(RequestId(1));
    }));
    assert_eq!(asked.selected, None, "more can come");
    asked.settle(&shown(&source, lockers(&[video]), |_| {}));
    assert_eq!(asked.selected, Some(Key::File(video)));
    asked.settle(&shown(&source, lockers(&[sync]), |_| {}));
    assert_eq!(asked.selected, Some(Key::File(video)));
}

#[test]
fn a_narrow_window_keeps_the_columns_that_answer() {
    let file = |width| Column::fit(&Column::FILE, width);
    let port = |width| Column::fit(&Column::PORT, width);
    assert_eq!(file(848.), Column::FILE);
    assert_eq!(port(848.), Column::PORT);
    // The smallest window.
    assert_eq!(file(448.), [Column::Sure, Column::Pid]);
    assert_eq!(port(448.), [Column::State]);
    assert_eq!(port(560.), [Column::State, Column::Here]);
}

#[test]
fn a_host_with_several_services_is_named_after_the_one_that_is_meant() {
    let texts = Texts::english();
    let source = after(30);
    let mut snapshot = (*source.latest().unwrap()).clone();
    let host = snapshot
        .apps
        .data
        .value()
        .and_then(|apps| {
            apps.iter()
                .find(|group| matches!(group.title, Title::SharedHost(_)))
        })
        .map(|group| (group.lead, texts.title(&group.title)));
    let (proc, host) = host.expect("the simulated PC has such a host");
    let names: Vec<(Arc<str>, String)> = snapshot
        .services
        .data
        .value()
        .unwrap()
        .iter()
        .filter(|service| service.proc == Some(proc))
        .map(|service| (service.name.clone(), service.display_name.to_string()))
        .collect();
    let waits = |service: &Arc<str>, at: u8| PortRow {
        proto: Proto::Tcp,
        local: SocketAddr::from(([127, 0, 0, at], 135)),
        remote: None,
        state: Some(TcpState::Listen),
        pid: proc.pid,
        owner: Some(proc),
        services: vec![service.clone()],
    };
    let at = snapshot.at;
    let mut show = |rows: Vec<PortRow>| {
        snapshot.ports = Some(tasklumen_core::model::Sec::new(at, rows));
        page(&Asked::new(What::Port(135)), Some(&snapshot), &texts)
    };
    let one = show(vec![waits(&names[0].0, 1), waits(&names[0].0, 2)]);
    assert!(
        one.title.plain().contains(&names[0].1),
        "{}",
        one.title.plain()
    );
    let row = &one.table.as_ref().unwrap().rows[0];
    assert!(row.name.text.contains(&names[0].1));
    assert_eq!(row.detail.as_deref(), Some(host.as_str()));
    // Two of them on the same port are the host.
    let two = show(vec![waits(&names[0].0, 1), waits(&names[1].0, 2)]);
    assert_eq!(two.title.plain(), format!("{host} is using port 135."));
}

/// So many connections to this port, each with its other end on this PC, all of one app, and as many
/// that have nothing to do with it.
fn many(owner: ProcId, connections: u16) -> Vec<PortRow> {
    let end = |port: u16, address: u8| SocketAddr::from(([127, 0, 0, address], port));
    let row = |local, remote| PortRow {
        proto: Proto::Tcp,
        local,
        remote: Some(remote),
        state: Some(TcpState::Established),
        pid: owner.pid,
        owner: Some(owner),
        services: Vec::new(),
    };
    (0..connections)
        .flat_map(|at| {
            let (far, own) = (end(10_000 + at, 2), end(5173, 1));
            [row(own, far), row(far, own), row(far, end(443, 3))]
        })
        .collect()
}

#[test]
fn thousands_of_connections_show_a_part_and_say_how_many_more_there_are() {
    let source = after(30);
    let video = process(&source, "Lanternfish Video");
    let mut snapshot = (*source.latest().unwrap()).clone();
    snapshot.ports = Some(tasklumen_core::model::Sec::new(
        snapshot.at,
        many(video, 2000),
    ));
    let mut asked = Asked::new(What::Port(5173));
    let shown = page(&asked, Some(&snapshot), &Texts::english());
    assert_eq!(shown.title.plain(), "Lanternfish Video is using port 5173.");
    let table = shown.table.as_ref().unwrap();
    // The head counts all of them: 2,000 connections and their other ends.
    assert!(table.count.contains("4,000") || table.count.contains("4000"));
    assert!(table.rows.len() <= 500, "{} rows", table.rows.len());
    let more = 4000 - table.rows.len();
    let said: String = notes(&shown).chars().filter(|it| *it != ',').collect();
    assert!(said.contains(&more.to_string()), "{said}");

    // The selected row is there, also if it is one of the others.
    let last = &many(video, 2000)[1999 * 3 + 1];
    let key = Key::Port(last.proto, last.local, last.remote, last.pid);
    asked.selected = Some(key);
    let shown = page(&asked, Some(&snapshot), &Texts::english());
    assert_eq!(shown.chosen(), Some(video));
}

#[test]
fn a_connection_belongs_to_a_port_only_if_both_ends_say_so() {
    let source = after(30);
    let (video, sync) = (
        process(&source, "Lanternfish Video"),
        process(&source, "Harbor Sync"),
    );
    let mut snapshot = (*source.latest().unwrap()).clone();
    let mut rows = many(video, 2);
    // The same place on this PC, connected to somebody else, and a socket that is open to nobody.
    let far = rows[1].local;
    rows.push(PortRow {
        remote: Some(SocketAddr::from(([10, 0, 0, 1], 5173))),
        owner: Some(sync),
        pid: sync.pid,
        ..rows[1].clone()
    });
    rows.push(PortRow {
        proto: Proto::Udp,
        remote: None,
        state: None,
        owner: Some(sync),
        pid: sync.pid,
        ..rows[1].clone()
    });
    snapshot.ports = Some(tasklumen_core::model::Sec::new(snapshot.at, rows));
    let asked = Asked::new(What::Port(5173));
    let shown = page(&asked, Some(&snapshot), &Texts::english());
    let table = shown.table.unwrap();
    assert_eq!(table.rows.len(), 4, "two connections with two ends each");
    assert!(table.rows.iter().all(|row| row.proc == Some(video)));
    let of_far = table
        .rows
        .iter()
        .filter(|row| matches!(row.key, Key::Port(_, local, _, _) if local == far));
    assert_eq!(of_far.count(), 1);
}

#[test]
fn files_that_differ_only_in_the_middle_are_told_apart() {
    let source = after(30);
    let video = process(&source, "Lanternfish Video");
    let inside = |what: &str| format!("{}{what}{}.mp4", "a".repeat(60), "b".repeat(60));
    let (one, two) = (inside("-one-"), inside("-two-"));
    let uses = |names: &[&str], folder: Option<&str>| {
        let found = names
            .iter()
            .map(|name| locker(video, &format!(r"D:\Posters\{name}"), false))
            .collect();
        let lockers = Lockers {
            found,
            folder: folder.map(Into::into),
            complete: true,
        };
        let table = shown(&source, lockers, |_| {}).table.unwrap();
        assert_eq!(table.rows.len(), 1);
        table.rows[0].cells[0].clone()
    };
    // What is copied is the text of the cell.
    for folder in [None, Some(r"D:\Posters")] {
        let cell = uses(&[&one], folder);
        assert_eq!(cell.text, one);
        assert_eq!(cell.tip.unwrap(), format!(r"D:\Posters\{one}"));
    }
    let cell = uses(&[&one, &two], Some(r"D:\Posters"));
    assert_eq!(cell.text, format!("{one} and 1 more"));
    assert_eq!(cell.tip.unwrap(), format!("{one}\n{two}"));
    let cell = uses(&["\u{200B}"], Some(r"D:\Posters"));
    assert_eq!(cell.text, "(name without visible characters)");
}

#[test]
fn a_program_with_few_connections_stays_in_a_long_list() {
    let source = after(30);
    let (video, sync, browser) = (
        process(&source, "Lanternfish Video"),
        process(&source, "Harbor Sync"),
        process(&source, "Northwind Browser"),
    );
    let mut snapshot = (*source.latest().unwrap()).clone();
    let mut rows = many(video, 2000);
    let of = |owner: ProcId, row: &PortRow| PortRow {
        pid: owner.pid,
        owner: Some(owner),
        ..row.clone()
    };
    // At the end of all: another program that uses the port, and one that is connected to it twice.
    let last = many(video, 2003);
    let last = &last[2000 * 3..];
    rows.extend([
        of(browser, &last[0]),
        of(video, &last[1]),
        of(video, &last[3]),
        of(sync, &last[4]),
        of(video, &last[6]),
        of(sync, &last[7]),
    ]);
    snapshot.ports = Some(tasklumen_core::model::Sec::new(snapshot.at, rows));
    let asked = Asked::new(What::Port(5173));
    let shown = page(&asked, Some(&snapshot), &Texts::english());
    let table = shown.table.as_ref().unwrap();
    let count = |proc| {
        table
            .rows
            .iter()
            .filter(|row| row.proc == Some(proc))
            .count()
    };
    assert_eq!((count(browser), count(sync)), (1, 1));
    assert_eq!(count(video), 500);
    let more = 4006 - table.rows.len();
    let said: String = notes(&shown).chars().filter(|it| *it != ',').collect();
    assert!(said.contains(&more.to_string()), "{said}");
}

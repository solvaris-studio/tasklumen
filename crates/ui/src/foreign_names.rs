//! Names that somebody else chose: of a program, a window, a service, a device or a user. On no page
//! does anything in them hide, turn the text around or begin a line of its own, and none is so long
//! that it pushes away what stands beside it.

use crate::{admin, app_history, copy, details, find, look_back, now, palette, performance};
use crate::{processes, services, settings, startup_apps, users};
use std::sync::Arc;
use tasklumen_core::history::{AppHistory, AppTotal, Bucket, LookBack, NotRecorded, StoredVerdict};
use tasklumen_core::model::{
    Answer, AppGroup, AppKey, AppKind, AppTable, Consumer, Demand, Found, Impact, Locker, Lockers,
    Mono, Page, PerfView, PortRow, ProbeSource, ProcId, ProcList, ProcSlow, ProcSnapshot, Proto,
    RequestId, RowRef, Sec, Sig, Snapshot, StartupItem, StartupSource, Statics, Surface, TcpState,
    Title, Why,
};
use tasklumen_core::rules::{Args, RuleId, VariantId};
use tasklumen_core::sim::{SimProbe, Story};
use tasklumen_i18n::Texts;

/// What a name can hold so that it hides, passes for another one or begins a line.
const TRICKS: &str = "\u{202E}gpj.\u{200B}Sync\r\n\u{2028}\u{E0041}\u{2066}End\u{7}\u{1B}[2J";

/// Far more than is shown of a name, with a word in the part that is left out.
fn tail(word: &str) -> String {
    let long = "W".repeat(150);
    format!("{long}{word}{long}")
}

pub(crate) fn tricky(name: &str) -> Arc<str> {
    format!("{name}{TRICKS}{}", tail("Mid\u{200B}dle")).into()
}

/// A PC on which every name is a trick.
fn snapshot() -> Snapshot {
    let source = SimProbe::new(Story::CpuHog, 7, 1_766_000_000);
    let demand = Demand {
        surface: Surface::Visible,
        page: Page::Users,
        ..Demand::none()
    };
    source.set_demand(Consumer::Window, demand);
    let begins = source.begins().0;
    for second in 0..=80 {
        source.pump(Mono(begins + second * 1000));
    }
    renamed(&source.latest().expect("it measured"))
}

/// The same PC with a trick in every name that is not ours.
pub(crate) fn renamed(snapshot: &Snapshot) -> Snapshot {
    let mut snapshot = snapshot.clone();
    let (Some(apps), Some(procs)) = (snapshot.apps.get(), snapshot.procs.get()) else {
        return snapshot;
    };
    let (mut groups, procs) = (apps.to_vec(), procs.clone());
    for group in &mut groups {
        if let Title::Name(name) | Title::ServiceHost(name) = &mut group.title {
            *name = tricky(name);
        }
        group.publisher = group.publisher.as_deref().map(tricky);
    }
    snapshot.apps = Sec::new(snapshot.apps.at, AppTable::from(groups));

    let mut list = ProcList::from(procs);
    for row in &mut list.rows {
        row.name = tricky(&row.name);
        let mut slow = ProcSlow::missing(snapshot.procs.at, Why::AccessDenied);
        slow.user = Sig::Value(tricky("Mika"));
        row.slow = Some(Arc::new(slow));
    }
    snapshot.procs = Sec::new(snapshot.procs.at, ProcSnapshot::from(list));

    // Only some pages have these read.
    if let Some(mut services) = snapshot.services.get().cloned() {
        for service in &mut services {
            service.display_name = tricky(&service.display_name);
            service.description = Sig::Value(format!("Prints.{TRICKS}").into());
        }
        snapshot.services = Sec::new(snapshot.services.at, services);
    }
    if let Some(mut sessions) = snapshot.sessions.get().cloned() {
        for session in &mut sessions {
            session.user = Sig::Value(tricky("Mika"));
        }
        snapshot.sessions = Sec::new(snapshot.sessions.at, sessions);
    }
    snapshot
}

fn hides(letter: char) -> bool {
    letter.is_control()
        || matches!(letter,
            '\u{200B}' | '\u{200E}' | '\u{200F}' | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}' | '\u{E0000}'..='\u{E0FFF}')
}

/// Every one of these texts can stand on a page. A name is at most 64 characters long, and beside it
/// there are words of ours.
#[track_caller]
pub(crate) fn all_fit<'a>(texts: impl IntoIterator<Item = &'a str>) {
    let mut seen = 0;
    for text in texts {
        assert!(!text.chars().any(hides), "{text:?}");
        assert!(!text.contains(&"W".repeat(65)), "too long: {text:?}");
        seen += 1;
    }
    assert!(seen > 0, "nothing was looked at");
}

/// Nothing hides in it and it is one line, but nothing is left out: a program reads it.
#[track_caller]
fn is_whole(text: &str) {
    assert!(!text.chars().any(hides), "{text:?}");
    assert!(text.contains(&tail("Middle")), "{text:?}");
}

/// A process of an app that has several and that is no part of Windows.
fn some_process(snapshot: &Snapshot) -> (ProcId, &AppGroup) {
    let apps = snapshot.apps.get().expect("the apps");
    let mut apps = apps.iter();
    let group = apps.find(|group| group.kind == AppKind::App && group.members.len() > 1);
    let group = group.expect("an app with processes");
    (group.lead, group)
}

#[test]
fn the_page_processes_and_its_menu() {
    let (snapshot, texts) = (snapshot(), Texts::english());
    let (id, group) = some_process(&snapshot);
    for selected in [RowRef::Process(id), RowRef::App(group.id)] {
        let view = processes::View {
            selected: Some(selected),
            open: [group.id].into(),
            ..processes::View::default()
        };
        let table = processes::table(Some(&snapshot), &view, &texts).unwrap();
        all_fit([table.title.as_str()]);
        all_fit(table.rows.iter().map(|row| row.name.as_str()));
        let offer = processes::offer(Some(&snapshot), selected, None, &texts).unwrap();
        all_fit([offer.target.name.as_str()]);
        // The tab between the name and the PID is ours.
        let copied: Vec<&str> = offer.copy.split('\t').collect();
        assert_eq!(copied.len(), 2, "{copied:?}");
        all_fit(copied);
    }
    // What stands in the row is found, also where something was taken out of the name.
    let view = processes::View {
        filter: "gpj.Sync".to_owned(),
        ..processes::View::default()
    };
    let table = processes::table(Some(&snapshot), &view, &texts).unwrap();
    let row = table
        .rows
        .iter()
        .find(|row| row.id.is_some())
        .expect("a hit");
    let found = row.found.clone().expect("the letters");
    assert_eq!(&row.name[found], "gpj.Sync");
    // So is what stands in the part that is not shown, and then no letters are marked.
    let everything = processes::View::default();
    let everything = processes::table(Some(&snapshot), &everything, &texts).unwrap();
    let apps = |table: &processes::Table| table.rows.iter().filter(|row| row.id.is_some()).count();
    let view = processes::View {
        filter: "middle".to_owned(),
        ..processes::View::default()
    };
    let table = processes::table(Some(&snapshot), &view, &texts).unwrap();
    assert!(apps(&table) > 0);
    assert_eq!(apps(&table), apps(&everything));
    assert!(table.rows.iter().all(|row| row.found.is_none()));
}

/// Only the name of one of its processes has the word.
#[test]
fn an_app_is_found_by_the_middle_of_the_name_of_a_process() {
    let (mut snapshot, texts) = (snapshot(), Texts::english());
    let (id, group) = some_process(&snapshot);
    let group = group.id;
    let mut list = ProcList::from(snapshot.procs.get().unwrap().clone());
    for row in &mut list.rows {
        if row.id == id {
            row.name = tail("Needle").into();
        }
    }
    snapshot.procs = Sec::new(snapshot.procs.at, ProcSnapshot::from(list));
    let view = processes::View {
        filter: "needle".to_owned(),
        ..processes::View::default()
    };
    let table = processes::table(Some(&snapshot), &view, &texts).unwrap();
    let found: Vec<RowRef> = table.rows.iter().filter_map(|row| row.id).collect();
    assert_eq!(found, [RowRef::App(group)]);
    let view = details::View::default();
    let table = details::table(Some(&snapshot), &view, "needle", &texts).unwrap();
    assert_eq!(table.rows.len(), 1);
}

#[test]
fn the_pages_details_and_services_and_users() {
    let (snapshot, texts) = (snapshot(), Texts::english());
    let (id, _) = some_process(&snapshot);
    let view = details::View {
        selected: Some(id),
        ..details::View::default()
    };
    let table = details::table(Some(&snapshot), &view, "", &texts).unwrap();
    all_fit([table.title.as_str()]);
    all_fit(table.rows.iter().map(|row| row.name.as_str()));
    let cells = table.rows.iter().flat_map(|row| &row.cells);
    all_fit(cells.map(|cell| cell.text.as_str()));
    let found = details::table(Some(&snapshot), &view, "gpj.Sync", &texts).unwrap();
    assert_eq!(found.rows.len(), table.rows.len());
    let found = details::table(Some(&snapshot), &view, "Middle", &texts).unwrap();
    assert_eq!(found.rows.len(), table.rows.len());
    // The search field counts the same rows.
    let all = table.rows.len();
    let hits = details::hits(Some(&snapshot), "Middle", &texts);
    assert_eq!(hits, Some(format!("{all} of {all}")));

    let key = snapshot.services.get().unwrap()[0].name.clone();
    let services::List::Rows { title, rows, .. } =
        services::list(Some(&snapshot), Some(&key), &texts)
    else {
        panic!("the services");
    };
    all_fit([title.as_str()]);
    all_fit(
        rows.iter()
            .flat_map(|row| [row.name.as_str(), &row.what.text]),
    );

    let table = users::table(Some(&snapshot), &users::View::default(), 0, &texts).unwrap();
    all_fit([table.title.as_str()]);
    all_fit(table.lines.iter().map(|line| line.name.as_str()));
}

#[test]
fn the_page_startup_apps() {
    let texts = Texts::english();
    let mut asked = startup_apps::Asked {
        id: Some(RequestId(1)),
        ..startup_apps::Asked::default()
    };
    asked.take(Answer {
        done: true,
        result: Ok(Found::Startup(vec![StartupItem {
            name: tricky("Harbor Sync"),
            entry: tricky("Harbor Sync"),
            publisher: Sig::Value(tricky("Harbor Labs")),
            command: "C:\\sync.exe".into(),
            source: StartupSource::UserRun,
            enabled: Sig::Value(true),
            disabled_at: None,
            running: None,
            needs_admin: false,
            impact: Sig::Value(Impact::High),
        }])),
    });
    let startup_apps::Page::Table { groups, .. } = startup_apps::page(&asked, &texts) else {
        panic!("a table");
    };
    let rows = groups.iter().flat_map(|group| &group.rows);
    all_fit(rows.flat_map(|row| [row.name.as_str(), &row.publisher.text]));
}

#[test]
fn the_palette_finds_and_shows_the_same_words() {
    let (snapshot, texts) = (snapshot(), Texts::english());
    let mut open = palette::Open::default();
    open.typed("gpj.Sync", Some(&snapshot), &texts);
    let state = palette::State::default();
    let list = palette::entries(&open, Some(&snapshot), &[], state, &texts);
    all_fit(list.iter().map(|entry| entry.words.as_str()));
    for kind in [
        palette::Kind::App,
        palette::Kind::End,
        palette::Kind::Service,
    ] {
        assert!(list.iter().any(|entry| entry.kind == kind), "{kind:?}");
    }
    for entry in &list {
        let typed = entry.typed.clone().expect("the letters");
        assert_eq!(&entry.words[typed], "gpj.Sync");
    }
    let Some(service) = list
        .iter()
        .find(|entry| entry.kind == palette::Kind::Service)
    else {
        panic!("a service");
    };
    let open = palette::Open::default();
    let last = [service.does.clone()];
    let list = palette::entries(&open, Some(&snapshot), &last, state, &texts);
    all_fit(list.iter().map(|entry| entry.words.as_str()));
}

#[test]
fn the_palette_finds_what_is_left_out_of_a_name() {
    let (snapshot, texts) = (snapshot(), Texts::english());
    let mut open = palette::Open::default();
    open.typed("middle", Some(&snapshot), &texts);
    let state = palette::State::default();
    let list = palette::entries(&open, Some(&snapshot), &[], state, &texts);
    all_fit(list.iter().map(|entry| entry.words.as_str()));
    for kind in [
        palette::Kind::App,
        palette::Kind::End,
        palette::Kind::Service,
    ] {
        assert!(list.iter().any(|entry| entry.kind == kind), "{kind:?}");
    }
    // The letters are not there to be marked.
    assert!(list.iter().all(|entry| entry.typed.is_none()));
}

#[test]
fn the_devices_of_performance() {
    let texts = Texts::english();
    let source = SimProbe::new(Story::CpuHog, 7, 1_766_000_000);
    source.pump(source.begins());
    let snapshot = snapshot();
    let mut statics: Statics = (*source.statics()).clone();
    for nic in &mut statics.nics {
        nic.name = tricky("Wi-Fi");
        nic.description = tricky("Adapter");
    }
    for gpu in &mut statics.gpus {
        gpu.name = Sig::Value(tricky("Graphics"));
    }
    for disk in &mut statics.disks {
        disk.bus = Sig::Value(tricky("NVMe"));
    }
    let entries = performance::entries(Some(&snapshot), &statics, &texts);
    all_fit(entries.iter().map(|entry| entry.name.as_str()));
    let kinds = |is: fn(&PerfView) -> bool| entries.iter().any(|entry| is(&entry.view));
    assert!(kinds(|view| matches!(view, PerfView::Nic(_))));
    assert!(kinds(|view| matches!(view, PerfView::Gpu(_))));
    for entry in &entries {
        let head = performance::head(entry.view, Some(&snapshot), &statics, &texts).plain();
        all_fit([head.as_str()]);
        let facts = performance::facts(entry.view, Some(&snapshot), &statics, &texts);
        all_fit(facts.iter().map(|fact| fact.value.as_str()));
        if let Ok(busy) = performance::busiest(entry.view, Some(&snapshot), &texts, 5) {
            all_fit(busy.iter().map(|app| app.name.as_str()).chain([""]));
        }
    }
}

#[test]
fn the_questions_and_answers_about_a_service() {
    let texts = Texts::english();
    let ask = admin::Ask::Service {
        key: "Spooler".into(),
        name: tricky("Print Spooler").to_string(),
        op: admin::ServiceOp::Stop,
    };
    let target = |name: &str| admin::Target {
        name: tricky(name).to_string(),
        check: admin::Check::Ok,
    };
    let plan = admin::Work::Plan {
        ask: ask.clone(),
        targets: vec![target("Fax"), target("Print Spooler")],
    };
    let question = admin::question(&plan, &texts).unwrap();
    all_fit([question.title.as_str(), &question.text]);
    let who = tricky("Fax").to_string();
    let refused = admin::Failure::Refused {
        name: who.clone(),
        why: admin::Refusal::Critical,
    };
    let done = |outcome| admin::Work::Done {
        ask: ask.clone(),
        results: vec![(who.clone(), outcome)],
    };
    let failed = admin::Work::Failed {
        ask: ask.clone(),
        why: refused,
    };
    for work in [
        admin::Work::Acting(ask.clone()),
        done(admin::Outcome::Done),
        done(admin::Outcome::TimedOut),
        failed,
    ] {
        let state = admin::Admin {
            work,
            ..admin::Admin::default()
        };
        let line = admin::note(&state, admin::Kind::Service, &texts).unwrap();
        all_fit([line.as_str()]);
    }
}

fn total(name: &str) -> AppTotal {
    AppTotal {
        key: AppKey::of_program(None, &tricky("sync.exe")),
        name: tricky(name),
        kind: AppKind::App,
        publisher: Some(tricky("Harbor Labs")),
        cov_s: 60,
        cpu_ms: 60_000,
        io: 0,
        net: None,
    }
}

fn verdict() -> StoredVerdict {
    StoredVerdict {
        t_start: 1_765_999_000,
        t_end: Some(1_765_999_180),
        rule: Some(RuleId::R02),
        variant: VariantId::CpuNamed,
        app: Some((AppKey::of_program(None, "sync.exe"), tricky("Harbor Sync"))),
        args: Args::default(),
        score: 1.,
        user: None,
    }
}

#[test]
fn what_is_kept_of_the_past_and_its_copy() {
    let (snapshot, texts) = (snapshot(), Texts::english());
    let history = AppHistory {
        apps: vec![total("Harbor Sync")],
        since: None,
    };
    let asked = app_history::Asked {
        answer: Some(history.clone()),
        ..app_history::Asked::default()
    };
    let page = app_history::page(&asked, true, 0, &texts);
    all_fit(page.rows.iter().map(|row| row.name.as_str()));

    let left = NotRecorded {
        key: AppKey::of_program(None, "sync.exe"),
        name: tricky("Harbor Sync").to_string(),
    };
    let state = tasklumen_core::history::HistoryState::default();
    let question = settings::question(settings::Ask::LeaveOut(left), &state, &texts);
    all_fit([question.title.as_str()]);

    let past = LookBack {
        verdicts: vec![verdict()],
        ..LookBack::default()
    };
    let time = look_back::RANGES[0].time(snapshot.unix_s, 0);
    let asked = look_back::Asked {
        range: 0,
        answer: Some((time, past.clone())),
        chosen: Some(verdict().t_start),
        ..look_back::Asked::default()
    };
    let page = look_back::page(&asked, true, 30, 0, &snapshot, &texts);
    let said = page.said.expect("what was said");
    all_fit([said.sentence.plain().as_str()]);
    let (look_back::AppNow::Runs(app, _) | look_back::AppNow::Gone(app)) = said.app.unwrap();
    all_fit([app.as_str()]);
    all_fit(page.rows.iter().filter_map(|row| match row {
        look_back::Row::Finding { title, .. } => Some(title.as_str()),
        _ => None,
    }));

    // The copy is for a program or a spreadsheet: names are whole there.
    let minute = Bucket {
        t: verdict().t_start,
        cov_s: 60,
        values: Vec::new(),
    };
    let past = LookBack {
        step_s: 60,
        buckets: vec![minute],
        ..past
    };
    let key = history.apps[0].key.clone();
    let kept = copy::Kept {
        parts: vec![past],
        days: vec![(1_765_929_600, history)],
    };
    let saved = copy::program(&kept, 1_766_000_000, 0, &texts);
    let saved: serde_json::Value = serde_json::from_str(&saved).unwrap();
    let finding = &saved["findings"][0];
    for part in ["app", "title", "said"] {
        is_whole(finding[part].as_str().unwrap());
    }
    let app = &saved["days"][0]["apps"][0];
    for part in ["name", "publisher"] {
        is_whole(app[part].as_str().unwrap());
    }
    // The key of the app is as it was, with everything that hides in it.
    assert_eq!(app["key"], serde_json::to_value(&key).unwrap());
    assert!(app["key"].as_str().unwrap().chars().any(hides));
    let table = copy::table(&kept, 0, &texts);
    is_whole(table.lines().nth(1).expect("a row"));
}

#[test]
fn the_page_find() {
    let (mut snapshot, texts) = (snapshot(), Texts::english());
    let (id, _) = some_process(&snapshot);
    let service = snapshot.services.get().unwrap()[0].name.clone();
    let row = |owner: Option<ProcId>| PortRow {
        proto: Proto::Tcp,
        local: ([127, 0, 0, 1], 5173).into(),
        remote: None,
        state: Some(TcpState::Listen),
        pid: owner.map_or(9, |id| id.pid),
        owner,
        services: vec![service.clone()],
    };
    snapshot.ports = Some(Sec::new(snapshot.at, vec![row(Some(id)), row(None)]));
    let asked = find::Asked::new(find::What::Port(5173));
    let of_port = find::page(&asked, Some(&snapshot), &texts);

    let mut search = find::Search::new(r"D:\Posters".to_owned(), false, RequestId(1));
    let locker = Locker {
        proc: id,
        file: format!(r"D:\Posters\harvest{TRICKS}.mp4").into(),
        service: Some(tricky("Fax")),
        likely: false,
    };
    let answer = Answer {
        done: true,
        result: Ok(Found::Lockers(Lockers {
            found: vec![locker],
            folder: Some(r"D:\Posters".into()),
            complete: true,
        })),
    };
    search.take(answer, Some(&snapshot));
    let asked = find::Asked::new(find::What::Path(search));
    let of_file = find::page(&asked, Some(&snapshot), &texts);
    for shown in [of_port, of_file] {
        all_fit([shown.title.plain().as_str()]);
        for row in shown.table.expect("rows").rows {
            all_fit([row.name.text.as_str(), row.detail.as_deref().unwrap_or("")]);
            all_fit(row.cells.iter().map(|cell| cell.text.as_str()));
            let tips = row.cells.iter().filter_map(|cell| cell.tip.as_deref());
            all_fit(tips.chain([""]));
        }
    }
}

#[test]
fn a_name_of_which_nothing_is_left_says_so() {
    let texts = Texts::english();
    let mut empty = snapshot();
    let procs = empty.procs.get().unwrap();
    let mut list = ProcList::from(procs.clone());
    for row in &mut list.rows {
        row.name = "\u{200B}\u{202E} ".into();
    }
    empty.procs = Sec::new(empty.procs.at, ProcSnapshot::from(list));
    let table = details::table(Some(&empty), &details::View::default(), "", &texts).unwrap();
    for row in &table.rows {
        assert_eq!(row.name, "(name without visible characters)");
    }
    let _ = now::sentence(Some(&empty), &texts);
}

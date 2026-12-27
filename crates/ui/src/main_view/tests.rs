use super::{MainView, Started, sentence_of};
use gpui_kit::{
    Entity, Focusable as _, TestAppContext, VisualTestContext,
    component::{ActiveTheme as _, Theme, ThemeMode},
    test::TestWindowExt as _,
};
use std::{cell::RefCell, rc::Rc, sync::Arc};
use tasklumen_core::history::{Deletion, Erasing, MemStore, NoFile};
use tasklumen_core::model::{Mono, PerfView, ProbeSource, RowRef, Speed};
use tasklumen_core::sim::{Scenario, SimProbe, Story, scenarios};
use tasklumen_i18n::Texts;

fn sim(story: Story) -> Arc<SimProbe> {
    Arc::new(SimProbe::new(story, 7, 1_766_000_000))
}

/// What the view has reported, in this order.
type Reports = Rc<RefCell<Vec<String>>>;

fn open(
    source: Arc<SimProbe>,
    cx: &mut TestAppContext,
) -> (Entity<MainView>, &mut VisualTestContext, Reports) {
    open_with(source, Arc::new(NoFile::default()), cx)
}

fn open_with(
    source: Arc<SimProbe>,
    history: Arc<NoFile>,
    cx: &mut TestAppContext,
) -> (Entity<MainView>, &mut VisualTestContext, Reports) {
    open_all(source, history, Arc::new(crate::NoAdmin), cx)
}

fn open_all(
    source: Arc<SimProbe>,
    history: Arc<NoFile>,
    admin: Arc<dyn crate::AdminControl>,
    cx: &mut TestAppContext,
) -> (Entity<MainView>, &mut VisualTestContext, Reports) {
    let replacement = Arc::new(crate::NoReplacement);
    open_parts(
        source,
        history,
        admin,
        replacement,
        Arc::new(crate::NoUpdates),
        cx,
    )
}

fn open_parts(
    source: Arc<SimProbe>,
    history: Arc<NoFile>,
    admin: Arc<dyn crate::AdminControl>,
    replacement: Arc<dyn crate::ReplacementControl>,
    updates: Arc<dyn crate::UpdatesControl>,
    cx: &mut TestAppContext,
) -> (Entity<MainView>, &mut VisualTestContext, Reports) {
    let texts = Arc::new(Texts::english());
    open_in(texts, source, history, admin, replacement, updates, cx)
}

/// The same, with the texts of a language.
fn open_in(
    texts: Arc<Texts>,
    source: Arc<SimProbe>,
    history: Arc<NoFile>,
    admin: Arc<dyn crate::AdminControl>,
    replacement: Arc<dyn crate::ReplacementControl>,
    updates: Arc<dyn crate::UpdatesControl>,
    cx: &mut TestAppContext,
) -> (Entity<MainView>, &mut VisualTestContext, Reports) {
    let reports = Reports::default();
    let started = started(&reports, admin, replacement, updates);
    let (view, cx) = cx.add_window_view(|window, cx| {
        MainView::new(source.clone(), source, history, texts, started, window, cx)
    });
    (view, cx, reports)
}

fn started(
    reports: &Reports,
    admin: Arc<dyn crate::AdminControl>,
    replacement: Arc<dyn crate::ReplacementControl>,
    updates: Arc<dyn crate::UpdatesControl>,
) -> Started {
    let (first, settled) = (reports.clone(), reports.clone());
    Started {
        first_frame: Box::new(move || first.borrow_mut().push("first frame".into())),
        settled: Box::new(move |gate| settled.borrow_mut().push(format!("{gate:?}"))),
        page: crate::Page::Now,
        utc_offset: || 0,
        save_file,
        tray: Arc::new(crate::NoTray::default()),
        speed: Arc::new(crate::NoSpeed::default()),
        assistants: Arc::new(crate::NoAssistants::default()),
        admin,
        replacement,
        updates,
        crash_reports: Arc::new(crate::NoCrashReports::default()),
    }
}

/// What the view wrote: no test writes to the disk.
static SAVED: std::sync::Mutex<Vec<(std::path::PathBuf, String)>> =
    std::sync::Mutex::new(Vec::new());

/// What was written to one file, in order. The tests run beside each other and share the list, so
/// each looks only at files of its own.
fn saved(file: &std::path::Path) -> Vec<String> {
    let saved = SAVED.lock().unwrap();
    let to_it = saved.iter().filter(|(path, _)| path == file);
    to_it.map(|(_, text)| text.clone()).collect()
}

fn save_file(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    let text = String::from_utf8_lossy(bytes).into_owned();
    SAVED.lock().unwrap().push((path.to_owned(), text));
    Ok(())
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        window.render_frame(cx);
        // A test window has no screen that asks for the next frame.
        window.simulate_next_frame(cx);
    });
    cx.run_until_parked();
}

/// Every scenario at its end, with its name. Each takes minutes of simulated time, so they run next
/// to each other.
fn every_scenario() -> Vec<(&'static str, Arc<SimProbe>)> {
    let played = std::thread::scope(|scope| {
        let play = |scenario: Scenario| {
            move || {
                let (name, length) = (scenario.name(), scenario.length_s());
                let source = Arc::new(SimProbe::play(scenario, 7, 1_766_000_000));
                run_until(&source, length);
                (name, source)
            }
        };
        let threads = scenarios().into_iter().map(|one| scope.spawn(play(one)));
        let threads: Vec<_> = threads.collect();
        let played = threads.into_iter().map(|thread| thread.join().unwrap());
        played.collect::<Vec<_>>()
    });
    assert!(played.len() > 30, "{} scenarios", played.len());
    played
}

/// Lets the simulated PC run until this many seconds after its start.
fn run_until(source: &SimProbe, seconds: u64) {
    let begins = source.begins().0;
    for second in 0..=seconds {
        source.pump(Mono(begins + second * 1000));
    }
}

#[gpui_kit::test]
fn the_view_is_light_or_dark_like_its_window(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(|cx| Theme::change(ThemeMode::Dark, None, cx));
    let (_, cx, _) = open(sim(Story::Calm), cx);
    // The window of a test is always light.
    cx.update(|_, cx| assert_eq!(cx.theme().mode, ThemeMode::Light));
}

#[gpui_kit::test]
fn the_first_frame_comes_before_any_data_and_is_reported_once(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (view, cx, reports) = open(sim(Story::Calm), cx);
    for _ in 0..3 {
        draw(cx);
    }
    assert_eq!(*reports.borrow(), ["first frame"]);
    // Without data the sentence says that it is still checking.
    let sentence = cx.update(|_, cx| sentence_of(view.read(cx)));
    assert_eq!(sentence.plain(), "Checking what your PC is doing…");
}

#[gpui_kit::test]
fn the_start_is_settled_once_with_the_first_real_data(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let source = sim(Story::Calm);
    let (_, cx, reports) = open(source.clone(), cx);
    draw(cx);
    run_until(&source, 2);
    for _ in 0..3 {
        draw(cx);
    }
    assert_eq!(*reports.borrow(), ["first frame", "RealData"]);
}

#[gpui_kit::test]
fn the_sentence_names_the_app_that_takes_the_processor(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let source = sim(Story::CpuHog);
    let (view, cx, _) = open(source.clone(), cx);
    run_until(&source, 60);
    draw(cx);
    let sentence = cx.update(|_, cx| sentence_of(view.read(cx)));
    assert!(source.latest().is_some());
    assert!(!sentence.lit().is_empty(), "{}", sentence.plain());
    assert!(
        sentence.paragraphs.iter().flatten().any(|span| span.app),
        "{}",
        sentence.plain()
    );
}

#[gpui_kit::test]
fn a_task_is_ended_only_after_its_question_and_then_leaves_the_table(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let source = sim(Story::CpuHog);
    let (view, cx, _) = open(source.clone(), cx);
    run_until(&source, 40);
    let texts = Texts::english();
    let snapshot = source.latest();
    let hog = snapshot
        .as_ref()
        .and_then(|snapshot| snapshot.apps.data.value())
        .and_then(|apps| {
            apps.iter()
                .find(|group| texts.title(&group.title) == "Lanternfish Video")
                .map(|group| group.id)
        })
        .unwrap();
    let target = crate::processes::target(snapshot.as_deref(), RowRef::App(hog), &texts).unwrap();

    // The button only asks. The question is drawn, and nothing has ended yet.
    view.update(cx, |view, cx| {
        view.page = crate::Page::Processes;
        view.table.selected = Some(RowRef::App(hog));
        view.question = Some(target.clone());
        cx.notify();
    });
    draw(cx);
    assert!(
        source
            .latest()
            .unwrap()
            .apps
            .data
            .value()
            .unwrap()
            .group(hog)
            .is_some()
    );

    // The answer "End task".
    view.update(cx, |view, _| {
        view.question = None;
        view.end(&target);
        assert_eq!(view.note, None);
        assert_eq!(view.table.selected, None);
    });
    run_until(&source, 42);
    draw(cx);
    let apps = source.latest().unwrap();
    let apps = apps.apps.data.value().unwrap();
    assert!(
        apps.iter()
            .all(|group| texts.title(&group.title) != "Lanternfish Video")
    );
}

#[gpui_kit::test]
fn the_line_says_when_who_was_asked_to_close_has_closed(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let source = sim(Story::CpuHog);
    let (view, cx, _) = open(source.clone(), cx);
    run_until(&source, 40);
    draw(cx);
    let texts = Texts::english();
    let target = |name: &str| {
        let snapshot = source.latest();
        let apps = snapshot.as_ref()?.apps.data.value()?;
        let app = apps.iter().find(|app| texts.title(&app.title) == name)?;
        crate::processes::target(snapshot.as_deref(), RowRef::App(app.id), &texts)
    };
    let note = |cx: &mut VisualTestContext| view.read_with(cx, |view, _| view.note.clone());

    let hog = target("Lanternfish Video").unwrap();
    view.update(cx, |view, cx| {
        view.page = crate::Page::Processes;
        view.ask_to_close(&hog);
        cx.notify();
    });
    // It still runs, and may ask whether to save something.
    draw(cx);
    let asked = "Asked. Lanternfish Video may be waiting for your answer.";
    assert_eq!(note(cx).as_deref(), Some(asked));
    run_until(&source, 42);
    draw(cx);
    assert_eq!(target("Lanternfish Video"), None);
    let closed = "Lanternfish Video has closed.";
    assert_eq!(note(cx).as_deref(), Some(closed));

    // Another line that has come in its place stays.
    let browser = target("Northwind Browser").unwrap();
    view.update(cx, |view, _| {
        view.ask_to_close(&browser);
        view.note = Some("Something else.".to_owned());
    });
    run_until(&source, 44);
    draw(cx);
    assert_eq!(target("Northwind Browser"), None);
    assert_eq!(note(cx).as_deref(), Some("Something else."));
}

#[gpui_kit::test]
fn performance_turns_with_the_pages_and_keeps_the_device_that_was_open(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::CpuHog);
    let (view, cx, _) = open(source.clone(), cx);
    run_until(&source, 40);
    draw(cx);

    cx.simulate_keystrokes("ctrl-tab ctrl-tab");
    draw(cx);
    let page = |cx: &mut VisualTestContext| cx.update(|_, cx| view.read(cx).page);
    assert_eq!(page(cx), crate::Page::Performance(PerfView::Cpu));
    // The last minute has the second that was drawn, and the chart shows it.
    let texts = Texts::english();
    let charts = cx.update(|_, cx| {
        let view = view.read(cx);
        crate::performance::charts(
            PerfView::Cpu,
            source.latest().as_deref(),
            &view.recent,
            &texts,
        )
    });
    assert!(charts[0].lines[0].now.is_some());

    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_page(crate::Page::Performance(PerfView::Memory), window, cx);
        });
    });
    draw(cx);
    cx.simulate_keystrokes("ctrl-tab");
    draw(cx);
    assert_eq!(page(cx), crate::Page::AppHistory);
    cx.simulate_keystrokes("ctrl-shift-tab");
    draw(cx);
    assert_eq!(page(cx), crate::Page::Performance(PerfView::Memory));
}

#[gpui_kit::test]
fn ctrl_f_and_typing_filter_processes_and_escape_clears(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::CpuHog);
    let (view, cx, _) = open(source.clone(), cx);
    run_until(&source, 40);
    draw(cx);

    // On Now, typing into the field opens Processes.
    cx.simulate_keystrokes("ctrl-f");
    cx.simulate_input("lantern");
    draw(cx);
    let texts = Texts::english();
    let filtered = cx.update(|_, cx| {
        let view = view.read(cx);
        assert_eq!(view.page, crate::Page::Processes);
        assert_eq!(view.table.filter, "lantern");
        crate::processes::table(source.latest().as_deref(), &view.table, &texts).unwrap()
    });
    let names: Vec<_> = filtered
        .rows
        .iter()
        .filter(|row| row.kind == crate::processes::Kind::App)
        .map(|row| row.name.as_str())
        .collect();
    assert_eq!(names, ["Lanternfish Video"]);

    cx.simulate_keystrokes("escape");
    draw(cx);
    cx.update(|_, cx| assert_eq!(view.read(cx).table.filter, ""));
}

#[gpui_kit::test]
fn the_keys_move_open_copy_and_ask_before_a_task_ends(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::CpuHog);
    let (view, cx, _) = open(source.clone(), cx);
    run_until(&source, 40);
    view.update(cx, |view, cx| {
        view.page = crate::Page::Processes;
        cx.notify();
    });
    draw(cx);
    cx.update(|window, cx| {
        let focus = view.read(cx).table_focus.clone();
        window.focus(&focus, cx);
    });
    let texts = Texts::english();
    let rows = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let table = &view.read(cx).table;
            crate::processes::table(source.latest().as_deref(), table, &texts).unwrap()
        })
    };
    let selected = |cx: &mut VisualTestContext| cx.update(|_, cx| view.read(cx).table.selected);
    let ids: Vec<RowRef> = rows(cx).rows.iter().filter_map(|row| row.id).collect();

    // Up, down, Home and End move the selection over the rows that can be chosen.
    cx.simulate_keystrokes("down");
    assert_eq!(selected(cx), Some(ids[0]));
    cx.simulate_keystrokes("down down up");
    assert_eq!(selected(cx), Some(ids[1]));
    cx.simulate_keystrokes("end");
    assert_eq!(selected(cx), ids.last().copied());
    cx.simulate_keystrokes("home");
    assert_eq!(selected(cx), Some(ids[0]));

    // The arrow to the right opens the app, then goes to its first process; to the left goes
    // back and closes it.
    let RowRef::App(first) = ids[0] else {
        panic!("the first row is an app");
    };
    cx.simulate_keystrokes("right");
    assert!(cx.update(|_, cx| view.read(cx).table.open.contains(&first)));
    draw(cx);
    cx.simulate_keystrokes("right");
    assert!(matches!(selected(cx), Some(RowRef::Process(_))));
    cx.simulate_keystrokes("left");
    assert_eq!(selected(cx), Some(ids[0]));
    cx.simulate_keystrokes("left");
    assert!(!cx.update(|_, cx| view.read(cx).table.open.contains(&first)));

    // Ctrl+C copies the name and the PID.
    cx.simulate_keystrokes("ctrl-c");
    let copied = cx
        .read_from_clipboard()
        .and_then(|item| item.text())
        .unwrap();
    let name = rows(cx)
        .rows
        .iter()
        .find(|row| row.id == Some(ids[0]))
        .unwrap()
        .name
        .clone();
    assert!(copied.starts_with(&format!("{name}\t")), "{copied}");

    // Delete only asks; Esc takes the question away and nothing has ended.
    let hog = source
        .latest()
        .and_then(|snapshot| {
            snapshot.apps.data.value().and_then(|apps| {
                apps.iter()
                    .find(|group| texts.title(&group.title) == "Lanternfish Video")
                    .map(|group| group.id)
            })
        })
        .unwrap();
    view.update(cx, |view, _| view.table.selected = Some(RowRef::App(hog)));
    cx.simulate_keystrokes("delete");
    let asked = cx.update(|_, cx| view.read(cx).question.clone()).unwrap();
    assert_eq!(asked.name, "Lanternfish Video");
    assert!(asked.closable);
    draw(cx);
    cx.simulate_keystrokes("escape");
    assert!(cx.update(|_, cx| view.read(cx).question.is_none()));
    assert_eq!(selected(cx), Some(RowRef::App(hog)));

    // Enter presses the main button, the one that loses nothing: the app is asked to close.
    cx.simulate_keystrokes("delete");
    draw(cx);
    cx.simulate_keystrokes("enter");
    assert!(cx.update(|_, cx| view.read(cx).question.is_none()));
    run_until(&source, 42);
    draw(cx);
    let names: Vec<String> = rows(cx).rows.iter().map(|row| row.name.clone()).collect();
    assert!(
        !names.iter().any(|name| name == "Lanternfish Video"),
        "{names:?}"
    );
}

#[gpui_kit::test]
fn letters_typed_in_the_table_start_the_filter_and_ctrl_tab_turns_the_page(
    cx: &mut TestAppContext,
) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::CpuHog);
    let (view, cx, _) = open(source.clone(), cx);
    run_until(&source, 40);
    draw(cx);

    cx.simulate_keystrokes("ctrl-tab");
    assert_eq!(
        cx.update(|_, cx| view.read(cx).page),
        crate::Page::Processes
    );
    draw(cx);
    cx.update(|window, cx| {
        let focus = view.read(cx).table_focus.clone();
        window.focus(&focus, cx);
    });
    cx.simulate_keystrokes("l a");
    draw(cx);
    cx.update(|window, cx| {
        let view = view.read(cx);
        assert_eq!(view.table.filter, "la");
        assert_eq!(view.search.read(cx).value(), "la");
        assert!(view.search.focus_handle(cx).is_focused(window));
    });
    cx.simulate_keystrokes("escape");
    cx.simulate_keystrokes("ctrl-shift-tab");
    cx.update(|_, cx| {
        assert_eq!(view.read(cx).table.filter, "");
        assert_eq!(view.read(cx).page, crate::Page::Now);
    });
}

#[gpui_kit::test]
fn settings_comes_last_and_deletes_history_only_after_its_question(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::Calm);
    let (view, cx, _) = open(source.clone(), cx);
    run_until(&source, 5);
    draw(cx);

    // Before Now comes Settings, the last page.
    cx.simulate_keystrokes("ctrl-shift-tab");
    draw(cx);
    let state = |cx: &mut VisualTestContext| cx.update(|_, cx| view.read(cx).history.state());
    assert_eq!(cx.update(|_, cx| view.read(cx).page), crate::Page::Settings);
    assert!(state(cx).keep);

    // A pause of an hour, then on again; then until tomorrow, which turning off ends.
    let pause = |cx: &mut VisualTestContext, how| {
        cx.update(|_, cx| view.update(cx, |view, cx| view.pause_history(how, cx)));
        draw(cx);
    };
    let now = source.latest().unwrap().unix_s;
    pause(cx, crate::settings::Pause::Hour);
    assert_eq!(state(cx).paused_until, Some(now + 3600));
    pause(cx, crate::settings::Pause::GoOn);
    assert_eq!(state(cx).paused_until, None);
    pause(cx, crate::settings::Pause::Tomorrow);
    let until = state(cx).paused_until.unwrap();
    assert!(until > now && until <= now + 86_400 && until % 86_400 == 0);

    // Enter and Esc in the question keep everything, and the page cannot turn meanwhile.
    let ask = |cx: &mut VisualTestContext, ask| {
        cx.update(|window, cx| {
            view.update(cx, |view, cx| view.ask_about_history(ask, window, cx));
        });
        draw(cx);
    };
    ask(cx, crate::settings::Ask::Delete(Deletion::All));
    cx.simulate_keystrokes("ctrl-tab");
    assert_eq!(cx.update(|_, cx| view.read(cx).page), crate::Page::Settings);
    cx.simulate_keystrokes("enter");
    assert!(cx.update(|_, cx| view.read(cx).history_ask.is_none()));
    ask(cx, crate::settings::Ask::TurnOff);
    cx.simulate_keystrokes("escape");
    assert_eq!(state(cx).erasing, Erasing::None);
    assert!(state(cx).keep);

    // Only the button that deletes does.
    ask(cx, crate::settings::Ask::TurnOff);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.answer_about_history(true, window, cx));
    });
    draw(cx);
    assert!(!state(cx).keep);
    assert_eq!(state(cx).erasing, Erasing::Done);
    assert_eq!(state(cx).paused_until, None);
}

#[gpui_kit::test]
fn the_first_close_asks_and_only_an_answer_closes_the_window(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::Calm);
    let (view, cx, _) = open(source.clone(), cx);
    run_until(&source, 5);
    draw(cx);
    let stay = |cx: &mut VisualTestContext| cx.update(|_, cx| view.read(cx).tray.state().stay);
    let ask = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| view.update(cx, |view, cx| view.ask_to_stay(window, cx)));
        draw(cx);
    };
    let windows = |cx: &mut VisualTestContext| cx.cx.update(|cx| cx.windows().len());

    // Esc leaves everything as it was, and the page cannot turn meanwhile.
    ask(cx);
    cx.simulate_keystrokes("ctrl-tab");
    assert_eq!(cx.update(|_, cx| view.read(cx).page), crate::Page::Now);
    cx.simulate_keystrokes("escape");
    draw(cx);
    assert!(!cx.update(|_, cx| view.read(cx).stay_ask));
    assert_eq!(stay(cx), None);
    assert!(cx.debug_bounds("stay-keep").is_none());

    // Settings shows the choice and changes it at once, without a question.
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.go_to(crate::Page::Settings, window, cx))
    });
    draw(cx);
    for expected in [true, false] {
        let at = cx.debug_bounds("settings-stay").unwrap().center();
        cx.simulate_click(at, gpui_kit::Modifiers::default());
        draw(cx);
        assert_eq!(stay(cx), Some(expected));
    }
    // The start with Windows brings the icon, so it turns that on too.
    let at = cx.debug_bounds("settings-start").unwrap().center();
    cx.simulate_click(at, gpui_kit::Modifiers::default());
    draw(cx);
    let state = cx.update(|_, cx| view.read(cx).tray.state());
    assert_eq!((state.start, state.stay), (crate::Start::On, Some(true)));

    // Enter keeps Tasklumen in the tray, and the window closes.
    ask(cx);
    assert!(cx.debug_bounds("stay-quit").is_some());
    assert_eq!(windows(cx), 1);
    let tray = cx.update(|_, cx| view.read(cx).tray.clone());
    cx.simulate_keystrokes("enter");
    assert_eq!(tray.state().stay, Some(true));
    assert_eq!(windows(cx), 0);
}

#[gpui_kit::test]
fn a_paused_window_stands_still_until_f5_or_go_on(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::Calm);
    let (view, cx, _) = open(source.clone(), cx);
    run_until(&source, 20);
    draw(cx);
    let mut second = 20;
    let mut pass = |seconds: u64, cx: &mut VisualTestContext| {
        for _ in 0..seconds {
            second += 1;
            source.pump(Mono(source.begins().0 + second * 1000));
            draw(cx);
        }
    };
    let shown = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| view.read(cx).latest().map(|shown| shown.at.0).unwrap())
    };
    let newest = || source.latest().unwrap().at.0;
    let click = |at: &'static str, cx: &mut VisualTestContext| {
        let at = cx.debug_bounds(at).unwrap().center();
        cx.simulate_click(at, gpui_kit::Modifiers::default());
        draw(cx);
    };
    let go_to = |page, cx: &mut VisualTestContext| {
        cx.update(|window, cx| view.update(cx, |view, cx| view.go_to(page, window, cx)));
        draw(cx);
    };
    pass(3, cx);
    assert_eq!(shown(cx), newest());
    assert!(cx.debug_bounds("speed-go-on").is_none());

    // The last choice in Settings is "Paused". Every page says so, and nothing moves once the page
    // has what it needs.
    go_to(crate::Page::Settings, cx);
    click("settings-speed-3", cx);
    for page in [crate::Page::Processes, crate::Page::Settings] {
        go_to(page, cx);
        pass(8, cx);
        let still = shown(cx);
        pass(10, cx);
        assert!(cx.debug_bounds("speed-go-on").is_some());
        assert_eq!(shown(cx), still);
    }
    let still = shown(cx);
    assert!(newest() > still);

    // F5 measures once.
    cx.simulate_keystrokes("f5");
    pass(20, cx);
    let measured = shown(cx);
    assert!(measured > still && measured < newest());

    // "Go on" in the title bar returns to the speed from before, and the pause was not kept.
    click("speed-go-on", cx);
    pass(2, cx);
    assert_eq!(shown(cx), newest());
    assert!(cx.debug_bounds("speed-go-on").is_none());
    let kept = |cx: &mut VisualTestContext| cx.update(|_, cx| view.read(cx).speeds.speed());
    assert_eq!(kept(cx), Speed::Normal);

    // "Low" is kept. It shows a new picture every 4 seconds.
    click("settings-speed-2", cx);
    assert_eq!(kept(cx), Speed::Low);
    pass(10, cx);
    let mut pictures = std::collections::BTreeSet::new();
    for _ in 0..20 {
        pass(1, cx);
        pictures.insert(shown(cx));
    }
    assert!((4..=6).contains(&pictures.len()), "{pictures:?}");
}

#[gpui_kit::test]
fn a_paused_window_shows_at_once_what_the_user_did(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let source = sim(Story::CpuHog);
    let (view, cx, _) = open(source.clone(), cx);
    run_until(&source, 40);
    draw(cx);
    let texts = Texts::english();
    let hog = |cx: &mut VisualTestContext| {
        let shown = cx.update(|_, cx| view.read(cx).latest()).unwrap();
        let apps = shown.apps.data.value().unwrap();
        let mut apps = apps.iter();
        let hog = apps.find(|group| texts.title(&group.title) == "Lanternfish Video");
        hog.map(|group| crate::processes::target(Some(&shown), RowRef::App(group.id), &texts))
    };
    let target = hog(cx).unwrap().unwrap();
    view.update(cx, |view, cx| {
        view.choose_speed(Speed::Paused, cx);
        view.end(&target);
    });
    for second in 41..=44 {
        source.pump(Mono(source.begins().0 + second * 1000));
        draw(cx);
    }
    assert!(hog(cx).is_none());
    assert!(cx.update(|_, cx| view.read(cx).paused));
}

#[gpui_kit::test]
fn an_app_that_is_not_recorded_is_chosen_asked_about_and_recorded_again(cx: &mut TestAppContext) {
    use crate::settings::{Ask, Picking};
    use tasklumen_core::history::HistoryControl as _;
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::Calm);
    let history = Arc::new(NoFile::with_past(MemStore::with_past(source.past())));
    let (view, cx, _) = open_with(source.clone(), history.clone(), cx);
    run_until(&source, 5);
    draw(cx);
    cx.simulate_keystrokes("ctrl-shift-tab");
    draw(cx);
    assert_eq!(cx.update(|_, cx| view.read(cx).page), crate::Page::Settings);

    let now = source.latest().unwrap().unix_s;
    let month = tasklumen_core::history::TimeRange {
        start: now - 30 * 86_400,
        end: now,
    };
    let picking = |cx: &mut VisualTestContext| cx.update(|_, cx| view.read(cx).picking.clone());
    let pick = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| view.update(cx, |view, cx| view.pick_not_recorded(cx)));
        draw(cx);
    };
    let choose = |cx: &mut VisualTestContext, app: tasklumen_core::history::NotRecorded| {
        cx.update(|window, cx| {
            view.update(cx, |view, cx| view.choose_not_recorded(app, window, cx));
        });
        draw(cx);
    };

    // The list has the apps of the history by name; the sum of the others is none of them.
    pick(cx);
    let Picking::Open(apps) = picking(cx) else {
        panic!("the apps are listed");
    };
    assert!(apps.len() > 3, "{} apps", apps.len());
    let app = apps[0].clone();
    assert!(
        history
            .apps(month)
            .apps
            .iter()
            .any(|one| one.key == app.key)
    );

    // "Cancel" in the question changes nothing.
    choose(cx, app.clone());
    assert_eq!(picking(cx), Picking::Closed);
    assert_eq!(
        cx.update(|_, cx| view.read(cx).history_ask.clone()),
        Some(Ask::LeaveOut(app.clone()))
    );
    cx.simulate_keystrokes("enter");
    assert!(history.state().not_recorded.is_empty());

    // "Stop recording": the app is gone from the history, and listed in Settings.
    pick(cx);
    choose(cx, app.clone());
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.answer_about_history(true, window, cx));
    });
    draw(cx);
    assert_eq!(history.state().not_recorded, std::slice::from_ref(&app));
    assert!(
        history
            .apps(month)
            .apps
            .iter()
            .all(|one| one.key != app.key)
    );
    pick(cx);
    let Picking::Open(left) = picking(cx) else {
        panic!("the apps are listed");
    };
    assert!(
        left.iter().all(|one| one.key != app.key),
        "not offered twice"
    );

    // "Record again" takes it off the list.
    cx.update(|_, cx| view.update(cx, |view, cx| view.record_again(&app, cx)));
    draw(cx);
    assert!(history.state().not_recorded.is_empty());
}
#[gpui_kit::test]
fn app_history_shows_the_days_of_the_range_and_nothing_once_cleared(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::Calm);
    let history = Arc::new(NoFile::with_past(MemStore::with_past(source.past())));
    let (view, cx, _) = open_with(source.clone(), history, cx);
    run_until(&source, 5);
    draw(cx);

    // After Performance comes App history. Its answer comes from another thread.
    cx.simulate_keystrokes("ctrl-tab ctrl-tab ctrl-tab");
    draw(cx);
    assert_eq!(
        cx.update(|_, cx| view.read(cx).page),
        crate::Page::AppHistory
    );
    let shown = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let view = view.read(cx);
            let state = view.history.state();
            crate::app_history::page_with(&view.app_history, &state, 0, &view.texts)
        })
    };
    let week = shown(cx);
    assert!(week.rows.len() > 5, "{} rows", week.rows.len());
    assert!(week.since.is_some());
    assert!(week.can_clear);

    cx.update(|_, cx| view.update(cx, |view, cx| view.choose_range(1, cx)));
    draw(cx);
    assert_eq!(cx.update(|_, cx| view.read(cx).app_history.days), 1);
    let today = shown(cx);
    assert!(today.rows.len() < week.rows.len() + 1 && today.ranges[0].2);

    // "Clear history" asks first, then the page asks again and has nothing.
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.ask_about_history(crate::settings::Ask::Delete(Deletion::All), window, cx);
        });
    });
    draw(cx);
    assert_eq!(shown(cx), today, "nothing changes before the answer");
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.answer_about_history(true, window, cx));
    });
    draw(cx);
    let cleared = shown(cx);
    assert!(cleared.rows.is_empty());
    assert_eq!(
        cleared.note.as_deref(),
        Some("Nothing recorded yet for today.")
    );
    assert!(!cleared.can_clear);
}

#[gpui_kit::test]
fn the_calm_page_shows_the_last_hour_and_look_back_opens_from_it(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::Calm);
    let history = Arc::new(NoFile::with_past(MemStore::with_past(source.past())));
    let (view, cx, _) = open_with(source.clone(), history, cx);
    let asked = |cx: &mut VisualTestContext| cx.update(|_, cx| view.read(cx).now_hour.asked);
    draw(cx);
    run_until(&source, 2);
    assert_eq!(asked(cx), 0, "nothing is read before the start is settled");

    // Calm after its first check: the last hour comes from another thread.
    run_until(&source, 15);
    for _ in 0..3 {
        draw(cx);
    }
    let hour = cx.update(|_, cx| {
        let view = view.read(cx);
        let snapshot = view.source.latest().unwrap();
        crate::look_back::page(&view.now_hour, true, 30, 0, &snapshot, &view.texts)
    });
    assert_eq!(hour.columns.len(), 60);
    let (newest, line) = hour
        .newest
        .clone()
        .expect("the demo had a finding in this hour");
    assert!(line.contains("Processor busy: Lanternfish Video"), "{line}");

    // Its finding opens Look back over 24 hours, with it chosen. Now stays selected in the list.
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_look_back(1, Some(newest), window, cx)
        });
    });
    draw(cx);
    let shown = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let view = view.read(cx);
            assert_eq!(view.page, crate::Page::LookBack);
            assert!(super::pages::same(view.page, crate::Page::Now));
            view.shown_look_back().unwrap()
        })
    };
    let day = shown(cx);
    assert!(day.findings.len() >= 2, "{:?}", day.findings);
    assert_eq!(day.chosen, Some(newest));
    assert!(day.said.is_some());

    // Left is earlier in time, Right later; Up in the list is later too.
    cx.simulate_keystrokes("left");
    let earlier = day.findings[day.findings.len() - 2];
    assert_eq!(shown(cx).chosen, Some(earlier));
    cx.simulate_keystrokes("right");
    assert_eq!(shown(cx).chosen, Some(newest));
    cx.simulate_keystrokes("down up");
    assert_eq!(shown(cx).chosen, Some(newest));

    // Esc and Alt+Left go back to Now.
    let page = |cx: &mut VisualTestContext| cx.update(|_, cx| view.read(cx).page);
    cx.simulate_keystrokes("escape");
    assert_eq!(page(cx), crate::Page::Now);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.open_look_back(0, None, window, cx));
    });
    draw(cx);
    assert_eq!(page(cx), crate::Page::LookBack);
    cx.simulate_keystrokes("alt-left");
    assert_eq!(page(cx), crate::Page::Now);
}

#[gpui_kit::test]
fn a_copy_goes_only_where_the_user_saves_it(cx: &mut TestAppContext) {
    use crate::settings::Copying;
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::Calm);
    let history = Arc::new(NoFile::with_past(MemStore::with_past(source.past())));
    let (view, cx, _) = open_with(source.clone(), history, cx);
    run_until(&source, 5);
    draw(cx);
    let copying = |cx: &mut VisualTestContext| cx.update(|_, cx| view.read(cx).copying.clone());
    let save = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| view.update(cx, |view, cx| view.save_copy(cx)));
        draw(cx);
    };
    let file = std::path::PathBuf::from("C:/copies/history.json");
    let table = std::path::PathBuf::from("C:/copies/history.csv");

    // "Cancel" in the dialog of Windows writes nothing.
    save(cx);
    assert_eq!(copying(cx), Copying::Choosing);
    assert!(cx.did_prompt_for_new_path());
    cx.simulate_new_path_selection(|_| None);
    draw(cx);
    assert_eq!(copying(cx), Copying::Idle);
    assert_eq!((saved(&file).len(), saved(&table).len()), (0, 0));

    // A name that ends in .json gets everything, for a program.
    save(cx);
    cx.simulate_new_path_selection(|_| Some(file.clone()));
    draw(cx);
    assert_eq!(copying(cx), Copying::Saved("history.json".into(), false));
    let written = saved(&file);
    assert_eq!(written.len(), 1);
    let all: serde_json::Value = serde_json::from_str(&written[0]).unwrap();
    assert_eq!(all["format"], "tasklumen-history");

    // Any other name gets a table.
    save(cx);
    cx.simulate_new_path_selection(|_| Some(table.clone()));
    draw(cx);
    assert_eq!(copying(cx), Copying::Saved("history.csv".into(), true));
    let written = saved(&table);
    assert_eq!(written.len(), 1);
    assert!(written[0].starts_with("time,"), "{}", &written[0][..40]);
}

#[gpui_kit::test]
fn the_menu_of_a_row_opens_from_the_keys_and_turns_on_efficiency_mode(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::CpuHog);
    let (view, cx, _) = open(source.clone(), cx);
    run_until(&source, 40);
    let texts = Texts::english();
    let hog = source
        .latest()
        .and_then(|snapshot| {
            snapshot.apps.data.value().and_then(|apps| {
                apps.iter()
                    .find(|group| texts.title(&group.title) == "Lanternfish Video")
                    .map(|group| group.id)
            })
        })
        .unwrap();
    view.update(cx, |view, cx| {
        view.page = crate::Page::Processes;
        view.select(Some(RowRef::App(hog)));
        cx.notify();
    });
    draw(cx);
    cx.update(|window, cx| {
        let focus = view.read(cx).table_focus.clone();
        window.focus(&focus, cx);
    });

    // Shift+F10 opens it with the keyboard on the first entry; Esc closes it again.
    cx.simulate_keystrokes("shift-f10");
    draw(cx);
    let chosen = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| view.read(cx).menu.as_ref().map(|menu| menu.chosen))
    };
    assert_eq!(chosen(cx), Some(Some(0)));
    cx.simulate_keystrokes("escape");
    assert_eq!(chosen(cx), None);

    // Down to "Turn on efficiency mode", past the line, and Enter.
    cx.simulate_keystrokes("shift-f10");
    draw(cx);
    cx.simulate_keystrokes("down down");
    let entry = cx.update(|_, cx| {
        let menu = view.read(cx).menu.as_ref().unwrap();
        super::menu::entry_at(menu.chosen.unwrap())
    });
    assert_eq!(entry, Some(super::menu::Entry::Eco));
    cx.simulate_keystrokes("enter");
    assert_eq!(chosen(cx), None);
    run_until(&source, 42);
    draw(cx);
    let eco: Vec<_> = source
        .latest()
        .and_then(|snapshot| {
            let apps = snapshot.apps.data.value()?;
            let procs = snapshot.procs.data.value()?;
            let group = apps.group(hog)?;
            Some(
                group
                    .members
                    .iter()
                    .filter_map(|id| procs.get(*id).map(|row| row.eco))
                    .collect(),
            )
        })
        .unwrap();
    // The processes on the screen show it; the others are not read until they are.
    use tasklumen_core::model::{Eco, Sig};
    assert!(eco.contains(&Sig::Value(Eco::EfficiencyMode)), "{eco:?}");
    assert!(!eco.contains(&Sig::Value(Eco::Off)), "{eco:?}");

    // The program file of the row was read after it was selected, and the open menu shows it.
    cx.simulate_keystrokes("shift-f10");
    draw(cx);
    let file = cx.update(|_, cx| view.read(cx).menu.as_ref().unwrap().offer.file.clone());
    assert!(
        file.as_ref().is_some_and(|file| file.ends_with(".exe")),
        "{file:?}"
    );
    cx.simulate_keystrokes("escape");

    // The menu now offers to turn it off, and "End task" opens the question.
    cx.simulate_keystrokes("shift-f10");
    draw(cx);
    let word = cx.update(|_, cx| {
        let menu = view.read(cx).menu.as_ref().unwrap();
        menu.offer.eco_on
    });
    assert!(!word);
    cx.simulate_keystrokes("down enter");
    assert!(cx.update(|_, cx| view.read(cx).question.is_some()));
}

#[gpui_kit::test]
fn ctrl_k_finds_an_app_shows_it_and_asks_before_it_ends(cx: &mut TestAppContext) {
    use crate::palette::{Does, Kind};
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::CpuHog);
    let (view, cx, _) = open(source.clone(), cx);
    run_until(&source, 40);
    draw(cx);
    let texts = Texts::english();
    let hog = source
        .latest()
        .and_then(|snapshot| {
            snapshot.apps.data.value().and_then(|apps| {
                apps.iter()
                    .find(|group| texts.title(&group.title) == "Lanternfish Video")
                    .map(|group| group.id)
            })
        })
        .unwrap();
    let entries = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let view = view.read(cx);
            let open = view.palette.clone().unwrap();
            crate::palette::entries(
                &open,
                source.latest().as_deref(),
                &view.palette_last,
                crate::palette::State::default(),
                &texts,
            )
        })
    };
    let chosen = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| view.read(cx).palette.as_ref().map(|open| open.chosen))
    };
    cx.update(|window, cx| {
        let focus = view.read(cx).focus.clone();
        window.focus(&focus, cx);
    });

    // Ctrl+K opens it with the field in focus; Esc closes it and the focus goes back.
    cx.simulate_keystrokes("ctrl-k");
    draw(cx);
    cx.update(|window, cx| {
        let view = view.read(cx);
        assert!(view.palette.is_some());
        let (field, _) = view.palette_field.as_ref().unwrap();
        assert!(field.focus_handle(cx).is_focused(window));
    });
    assert_eq!(entries(cx)[0].words, "Now");
    cx.simulate_keystrokes("escape");
    draw(cx);
    cx.update(|window, cx| {
        let view = view.read(cx);
        assert!(view.palette.is_none());
        assert!(view.focus.is_focused(window));
    });

    // Typed letters find the app first; Up and Down choose while the field keeps the keys, and
    // Enter shows the app on Processes, selected.
    cx.simulate_keystrokes("ctrl-k");
    draw(cx);
    cx.simulate_input("lantern");
    draw(cx);
    let list = entries(cx);
    assert_eq!(list[0].words, "Lanternfish Video");
    assert_eq!(list[0].does, Does::Show(hog));
    cx.simulate_keystrokes("down");
    assert_eq!(chosen(cx), Some(1));
    cx.simulate_keystrokes("up up");
    assert_eq!(chosen(cx), Some(0));
    cx.update(|_, cx| {
        let (field, _) = view.read(cx).palette_field.as_ref().unwrap();
        assert_eq!(field.read(cx).value(), "lantern");
    });
    cx.simulate_keystrokes("enter");
    draw(cx);
    cx.update(|_, cx| {
        let view = view.read(cx);
        assert!(view.palette.is_none());
        assert_eq!(view.page, crate::Page::Processes);
        assert_eq!(view.table.selected, Some(RowRef::App(hog)));
        assert_eq!(view.palette_last, [Does::Show(hog)]);
    });

    // Nothing typed offers it again first. Ctrl+K a second time closes the palette.
    cx.simulate_keystrokes("ctrl-k");
    draw(cx);
    assert_eq!(entries(cx)[0].does, Does::Show(hog));
    cx.simulate_keystrokes("ctrl-k");
    draw(cx);
    assert!(cx.update(|_, cx| view.read(cx).palette.is_none()));

    // "End …" only opens the question; nothing has ended, and the palette ends nothing itself.
    cx.simulate_keystrokes("ctrl-k");
    draw(cx);
    cx.simulate_input("lantern");
    draw(cx);
    let end = entries(cx)
        .iter()
        .position(|entry| entry.kind == Kind::End)
        .unwrap();
    for _ in 0..end {
        cx.simulate_keystrokes("down");
    }
    assert_eq!(chosen(cx), Some(end));
    cx.simulate_keystrokes("enter");
    draw(cx);
    let asked = cx.update(|_, cx| view.read(cx).question.clone()).unwrap();
    assert_eq!(asked.name, "Lanternfish Video");
    assert!(cx.update(|_, cx| view.read(cx).palette_last == [Does::Show(hog)]));
    // Over a question Ctrl+K does nothing.
    cx.simulate_keystrokes("ctrl-k");
    draw(cx);
    assert!(cx.update(|_, cx| view.read(cx).palette.is_none()));
    cx.simulate_keystrokes("escape");
    draw(cx);
    assert!(cx.update(|_, cx| view.read(cx).question.is_none()));
    let names: Vec<String> = cx.update(|_, cx| {
        crate::processes::table(source.latest().as_deref(), &view.read(cx).table, &texts)
            .unwrap()
            .rows
            .iter()
            .map(|row| row.name.clone())
            .collect()
    });
    assert!(names.iter().any(|name| name == "Lanternfish Video"));

    // A word that names nothing says so, and Enter does nothing.
    cx.simulate_keystrokes("ctrl-k");
    draw(cx);
    cx.simulate_input("wednesday");
    draw(cx);
    assert!(entries(cx).is_empty());
    cx.simulate_keystrokes("enter");
    draw(cx);
    assert!(cx.update(|_, cx| view.read(cx).palette.is_some()));
}

#[gpui_kit::test]
fn in_a_narrow_window_the_list_of_pages_is_a_rail(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::Calm);
    run_until(&source, 5);
    let (view, cx, _) = open(source, cx);
    let wide = |cx: &mut VisualTestContext, width: f32| {
        cx.simulate_resize(gpui_kit::size(gpui_kit::px(width), gpui_kit::px(480.)));
        draw(cx);
        cx.debug_bounds("nav-processes").unwrap()
    };
    assert_eq!(wide(cx, 1000.).size.width, gpui_kit::px(168.));
    // A click works in both, and the page has the room that the words give up.
    let entry = wide(cx, 720.);
    assert_eq!(
        entry.size,
        gpui_kit::size(gpui_kit::px(40.), gpui_kit::px(40.))
    );
    cx.simulate_click(entry.center(), gpui_kit::Modifiers::default());
    draw(cx);
    view.read_with(cx, |view, _| assert_eq!(view.page, crate::Page::Processes));
}

#[gpui_kit::test]
fn on_now_the_button_the_picture_and_the_readings_stand_in_every_window(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let sizes = [
        (720., 480.),
        (720., 900.),
        (960., 540.),
        (1120., 600.),
        (1120., 760.),
        (1600., 1000.),
    ];
    for story in Story::ALL {
        let source = sim(*story);
        run_until(&source, 40);
        let (_, cx, _) = open(source, cx);
        for (width, height) in sizes {
            cx.simulate_resize(gpui_kit::size(gpui_kit::px(width), gpui_kit::px(height)));
            draw(cx);
            let strip = cx.debug_bounds("now-strip").unwrap();
            let at = format!("{story:?} at {width} x {height}");
            assert!(f32::from(strip.bottom()) <= height, "the readings, {at}");
            // A finding has its button in every window, and its picture in a window of the usual size.
            let finding = matches!(
                story,
                Story::CpuHog | Story::MemoryPressure | Story::DiskStorm
            );
            let parts = [("now-button", true), ("now-picture", height >= 600.)];
            for (part, always) in parts {
                let shown = cx.debug_bounds(part).is_some();
                assert!(shown || !(finding && always), "no {part}, {at}");
                if let Some(bounds) = cx.debug_bounds(part) {
                    assert!(bounds.bottom() <= strip.top(), "{part}, {at}");
                    assert!(f32::from(bounds.right()) <= width, "{part}, {at}");
                }
            }
        }
    }
}

mod assistants;
mod contrast;
mod contrast_states;
mod crash_reports;
mod direction;
mod find;
mod first_run;
mod foreign_names;
mod keyboard;
mod marked;
mod minute;
mod now;
mod quick_view;
mod reader;
mod reader_find;
mod reader_look_back;
mod reader_menu;
mod reader_palette;
mod reader_performance;
mod reader_press;
mod reader_settings;
mod reader_small;
mod reader_tables;
mod replacement;
mod right_target;
mod services;
mod startup;
mod updates;
mod widget;

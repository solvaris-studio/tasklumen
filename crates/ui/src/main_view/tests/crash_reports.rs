//! The group Crash reports in Settings, and the question after a crash: when it comes, what it shows
//! and that nothing is sent without a click on "Send".

use super::{
    Reports,
    contrast::{examples, has_only_colours_of_windows, line, quads, show},
    draw, run_until, sim, started,
};
use crate::{
    CrashChoice, CrashReports, CrashReportsControl, NoAdmin, NoReplacement, NoUpdates, Page, Texts,
    main_view::{MainView, Started},
};
use gpui_kit::{Entity, Modifiers, TestAppContext, VisualTestContext, px, size};
use std::sync::{Arc, Mutex};
use tasklumen_core::{
    history::NoFile,
    sim::{SimProbe, Story},
};

const REPORT: &str = r#"{"format":1,"version":"0.1.0","arch":"x64","windows":"26100.4652","file":"crates/ui/src/now.rs","line":412}"#;

/// Does what the window asks for only in words.
#[derive(Debug, Default)]
struct Fake {
    now: Mutex<CrashReports>,
    calls: Mutex<Vec<String>>,
    wake: Mutex<Vec<async_channel::Sender<()>>>,
}

impl Fake {
    fn with(has_server: bool, choice: CrashChoice) -> Arc<Self> {
        let fake = Self::default();
        *fake.now.lock().unwrap() = CrashReports {
            has_server,
            choice,
            ..CrashReports::default()
        };
        Arc::new(fake)
    }

    fn change(&self, change: impl FnOnce(&mut CrashReports)) {
        change(&mut self.now.lock().unwrap());
        for wake in self.wake.lock().unwrap().iter() {
            let _ = wake.try_send(());
        }
    }

    fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }

    fn called(&self, call: &str) {
        self.calls.lock().unwrap().push(call.to_owned());
    }
}

impl CrashReportsControl for Fake {
    fn now(&self) -> CrashReports {
        self.now.lock().unwrap().clone()
    }

    fn subscribe(&self) -> async_channel::Receiver<()> {
        let (sender, receiver) = async_channel::bounded(1);
        self.wake.lock().unwrap().push(sender);
        receiver
    }

    fn choose(&self, choice: CrashChoice) {
        self.called(&format!("choose {choice:?}"));
        self.change(|now| now.choice = choice);
    }

    fn answer(&self, send: bool) {
        self.called(&format!("answer {send}"));
        self.change(|now| now.question = None);
    }
}

fn open<'a>(
    fake: Arc<Fake>,
    source: &Arc<SimProbe>,
    cx: &'a mut TestAppContext,
) -> (Entity<MainView>, &'a mut VisualTestContext) {
    cx.update(gpui_kit::init);
    // Enter and Esc.
    cx.update(crate::init);
    let started = Started {
        crash_reports: fake,
        ..started(
            &Reports::default(),
            Arc::new(NoAdmin),
            Arc::new(NoReplacement),
            Arc::new(NoUpdates),
        )
    };
    let (texts, history) = (Arc::new(Texts::english()), Arc::new(NoFile::default()));
    let source = source.clone();
    let (view, cx) = cx.add_window_view(|window, cx| {
        MainView::new(source.clone(), source, history, texts, started, window, cx)
    });
    draw(cx);
    (view, cx)
}

fn settings(
    fake: Arc<Fake>,
    cx: &mut TestAppContext,
) -> (Entity<MainView>, &mut VisualTestContext) {
    let (view, cx) = open(fake, &sim(Story::Calm), cx);
    // The group is the last one of the page.
    cx.simulate_resize(size(px(1120.), px(2900.)));
    cx.update(|window, cx| view.update(cx, |view, cx| view.go_to(Page::Settings, window, cx)));
    draw(cx);
    (view, cx)
}

fn press(what: &'static str, cx: &mut VisualTestContext) {
    let bounds = cx.debug_bounds(what).unwrap_or_else(|| panic!("no {what}"));
    cx.simulate_click(bounds.center(), Modifiers::default());
    draw(cx);
}

fn asks(view: &Entity<MainView>, cx: &mut VisualTestContext) -> bool {
    view.read_with(cx, |view, _| view.crash_ask)
}

/// Opens the question about a crash.
fn ask(fake: &Fake, view: &Entity<MainView>, cx: &mut VisualTestContext) {
    fake.change(|now| now.question = Some(REPORT.into()));
    cx.run_until_parked();
    draw(cx);
    assert!(asks(view, cx));
}

/// The colours of the lines around exactly this place.
fn lines_around(what: &'static str, cx: &mut VisualTestContext) -> Vec<gpui_kit::Hsla> {
    let bounds = cx.debug_bounds(what).unwrap_or_else(|| panic!("no {what}"));
    let scale = cx.update(|window, _| window.scale_factor());
    let is_there = |at: &gpui_kit::Bounds<gpui_kit::ScaledPixels>| {
        let near = |a: gpui_kit::ScaledPixels, b: gpui_kit::Pixels| {
            (a.0 / scale - f32::from(b)).abs() <= 2.
        };
        near(at.origin.x, bounds.origin.x)
            && near(at.origin.y, bounds.origin.y)
            && near(at.size.width, bounds.size.width)
            && near(at.size.height, bounds.size.height)
    };
    let quads = quads(cx).into_iter().filter(|quad| is_there(&quad.bounds));
    quads.filter_map(|quad| line(&quad)).collect()
}

/// The first close: the question about the tray comes on top.
fn ask_to_stay(view: &Entity<MainView>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| view.update(cx, |view, cx| view.ask_to_stay(window, cx)));
    draw(cx);
    assert!(cx.debug_bounds("stay-keep").is_some());
}

/// Whether Enter and Esc reach the question that is open.
fn question_has_the_keyboard(view: &Entity<MainView>, cx: &mut VisualTestContext) -> bool {
    let question = view.read_with(cx, |view, _| view.question_focus.clone());
    cx.update(|window, _| question.is_focused(window))
}

#[gpui_kit::test]
fn the_user_chooses_what_happens_after_a_crash(cx: &mut TestAppContext) {
    let fake = Fake::with(true, CrashChoice::Never);
    let (_view, cx) = settings(fake.clone(), cx);
    press("settings-crashes-1", cx);
    press("settings-crashes-2", cx);
    // What is chosen already does nothing.
    press("settings-crashes-2", cx);
    press("settings-crashes-0", cx);
    assert_eq!(
        fake.calls(),
        ["choose Ask", "choose Always", "choose Never"]
    );
}

#[gpui_kit::test]
fn without_a_server_there_is_nothing_to_choose(cx: &mut TestAppContext) {
    let fake = Fake::with(false, CrashChoice::Never);
    let (view, cx) = settings(fake.clone(), cx);
    for choice in [
        "settings-crashes-0",
        "settings-crashes-1",
        "settings-crashes-2",
    ] {
        press(choice, cx);
    }
    assert!(fake.calls().is_empty());
    assert!(!asks(&view, cx));
}

#[gpui_kit::test]
fn the_question_waits_for_the_real_data(cx: &mut TestAppContext) {
    let fake = Fake::with(true, CrashChoice::Ask);
    fake.change(|now| now.question = Some(REPORT.into()));
    let source = sim(Story::Calm);
    let (view, cx) = open(fake.clone(), &source, cx);
    draw(cx);
    assert!(!asks(&view, cx), "it came before the data");

    run_until(&source, 2);
    draw(cx);
    draw(cx);
    assert!(asks(&view, cx));
    assert!(cx.debug_bounds("crash-report").is_some());
    // The question itself sends nothing and deletes nothing.
    assert!(fake.calls().is_empty());
}

#[gpui_kit::test]
fn only_the_button_sends_the_report(cx: &mut TestAppContext) {
    let fake = Fake::with(true, CrashChoice::Ask);
    let source = sim(Story::Calm);
    let (view, cx) = open(fake.clone(), &source, cx);
    run_until(&source, 2);
    draw(cx);
    let ask = |cx: &mut VisualTestContext| ask(&fake, &view, cx);

    ask(cx);
    cx.simulate_keystrokes("enter");
    draw(cx);
    assert!(!asks(&view, cx));
    ask(cx);
    cx.simulate_keystrokes("escape");
    draw(cx);
    assert!(!asks(&view, cx));
    ask(cx);
    press("crash-delete", cx);
    assert_eq!(
        fake.calls(),
        ["answer false", "answer false", "answer false"]
    );

    ask(cx);
    press("crash-send", cx);
    assert!(!asks(&view, cx));
    assert_eq!(fake.calls().last().unwrap(), "answer true");
}

#[gpui_kit::test]
fn the_question_goes_when_there_is_nothing_to_ask_any_more(cx: &mut TestAppContext) {
    let fake = Fake::with(true, CrashChoice::Ask);
    let source = sim(Story::Calm);
    let (view, cx) = open(fake.clone(), &source, cx);
    run_until(&source, 2);
    draw(cx);
    fake.change(|now| now.question = Some(REPORT.into()));
    draw(cx);
    assert!(asks(&view, cx));
    // Another window has answered it.
    fake.change(|now| now.question = None);
    draw(cx);
    assert!(!asks(&view, cx));
    assert!(cx.debug_bounds("crash-report").is_none());
    assert!(fake.calls().is_empty());
}

#[gpui_kit::test]
fn after_the_question_about_the_tray_the_keyboard_is_back_on_the_one_about_the_crash(
    cx: &mut TestAppContext,
) {
    let fake = Fake::with(true, CrashChoice::Ask);
    let source = sim(Story::Calm);
    let (view, cx) = open(fake.clone(), &source, cx);
    run_until(&source, 5);
    draw(cx);
    // A page with rows, which would take the keys.
    cx.update(|window, cx| view.update(cx, |view, cx| view.go_to(Page::Processes, window, cx)));
    draw(cx);
    ask(&fake, &view, cx);
    ask_to_stay(&view, cx);
    cx.simulate_keystrokes("escape");
    draw(cx);
    assert!(asks(&view, cx));
    assert!(question_has_the_keyboard(&view, cx));

    // The rows behind it cannot be reached, and no second question comes.
    cx.simulate_keystrokes("down delete");
    draw(cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.table.selected, None);
        assert!(view.question.is_none());
    });
    assert!(fake.calls().is_empty());
    cx.simulate_keystrokes("enter");
    draw(cx);
    assert!(!asks(&view, cx));
    assert_eq!(fake.calls(), ["answer false"]);
}

#[gpui_kit::test]
fn a_question_that_goes_leaves_the_keyboard_to_the_one_on_top_of_it(cx: &mut TestAppContext) {
    let fake = Fake::with(true, CrashChoice::Ask);
    let source = sim(Story::Calm);
    let (view, cx) = open(fake.clone(), &source, cx);
    run_until(&source, 2);
    draw(cx);
    ask(&fake, &view, cx);
    ask_to_stay(&view, cx);
    // Another window has answered the one about the crash.
    fake.change(|now| now.question = None);
    cx.run_until_parked();
    draw(cx);
    assert!(!asks(&view, cx));
    assert!(question_has_the_keyboard(&view, cx));
}

/// What is chosen keeps a shape while nobody can change it, and the question has only what Windows
/// gives (`system.md` 3.4).
#[gpui_kit::test]
fn a_contrast_theme_shows_the_group_and_the_question(cx: &mut TestAppContext) {
    let fake = Fake::with(false, CrashChoice::Never);
    let source = sim(Story::Calm);
    let (view, cx) = open(fake.clone(), &source, cx);
    run_until(&source, 2);
    cx.simulate_resize(size(px(1120.), px(2900.)));
    cx.update(|window, cx| view.update(cx, |view, cx| view.go_to(Page::Settings, window, cx)));
    draw(cx);
    for colors in examples() {
        show(Some(colors), cx);
        has_only_colours_of_windows(&colors, "the group without a server", cx);
        let chosen = lines_around("settings-crashes-0", cx);
        assert!(chosen.contains(&colors.gray_text), "{chosen:?}");
        let other = lines_around("settings-crashes-1", cx);
        assert!(!other.contains(&colors.gray_text), "{other:?}");

        fake.change(|now| now.has_server = true);
        draw(cx);
        has_only_colours_of_windows(&colors, "the group", cx);
        ask(&fake, &view, cx);
        has_only_colours_of_windows(&colors, "the question", cx);
        let report = lines_around("crash-report", cx);
        assert!(report.contains(&colors.window_text), "{report:?}");
        press("crash-delete", cx);
        fake.change(|now| now.has_server = false);
        draw(cx);
    }
    show(None, cx);
}

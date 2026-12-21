//! The group Task Manager in Settings: the question before Tasklumen opens in place of Windows Task
//! Manager, and what the switch asks of the app.

use super::{draw, open_parts, sim};
use crate::{Change, NoAdmin, Opens, Page, Replacement, ReplacementControl, main_view::MainView};
use gpui_kit::{Entity, Modifiers, TestAppContext, VisualTestContext, px, size};
use std::sync::{Arc, Mutex};
use tasklumen_core::history::NoFile;
use tasklumen_core::sim::Story;

/// Does what the window asks for only in words.
#[derive(Debug, Default)]
struct Fake {
    now: Mutex<Replacement>,
    calls: Mutex<Vec<String>>,
    wake: Mutex<Vec<async_channel::Sender<()>>>,
}

impl Fake {
    fn with(offered: bool, opens: Opens) -> Arc<Self> {
        let fake = Self::default();
        *fake.now.lock().unwrap() = Replacement {
            offered,
            opens,
            change: None,
            way_back: "reg delete".into(),
        };
        Arc::new(fake)
    }

    fn change(&self, change: impl FnOnce(&mut Replacement)) {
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

impl ReplacementControl for Fake {
    fn now(&self) -> Replacement {
        self.now.lock().unwrap().clone()
    }

    fn subscribe(&self) -> async_channel::Receiver<()> {
        let (sender, receiver) = async_channel::bounded(1);
        self.wake.lock().unwrap().push(sender);
        receiver
    }

    fn look(&self) {
        self.called("look");
    }

    fn set(&self, on: bool) {
        self.called(&format!("set {on}"));
        self.change(|now| now.change = Some(Change::Running));
    }

    fn open_task_manager(&self) {
        self.called("open");
    }
}

fn settings(
    fake: Arc<Fake>,
    cx: &mut TestAppContext,
) -> (Entity<MainView>, &mut VisualTestContext) {
    cx.update(gpui_kit::init);
    // Enter and Esc.
    cx.update(crate::init);
    let history = Arc::new(NoFile::default());
    let updates = Arc::new(crate::NoUpdates);
    let (view, cx, _) = open_parts(
        sim(Story::Calm),
        history,
        Arc::new(NoAdmin),
        fake,
        updates,
        cx,
    );
    // The group is the last one of the page.
    cx.simulate_resize(size(px(1120.), px(1800.)));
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
    view.read_with(cx, |view, _| view.replacement_ask)
}

#[gpui_kit::test]
fn tasklumen_takes_the_place_only_after_the_question(cx: &mut TestAppContext) {
    let fake = Fake::with(true, Opens::TaskManager);
    let (view, cx) = settings(fake.clone(), cx);
    // Settings has read it again after its first frame.
    assert_eq!(fake.calls(), ["look"]);

    press("settings-instead", cx);
    assert!(asks(&view, cx));
    assert!(cx.debug_bounds("instead-go").is_some());
    // Enter is "Cancel", and so is Esc.
    cx.simulate_keystrokes("enter");
    draw(cx);
    assert!(!asks(&view, cx));
    press("settings-instead", cx);
    cx.simulate_keystrokes("escape");
    draw(cx);
    assert!(!asks(&view, cx));
    press("settings-instead", cx);
    press("instead-cancel", cx);
    assert!(!asks(&view, cx));
    assert_eq!(fake.calls(), ["look"]);

    press("settings-instead", cx);
    press("instead-go", cx);
    assert!(!asks(&view, cx));
    assert_eq!(fake.calls(), ["look", "set true"]);
    // While setup is at work, the switch cannot be pressed.
    press("settings-instead", cx);
    assert!(!asks(&view, cx));
    assert_eq!(fake.calls(), ["look", "set true"]);

    // Setup has turned it on. Turning it off needs no question.
    fake.change(|now| {
        now.opens = Opens::Tasklumen;
        now.change = None;
    });
    draw(cx);
    press("settings-instead", cx);
    assert!(!asks(&view, cx));
    assert_eq!(fake.calls(), ["look", "set true", "set false"]);

    press("settings-own-open", cx);
    assert_eq!(fake.calls().last().map(String::as_str), Some("open"));
}

#[gpui_kit::test]
fn a_copy_that_is_not_installed_offers_only_windows_task_manager(cx: &mut TestAppContext) {
    let fake = Fake::with(false, Opens::TaskManager);
    let (view, cx) = settings(fake.clone(), cx);
    press("settings-instead", cx);
    assert!(!asks(&view, cx));
    assert_eq!(fake.calls(), ["look"]);
    press("settings-own-open", cx);
    assert_eq!(fake.calls(), ["look", "open"]);
}

#[gpui_kit::test]
fn each_visit_to_settings_reads_it_again(cx: &mut TestAppContext) {
    let fake = Fake::with(true, Opens::TaskManager);
    let (view, cx) = settings(fake.clone(), cx);
    draw(cx);
    assert_eq!(fake.calls(), ["look"]);
    for page in [Page::Processes, Page::Settings] {
        cx.update(|window, cx| view.update(cx, |view, cx| view.go_to(page, window, cx)));
        draw(cx);
    }
    assert_eq!(fake.calls(), ["look", "look"]);
}

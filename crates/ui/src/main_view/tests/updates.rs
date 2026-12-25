//! The group Updates in Settings: the answer of the user, the button that asks at once, the install
//! of a newer version, and the page of the releases.

use super::{draw, open_parts, sim};
use crate::{
    Found, Install, Installer, NoAdmin, NoReplacement, NotInstalled, Page, Updates, UpdatesControl,
    main_view::MainView,
};
use gpui_kit::{Entity, Modifiers, TestAppContext, VisualTestContext, px, size};
use std::sync::{Arc, Mutex};
use tasklumen_core::history::NoFile;
use tasklumen_core::sim::Story;

/// Does what the window asks for only in words.
#[derive(Debug, Default)]
struct Fake {
    now: Mutex<Updates>,
    calls: Mutex<Vec<String>>,
    wake: Mutex<Vec<async_channel::Sender<()>>>,
}

impl Fake {
    fn with(allowed: Option<bool>, found: Found) -> Arc<Self> {
        let fake = Self::default();
        *fake.now.lock().unwrap() = Updates {
            allowed,
            found,
            ..Updates::default()
        };
        Arc::new(fake)
    }

    fn change(&self, change: impl FnOnce(&mut Updates)) {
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

impl UpdatesControl for Fake {
    fn now(&self) -> Updates {
        self.now.lock().unwrap().clone()
    }

    fn subscribe(&self) -> async_channel::Receiver<()> {
        let (sender, receiver) = async_channel::bounded(1);
        self.wake.lock().unwrap().push(sender);
        receiver
    }

    fn allow(&self, on: bool) {
        self.called(&format!("allow {on}"));
        self.change(|now| now.allowed = Some(on));
    }

    fn check(&self) {
        self.called("check");
        self.change(|now| now.found = Found::Asking);
    }

    fn open_releases(&self) {
        self.called("open");
    }

    fn install(&self) {
        self.called("install");
        self.change(|now| now.install = Some(Install::Downloading { percent: 0 }));
    }

    fn cancel(&self) {
        self.called("cancel");
        self.change(|now| now.install = None);
    }
}

fn settings(
    fake: Arc<Fake>,
    cx: &mut TestAppContext,
) -> (Entity<MainView>, &mut VisualTestContext) {
    cx.update(gpui_kit::init);
    let history = Arc::new(NoFile::default());
    let replacement = Arc::new(NoReplacement);
    let (view, cx, _) = open_parts(
        sim(Story::Calm),
        history,
        Arc::new(NoAdmin),
        replacement,
        fake,
        cx,
    );
    // The group is the last one of the page.
    cx.simulate_resize(size(px(1120.), px(2700.)));
    cx.update(|window, cx| view.update(cx, |view, cx| view.go_to(Page::Settings, window, cx)));
    draw(cx);
    (view, cx)
}

fn press(what: &'static str, cx: &mut VisualTestContext) {
    let bounds = cx.debug_bounds(what).unwrap_or_else(|| panic!("no {what}"));
    cx.simulate_click(bounds.center(), Modifiers::default());
    draw(cx);
}

#[gpui_kit::test]
fn the_switch_gives_the_answer_and_the_button_asks_at_once(cx: &mut TestAppContext) {
    let fake = Fake::with(None, Found::Nothing);
    let (_view, cx) = settings(fake.clone(), cx);
    // Nobody has answered, so nothing can be asked.
    assert!(cx.debug_bounds("settings-updates-now").is_none());
    press("settings-updates-check", cx);
    assert_eq!(fake.calls(), ["allow true"]);

    press("settings-updates-now", cx);
    assert_eq!(fake.calls(), ["allow true", "check"]);
    // While it asks, the button is gone.
    assert!(cx.debug_bounds("settings-updates-now").is_none());
    fake.change(|now| now.found = Found::Newest);
    draw(cx);
    assert!(cx.debug_bounds("settings-updates-now").is_some());

    press("settings-updates-check", cx);
    assert_eq!(fake.calls(), ["allow true", "check", "allow false"]);
    assert!(cx.debug_bounds("settings-updates-now").is_none());
}

#[gpui_kit::test]
fn a_version_without_keys_asks_nothing_but_shows_the_releases(cx: &mut TestAppContext) {
    let fake = Fake::with(Some(true), Found::NoKeys);
    let (_view, cx) = settings(fake.clone(), cx);
    assert!(cx.debug_bounds("settings-updates-now").is_none());
    press("settings-releases-open", cx);
    assert_eq!(fake.calls(), ["open"]);
}

#[gpui_kit::test]
fn install_downloads_and_hands_over_to_setup(cx: &mut TestAppContext) {
    let fake = Fake::with(Some(true), Found::Newer("0.1.0-beta.9".into()));
    let (_view, cx) = settings(fake.clone(), cx);
    // This copy does not install itself: setup on the releases page does.
    assert!(cx.debug_bounds("settings-update-install").is_none());
    fake.change(|now| now.installs = Some(Installer::Setup));
    draw(cx);

    press("settings-update-install", cx);
    assert_eq!(fake.calls(), ["install"]);
    assert!(cx.debug_bounds("settings-update-install").is_none());
    // No new check in the middle of it.
    assert!(cx.debug_bounds("settings-updates-now").is_none());
    press("settings-update-cancel", cx);
    assert_eq!(fake.calls(), ["install", "cancel"]);

    press("settings-update-install", cx);
    fake.change(|now| now.install = Some(Install::Setup));
    draw(cx);
    assert!(cx.debug_bounds("settings-update-install").is_none());
    assert!(cx.debug_bounds("settings-update-cancel").is_none());
    // Nobody approved: it can be tried again.
    fake.change(|now| now.install = Some(Install::Failed(NotInstalled::Setup)));
    draw(cx);
    press("settings-update-install", cx);
    assert_eq!(fake.calls(), ["install", "cancel", "install", "install"]);
}

//! Start, Stop and Restart on Services, with a control that stands for the service of Tasklumen.

use super::{draw, open_all, run_until, sim};
use crate::{
    Admin, AdminControl, Ask, Check, Failure, Grant, Missing, NoAdmin, Outcome, Page, ServiceOp,
    Target, Warning, Work, main_view::MainView,
};
use gpui_kit::{Entity, KeyUpEvent, Keystroke, Modifiers, TestAppContext, VisualTestContext, px};
use std::sync::{Arc, Mutex};
use tasklumen_core::{
    history::NoFile,
    model::{ProbeSource as _, ServiceState},
    sim::Story,
};

/// Does what the window asks for only in words, and says what the test wants.
#[derive(Debug, Default)]
pub(super) struct Fake {
    now: Mutex<Admin>,
    calls: Mutex<Vec<String>>,
    wake: Mutex<Vec<async_channel::Sender<()>>>,
}

impl Fake {
    fn with(admin: Admin) -> Arc<Self> {
        let fake = Self::default();
        *fake.now.lock().unwrap() = admin;
        Arc::new(fake)
    }

    pub(super) fn set(&self, change: impl FnOnce(&mut Admin)) {
        change(&mut self.now.lock().unwrap());
        for wake in self.wake.lock().unwrap().iter() {
            let _ = wake.try_send(());
        }
    }

    pub(super) fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }

    fn called(&self, call: String) {
        self.calls.lock().unwrap().push(call);
    }
}

impl AdminControl for Fake {
    fn now(&self) -> Admin {
        self.now.lock().unwrap().clone()
    }

    fn subscribe(&self) -> async_channel::Receiver<()> {
        let (sender, receiver) = async_channel::bounded(1);
        self.wake.lock().unwrap().push(sender);
        receiver
    }

    fn look(&self) {
        self.called("look".into());
    }

    fn ask(&self, ask: Ask) {
        let op = match &ask {
            Ask::Service { op, .. } => format!("{op:?}"),
            Ask::Startup { on, .. } => format!("Switch {on}"),
        };
        self.called(format!("ask {op} {}", ask.name()));
        self.set(|admin| admin.work = Work::Asking(ask));
    }

    fn commit(&self) {
        self.called("commit".into());
    }

    fn cancel(&self) {
        self.called("cancel".into());
        self.set(|admin| admin.work = Work::Idle);
    }

    fn give_up(&self) {
        self.called("give up".into());
        self.set(|admin| admin.grant = Grant::None);
    }
}

/// Services of a simulated PC, with a running service selected: its name for people.
pub(super) fn services(
    admin: Arc<dyn AdminControl>,
    cx: &mut TestAppContext,
) -> (Entity<MainView>, &mut VisualTestContext, String) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::CpuHog);
    run_until(&source, 40);
    let (view, cx, _) = open_all(source.clone(), Arc::new(NoFile::default()), admin, cx);
    cx.simulate_resize(gpui_kit::size(px(1120.), px(760.)));
    let snapshot = source.latest().unwrap();
    let all = snapshot.services.data.value().unwrap();
    let running = all
        .iter()
        .find(|service| service.state == ServiceState::Running)
        .unwrap();
    let (key, name) = (running.name.clone(), running.display_name.to_string());
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_page(Page::Services, window, cx);
            view.service = Some(key);
        });
    });
    draw(cx);
    draw(cx);
    (view, cx, name)
}

fn click(what: &'static str, cx: &mut VisualTestContext) {
    let bounds = cx.debug_bounds(what).unwrap_or_else(|| panic!("no {what}"));
    cx.simulate_click(bounds.center(), Modifiers::default());
    draw(cx);
}

fn press(key: &'static str, cx: &mut VisualTestContext) {
    cx.simulate_keystrokes(key);
    draw(cx);
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse(key).unwrap(),
    });
    draw(cx);
}

pub(super) fn plan(name: &str, others: &[&str]) -> Work {
    let mut targets: Vec<Target> = others
        .iter()
        .map(|other| Target {
            name: (*other).into(),
            check: Check::Ok,
        })
        .collect();
    targets.push(Target {
        name: name.into(),
        check: Check::Warn(Warning::HasDependents),
    });
    let ask = Ask::Service {
        key: "key".into(),
        name: name.into(),
        op: ServiceOp::Stop,
    };
    Work::Plan { ask, targets }
}

fn work(view: &Entity<MainView>, cx: &mut VisualTestContext) -> Work {
    view.read_with(cx, |view, _| view.admin_now.work.clone())
}

#[gpui_kit::test]
fn windows_is_asked_only_after_the_window_has_said_why(cx: &mut TestAppContext) {
    let fake = Arc::new(Fake::default());
    let (view, cx, name) = services(fake.clone(), cx);
    // The page has asked, after its first frame, whether there is a service.
    assert_eq!(fake.calls(), ["look"]);
    // Stopped is not running, so Start does nothing.
    click("service-start", cx);
    assert!(cx.debug_bounds("admin-explain-go").is_none());

    click("service-stop", cx);
    assert!(cx.debug_bounds("admin-explain-go").is_some());
    assert_eq!(fake.calls(), ["look"]);
    // Esc changes nothing.
    press("escape", cx);
    assert!(cx.debug_bounds("admin-explain-go").is_none());
    assert_eq!(fake.calls(), ["look"]);

    click("service-stop", cx);
    click("admin-explain-go", cx);
    assert_eq!(
        fake.calls(),
        ["look".to_owned(), format!("ask Stop {name}")]
    );
    assert!(matches!(work(&view, cx), Work::Asking(_)));
    // While it is under way, nothing else can be asked.
    click("service-restart", cx);
    assert_eq!(fake.calls().len(), 2);
}

#[gpui_kit::test]
fn the_plan_is_shown_and_only_a_click_carries_it_out(cx: &mut TestAppContext) {
    let fake = Fake::with(Admin {
        grant: Grant::Active,
        ..Admin::default()
    });
    let (view, cx, name) = services(fake.clone(), cx);
    // An administrator has approved already: Windows is not asked again.
    click("service-stop", cx);
    assert!(cx.debug_bounds("admin-explain-go").is_none());
    assert_eq!(
        fake.calls(),
        ["look".to_owned(), format!("ask Stop {name}")]
    );

    fake.set(|admin| admin.work = plan(&name, &["Fax"]));
    draw(cx);
    assert!(cx.debug_bounds("admin-go").is_some());
    // Enter is "Cancel", so it changes nothing.
    press("enter", cx);
    assert_eq!(fake.calls().last().unwrap(), "cancel");
    assert!(cx.debug_bounds("admin-go").is_none());

    fake.set(|admin| admin.work = plan(&name, &["Fax"]));
    draw(cx);
    click("admin-go", cx);
    assert_eq!(fake.calls().last().unwrap(), "commit");

    let results = vec![
        ("Fax".to_owned(), Outcome::Done),
        (name.clone(), Outcome::Done),
    ];
    let ask = Ask::Service {
        key: "key".into(),
        name: name.clone(),
        op: ServiceOp::Stop,
    };
    fake.set(|admin| admin.work = Work::Done { ask, results });
    draw(cx);
    assert!(matches!(work(&view, cx), Work::Done { .. }));
    assert!(cx.debug_bounds("admin-go").is_none());
}

#[gpui_kit::test]
fn the_shield_stays_until_the_approval_is_given_back(cx: &mut TestAppContext) {
    let fake = Arc::new(Fake::default());
    let (_, cx, _) = services(fake.clone(), cx);
    assert!(cx.debug_bounds("admin-give-up").is_none());
    fake.set(|admin| admin.grant = Grant::Active);
    draw(cx);
    assert!(cx.debug_bounds("admin-give-up").is_some());
    // Also on another page.
    press("ctrl-tab", cx);
    assert!(cx.debug_bounds("admin-give-up").is_some());
    // Locked, the approval waits; it is still there.
    fake.set(|admin| admin.grant = Grant::Paused);
    draw(cx);
    assert!(cx.debug_bounds("admin-give-up").is_some());
    click("admin-give-up", cx);
    assert_eq!(fake.calls().last().unwrap(), "give up");
    assert!(cx.debug_bounds("admin-give-up").is_none());
}

#[gpui_kit::test]
fn a_copy_without_the_service_has_nothing_to_press(cx: &mut TestAppContext) {
    for admin in [
        Arc::new(NoAdmin) as Arc<dyn AdminControl>,
        Fake::with(Admin {
            missing: Some(Missing::NotThisCopy),
            ..Admin::default()
        }),
    ] {
        let (view, cx, _) = services(admin, cx);
        for button in ["service-start", "service-stop", "service-restart"] {
            click(button, cx);
            assert!(cx.debug_bounds("admin-explain-go").is_none(), "{button}");
        }
        assert_eq!(work(&view, cx), Work::Idle);
    }
}

#[gpui_kit::test]
fn what_went_wrong_does_not_keep_the_next_try(cx: &mut TestAppContext) {
    let fake = Fake::with(Admin {
        grant: Grant::Active,
        ..Admin::default()
    });
    let (_, cx, name) = services(fake.clone(), cx);
    let ask = Ask::Service {
        key: "key".into(),
        name: name.clone(),
        op: ServiceOp::Stop,
    };
    let why = Failure::Expired;
    fake.set(|admin| admin.work = Work::Failed { ask, why });
    draw(cx);
    click("service-stop", cx);
    assert_eq!(fake.calls().last().unwrap(), &format!("ask Stop {name}"));
}

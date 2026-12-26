//! The switches of the page Startup apps.

use super::{draw, open, open_all, run_until, services::Fake, sim};
use crate::{AdminControl as _, Ask, Outcome, Page, Work, main_view::MainView, startup_apps};
use gpui_kit::{Entity, Modifiers, TestAppContext, VisualTestContext, px};
use std::sync::Arc;
use tasklumen_core::{
    history::NoFile,
    model::{Consumer, Found, ProbeSource as _, Query, StartupItem, StartupSource},
    sim::{SimProbe, Story},
};

/// The page of a simulated PC, with its list.
pub(super) fn startup(
    cx: &mut TestAppContext,
) -> (Arc<SimProbe>, Entity<MainView>, &mut VisualTestContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::Calm);
    run_until(&source, 5);
    let (view, cx, _) = open(source.clone(), cx);
    cx.simulate_resize(gpui_kit::size(px(1120.), px(1200.)));
    show(Page::Startup, &source, &view, cx);
    (source, view, cx)
}

pub(super) fn show(
    page: Page,
    source: &SimProbe,
    view: &Entity<MainView>,
    cx: &mut VisualTestContext,
) {
    cx.update(|window, cx| view.update(cx, |view, cx| view.open_page(page, window, cx)));
    run_until(source, 6);
    cx.update(|_, cx| view.update(cx, |view, _| view.take_answers()));
    draw(cx);
}

/// What the PC itself says, not the page.
fn on_the_pc(source: &SimProbe) -> Vec<StartupItem> {
    let id = source.request(Consumer::Window, Query::StartupItems);
    run_until(source, 7);
    match source.take(id).unwrap().result.unwrap() {
        Found::Startup(items) => items,
        other => panic!("{other:?}"),
    }
}

fn is_on(source: &SimProbe, name: &str) -> bool {
    let items = on_the_pc(source);
    let item = items.iter().find(|item| *item.name == *name).unwrap();
    *item.enabled.value().unwrap()
}

fn click_switch(name: &str, cx: &mut VisualTestContext) {
    let what = format!("startup-switch-{name}").leak();
    let bounds = cx.debug_bounds(what).unwrap();
    cx.simulate_click(bounds.center(), Modifiers::default());
    draw(cx);
}

#[gpui_kit::test]
fn a_click_on_the_switch_and_the_space_bar_switch_the_entry(cx: &mut TestAppContext) {
    let (source, view, cx) = startup(cx);
    let items = on_the_pc(&source);
    let mut own = items.iter().filter(|item| item.source.is_of_the_user());
    let item = own.find(|item| item.enabled.value() == Some(&true));
    let item = item.expect("an entry of the user that starts");
    let order = |view: &MainView| startup_apps::keys(&view.startup, &view.texts);
    let before = view.read_with(cx, |view, _| order(view));

    click_switch(&item.name, cx);
    assert!(!is_on(&source, &item.name));
    view.read_with(cx, |view, _| {
        // Its row is selected and has not moved.
        assert_eq!(view.startup.selected, Some(startup_apps::key(item)));
        assert_eq!(order(view), before);
        assert_eq!(view.startup.note, None);
    });
    cx.simulate_keystrokes("space");
    assert!(is_on(&source, &item.name));
    cx.simulate_keystrokes("space");
    assert!(!is_on(&source, &item.name));

    // Opened again, the row is with those that do not start.
    show(Page::Now, &source, &view, cx);
    show(Page::Startup, &source, &view, cx);
    view.read_with(cx, |view, _| {
        assert!(view.startup.switched.is_empty());
        assert_ne!(order(view), before);
    });
}

#[gpui_kit::test]
fn a_locked_switch_does_nothing(cx: &mut TestAppContext) {
    let (source, view, cx) = startup(cx);
    let before = on_the_pc(&source);
    let locked: Vec<_> = before
        .iter()
        .filter(|item| !item.source.is_of_the_user())
        .collect();
    assert!(!locked.is_empty());
    for item in locked {
        click_switch(&item.name, cx);
        view.read_with(cx, |view, _| assert_eq!(view.startup.note, None));
        // The keyboard gets the reason as a line.
        cx.simulate_keystrokes("space");
        cx.update(|_, cx| {
            view.update(cx, |view, cx| {
                cx.notify();
                let why = view.startup.note.take();
                assert_eq!(
                    why,
                    view.startup
                        .why_locked(&startup_apps::key(item), &view.texts)
                );
                assert!(why.is_some());
            });
        });
        draw(cx);
    }
    assert_eq!(on_the_pc(&source), before);
    view.read_with(cx, |view, _| assert!(view.startup.switched.is_empty()));
}

#[gpui_kit::test]
fn the_rows_keep_their_place_and_their_height(cx: &mut TestAppContext) {
    let (_, view, cx) = startup(cx);
    let names = view.read_with(cx, |view, _| {
        match startup_apps::page(&view.startup, &view.texts) {
            startup_apps::Page::Table { mut groups, .. } => groups.remove(0).rows,
            _ => panic!("a table"),
        }
    });
    let places = |cx: &mut VisualTestContext| {
        [0, 1].map(|at| {
            let what = format!("startup-switch-{}", names[at].name).leak();
            f32::from(cx.debug_bounds(what).unwrap().center().y)
        })
    };
    let before = places(cx);
    assert_eq!(before[1] - before[0], 32.);
    // A line about the last switch comes and goes, perhaps between two clicks.
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.startup.note = Some("It could not be switched.".into());
            cx.notify();
        });
    });
    draw(cx);
    assert_eq!(places(cx), before);
    // In a small window the list scrolls.
    cx.simulate_resize(gpui_kit::size(px(720.), px(480.)));
    draw(cx);
    let small = places(cx);
    assert_eq!(small[1] - small[0], 32.);
}

#[gpui_kit::test]
fn an_entry_that_is_gone_says_so_and_its_switch_does_not_move(cx: &mut TestAppContext) {
    let (source, view, cx) = startup(cx);
    let items = on_the_pc(&source);
    let mut own = items.iter().filter(|item| item.source.is_of_the_user());
    let mut gone = own.next().expect("an entry of the user").clone();
    gone.entry = "Gone".into();
    gone.name = "Gone".into();
    let key = startup_apps::key(&gone);
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.startup.items = Some(Ok(vec![gone]));
            cx.notify();
        });
    });
    draw(cx);
    click_switch("Gone", cx);
    view.read_with(cx, |view, _| {
        let note = view.startup.note.as_deref().unwrap();
        assert!(note.starts_with("Gone is not in the list"), "{note}");
        assert!(!view.startup.switched.contains_key(&key));
    });
}

#[gpui_kit::test]
fn an_app_of_every_user_is_switched_by_the_service(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::Calm);
    run_until(&source, 5);
    let fake = Arc::new(Fake::default());
    let history = Arc::new(NoFile::default());
    let (view, cx, _) = open_all(source.clone(), history, fake.clone(), cx);
    cx.simulate_resize(gpui_kit::size(px(1120.), px(1200.)));
    show(Page::Startup, &source, &view, cx);
    let items = on_the_pc(&source);
    let item = items
        .iter()
        .find(|item| {
            item.source == StartupSource::MachineRun && item.enabled.value() == Some(&true)
        })
        .expect("an app of every user that starts");
    assert_eq!(fake.calls(), ["look"]);

    // First the reason for the question of Windows, then the question.
    click_switch(&item.name, cx);
    let go = cx
        .debug_bounds("admin-explain-go")
        .expect("the explanation");
    cx.simulate_click(go.center(), Modifiers::default());
    draw(cx);
    assert_eq!(fake.calls()[1], format!("ask Switch false {}", item.name));
    let Work::Asking(ask) = fake.now().work else {
        panic!("asking");
    };
    assert_eq!(
        ask,
        Ask::Startup {
            key: startup_apps::key(item),
            name: item.name.to_string(),
            source: StartupSource::MachineRun,
            entry: item.entry.clone(),
            on: false,
        }
    );
    // The window changes nothing itself.
    assert!(is_on(&source, &item.name));

    let results = vec![(item.name.to_string(), Outcome::Done)];
    fake.set(|admin| admin.work = Work::Done { ask, results });
    draw(cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.startup.is_on(item), Some(false));
    });
    let line = format!("{} no longer starts with Windows.", item.name);
    let shown = view.read_with(cx, |view, _| {
        crate::admin::note(&view.admin_now, crate::admin::Kind::Startup, &view.texts)
    });
    assert_eq!(shown.as_deref(), Some(line.as_str()));
}

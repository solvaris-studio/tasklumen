//! What closes, ends or changes something does it to what the user saw and meant, also when the page
//! changes between the look and the press.

use super::{
    draw,
    keyboard::{go_to, press},
    now::now_after,
    open, open_all, run_until,
    services::{Fake, plan},
    sim,
};
use crate::{
    Page,
    main_view::{MainView, menu},
    now,
    palette::Does,
    processes,
};
use gpui_kit::{
    Entity, KeyUpEvent, Keystroke, Modifiers, MouseButton, Pixels, Point, TestAppContext,
    VisualTestContext, point, px,
};
use std::sync::Arc;
use tasklumen_core::{
    history::NoFile,
    model::{
        Actions as _, AppGroup, GroupId, ProbeSource as _, ProcList, ProcSnapshot, RowRef, Sec, Sig,
    },
    rules::ActionId,
    sim::{SimProbe, Story},
};
use tasklumen_i18n::Texts;

/// The apps that can be asked to close.
fn closable(source: &SimProbe) -> Vec<AppGroup> {
    let snapshot = source.latest().unwrap();
    let apps = snapshot.apps.data.value().unwrap();
    let found = apps.iter().filter(|app| app.closable == Sig::Value(true));
    found.cloned().collect()
}

fn hog(source: &SimProbe) -> GroupId {
    let texts = Texts::english();
    let apps = closable(source);
    let hog = apps
        .iter()
        .find(|app| texts.title(&app.title) == "Lanternfish Video");
    hog.unwrap().id
}

fn note(view: &Entity<MainView>, cx: &mut VisualTestContext) -> Option<String> {
    view.read_with(cx, |view, _| view.note.clone())
}

fn asks_to_end(view: &Entity<MainView>, cx: &mut VisualTestContext) -> bool {
    view.read_with(cx, |view, _| view.question.is_some())
}

fn center(what: &'static str, cx: &mut VisualTestContext) -> Point<Pixels> {
    let bounds = cx.debug_bounds(what);
    bounds.unwrap_or_else(|| panic!("no {what}")).center()
}

fn click(what: &'static str, cx: &mut VisualTestContext) {
    let at = center(what, cx);
    cx.simulate_click(at, Modifiers::default());
    draw(cx);
}

/// Processes with the hog selected, and the table with the keyboard.
fn on_the_hog(
    fake: Arc<Fake>,
    cx: &mut TestAppContext,
) -> (Arc<SimProbe>, Entity<MainView>, &mut VisualTestContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::CpuHog);
    run_until(&source, 40);
    let (view, cx, _) = open_all(source.clone(), Arc::new(NoFile::default()), fake, cx);
    cx.simulate_resize(gpui_kit::size(px(1120.), px(760.)));
    go_to(&view, Page::Processes, cx);
    let hog = hog(&source);
    view.update(cx, |view, cx| {
        view.select(Some(RowRef::App(hog)));
        cx.notify();
    });
    draw(cx);
    (source, view, cx)
}

#[gpui_kit::test]
fn a_question_of_a_page_that_was_left_does_not_take_the_enter_of_the_next(cx: &mut TestAppContext) {
    let fake = Arc::new(Fake::default());
    let (source, view, cx) = on_the_hog(fake.clone(), cx);
    press("delete", cx);
    assert!(asks_to_end(&view, cx));
    // The list of pages is not under the question.
    go_to(&view, Page::Services, cx);
    let key = {
        let snapshot = source.latest().unwrap();
        let services = snapshot.services.data.value().unwrap();
        let state = tasklumen_core::model::ServiceState::Running;
        let running = services.iter().find(|service| service.state == state);
        running.unwrap().name.clone()
    };
    view.update(cx, |view, cx| {
        view.service = Some(key);
        cx.notify();
    });
    draw(cx);
    click("service-stop", cx);
    assert!(cx.debug_bounds("admin-explain-go").is_some());
    press("enter", cx);
    assert_eq!(note(&view, cx), None, "the app was asked to close");
    assert!(fake.calls().iter().any(|call| call.starts_with("ask Stop")));

    // Nor does the question come back with its page.
    go_to(&view, Page::Processes, cx);
    assert!(!asks_to_end(&view, cx));
}

#[gpui_kit::test]
fn of_two_questions_the_one_on_top_has_the_answer(cx: &mut TestAppContext) {
    let fake = Arc::new(Fake::default());
    let (_, view, cx) = on_the_hog(fake.clone(), cx);
    // The plan for a service comes while another question is open.
    press("delete", cx);
    assert!(asks_to_end(&view, cx));
    fake.set(|admin| admin.work = plan("Print Spooler", &[]));
    cx.run_until_parked();
    draw(cx);
    press("enter", cx);
    assert_eq!(note(&view, cx), None, "the app was asked to close");
    assert_eq!(fake.calls().last().map(String::as_str), Some("cancel"));

    cx.update(|window, cx| view.update(cx, |view, cx| view.ask_to_stay(window, cx)));
    fake.set(|admin| admin.work = plan("Print Spooler", &[]));
    cx.run_until_parked();
    draw(cx);
    let cancels = |fake: &Fake| fake.calls().iter().filter(|call| *call == "cancel").count();
    let before = cancels(&fake);
    press("enter", cx);
    assert_eq!(cancels(&fake), before + 1);
    assert!(
        view.read_with(cx, |view, _| view.stay_ask),
        "it was answered"
    );
}

#[gpui_kit::test]
fn the_question_for_all_that_was_started_says_how_many_and_asks_nobody(cx: &mut TestAppContext) {
    let (source, view, cx) = on_the_hog(Arc::new(Fake::default()), cx);
    let apps = closable(&source);
    // An app with a window has started another one.
    let mut snapshot = (*source.latest().unwrap()).clone();
    let mut list = ProcList::from(snapshot.procs.get().unwrap().clone());
    let other = list.rows.iter_mut().find(|row| row.id == apps[1].lead);
    other.unwrap().parent = Some(apps[0].lead);
    snapshot.procs = Sec::new(snapshot.procs.at, ProcSnapshot::from(list));
    let offer = view.read_with(cx, |view, _| {
        view.offer(Some(&snapshot), RowRef::App(apps[0].id))
    });
    let offer = offer.unwrap();
    assert!(offer.target.closable);
    let tree = offer.tree.expect("the other one");
    assert!(tree.ids.contains(&apps[1].lead));
    let reason = processes::end_reason(&tree, &Texts::english());
    let count = format!("{} processes in all", tree.ids.len());
    assert!(reason.contains(&count), "{reason}");
    assert!(reason.contains("Unsaved work in them is lost."), "{reason}");
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.ask_before_end(tree, window, cx));
    });
    draw(cx);
    assert!(cx.debug_bounds("q-cancel").is_some());
    assert!(cx.debug_bounds("q-ask").is_none());
    press("enter", cx);
    assert!(!asks_to_end(&view, cx));
    assert_eq!(note(&view, cx), None);
    run_until(&source, 42);
    let still = closable(&source);
    assert!(
        apps.iter()
            .all(|app| still.iter().any(|now| now.id == app.id))
    );
}

/// The app that the button names has closed, and the button now leads to a page.
fn close_the_named(source: &SimProbe, view: &Entity<MainView>, cx: &mut VisualTestContext) {
    let button = now::block(source.latest().as_deref(), &Texts::english()).button;
    let app = button.unwrap().app;
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.carry_out_now(ActionId::AskToClose, app, window, cx);
        });
    });
    run_until(source, 42);
    draw(cx);
    draw(cx);
}

#[gpui_kit::test]
fn a_press_on_the_button_of_now_does_not_end_on_what_took_its_place(cx: &mut TestAppContext) {
    let none = Modifiers::default();
    let page = |view: &Entity<MainView>, cx: &mut VisualTestContext| {
        view.read_with(cx, |view, _| view.page)
    };
    let (source, view, cx) = now_after(Story::MemoryPressure, 40, cx);
    let at = center("now-button", cx);
    cx.simulate_mouse_down(at, MouseButton::Left, none);
    close_the_named(&source, &view, cx);
    let at = center("now-button", cx);
    cx.simulate_mouse_up(at, MouseButton::Left, none);
    draw(cx);
    assert_eq!(page(&view, cx), Page::Now);
    // A whole press on it does what it says.
    click("now-button", cx);
    assert_ne!(page(&view, cx), Page::Now);
}

#[gpui_kit::test]
fn enter_on_the_button_of_now_neither_and_the_keyboard_stays_on_it(cx: &mut TestAppContext) {
    let (source, view, cx) = now_after(Story::MemoryPressure, 40, cx);
    let button = view.read_with(cx, |view, _| view.now_focus[0].clone());
    cx.update(|window, cx| window.focus(&button, cx));
    draw(cx);
    cx.simulate_keystrokes("enter");
    close_the_named(&source, &view, cx);
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse("enter").unwrap(),
    });
    draw(cx);
    assert_eq!(view.read_with(cx, |view, _| view.page), Page::Now);
    assert_eq!(cx.update(|window, cx| window.focused(cx)), Some(button));
    press("enter", cx);
    assert_ne!(view.read_with(cx, |view, _| view.page), Page::Now);
}

/// The palette without a typed text offers to ask two apps to close; then the first one ends.
fn palette_of_two(
    end: impl FnOnce(&mut VisualTestContext),
    cx: &mut TestAppContext,
) -> (Entity<MainView>, &mut VisualTestContext, [GroupId; 2]) {
    let (source, view, cx) = on_the_hog(Arc::new(Fake::default()), cx);
    let apps = closable(&source);
    let [first, second] = [&apps[0], &apps[1]];
    view.update(cx, |view, _| {
        view.palette_last = vec![Does::AskToClose(first.id), Does::AskToClose(second.id)];
    });
    press("ctrl-k", cx);
    let offered = |cx: &mut VisualTestContext| {
        view.read_with(cx, |view, _| view.palette_entries()[0].does.clone())
    };
    assert_eq!(offered(cx), Does::AskToClose(first.id));
    end(cx);
    let _ = source.ask_to_close(&first.members);
    run_until(&source, 42);
    draw(cx);
    assert_eq!(offered(cx), Does::AskToClose(second.id));
    (view, cx, [first.id, second.id])
}

#[gpui_kit::test]
fn a_click_in_the_palette_does_not_end_on_the_command_of_another_app(cx: &mut TestAppContext) {
    let none = Modifiers::default();
    let press_first = |cx: &mut VisualTestContext| {
        let at = center("palette-entry-0", cx);
        cx.simulate_mouse_down(at, MouseButton::Left, none);
    };
    let (view, cx, _) = palette_of_two(press_first, cx);
    let at = center("palette-entry-0", cx);
    cx.simulate_mouse_up(at, MouseButton::Left, none);
    draw(cx);
    assert_eq!(note(&view, cx), None, "another app was asked to close");
}

#[gpui_kit::test]
fn enter_in_the_palette_does_nothing_once_the_chosen_command_has_gone(cx: &mut TestAppContext) {
    let (view, cx, [_, second]) = palette_of_two(|_| {}, cx);
    press("enter", cx);
    assert_eq!(note(&view, cx), None, "another app was asked to close");
    assert!(view.read_with(cx, |view, _| view.palette.is_some()));
    // Down chooses what stands there now.
    press("down", cx);
    let chosen = view.read_with(cx, |view, _| view.palette.as_ref().unwrap().does.clone());
    assert_eq!(chosen, Some(Does::AskToClose(second)));
    press("enter", cx);
    assert!(note(&view, cx).is_some_and(|note| note.starts_with("Asked.")));
}

/// Opens the menu of the selected row with the right button.
fn right_click(view: &Entity<MainView>, cx: &mut VisualTestContext) {
    let row = view.read_with(cx, |view, _| view.row_bounds.get()).unwrap();
    let at = point(row.left() + px(200.), row.center().y);
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
    draw(cx);
    assert!(view.read_with(cx, |view, _| view.menu.is_some()));
}

#[gpui_kit::test]
fn after_a_right_click_the_arrows_move_in_the_menu_and_not_the_row(cx: &mut TestAppContext) {
    let (source, view, cx) = on_the_hog(Arc::new(Fake::default()), cx);
    let hog = RowRef::App(hog(&source));
    right_click(&view, cx);
    press("down", cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.table.selected, Some(hog));
        let menu = view.menu.as_ref().unwrap();
        let entry = menu.chosen.and_then(menu::entry_at);
        assert_eq!(entry, Some(menu::Entry::Ask));
        assert_eq!(menu.offer.target.name, "Lanternfish Video");
    });
}

#[gpui_kit::test]
fn a_press_does_not_go_through_the_menu_of_a_row(cx: &mut TestAppContext) {
    let (source, view, cx) = on_the_hog(Arc::new(Fake::default()), cx);
    // A part of Windows cannot be asked to close, so the first entry is off.
    let windows = {
        let snapshot = source.latest().unwrap();
        let apps = snapshot.apps.data.value().unwrap();
        let shown = view.read_with(cx, |view, _| view.current_table()).unwrap();
        let rows = shown.rows.iter().filter_map(|row| match row.id {
            Some(RowRef::App(id)) => apps.group(id),
            _ => None,
        });
        let mut rows = rows.filter(|app| app.closable != Sig::Value(true));
        rows.next().expect("an app without a window").id
    };
    let app = RowRef::App(windows);
    cx.update(|window, cx| view.update(cx, |view, cx| view.show_app(windows, window, cx)));
    draw(cx);
    draw(cx);
    right_click(&view, cx);
    let (at, name) = view.read_with(cx, |view, _| {
        let offer = &view.menu.as_ref().unwrap().offer;
        assert!(!menu::Entry::Ask.enabled(offer));
        let row = view.row_bounds.get().unwrap();
        (row, offer.target.name.clone())
    });
    let off = center("menu-0", cx);
    assert!(!at.contains(&off), "another row lies under the entry");
    cx.simulate_click(off, Modifiers::default());
    draw(cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.table.selected, Some(app));
        let menu = view.menu.as_ref().expect("the menu is still open");
        assert_eq!(menu.offer.target.name, name);
    });
}

#[gpui_kit::test]
fn on_details_a_process_that_the_filter_hides_is_not_ended_or_copied(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::CpuHog);
    run_until(&source, 40);
    let (view, cx, _) = open(source.clone(), cx);
    cx.simulate_resize(gpui_kit::size(px(1120.), px(760.)));
    let lead = closable(&source)[0].lead;
    cx.update(|window, cx| view.update(cx, |view, cx| view.show_process(lead, window, cx)));
    draw(cx);
    view.update(cx, |view, cx| view.filter("zzqx".to_owned(), cx));
    draw(cx);
    press("delete", cx);
    assert!(!asks_to_end(&view, cx), "Delete");
    click("details-end", cx);
    assert!(!asks_to_end(&view, cx), "the button");
    press("ctrl-c", cx);
    assert!(cx.read_from_clipboard().is_none());

    view.update(cx, |view, cx| view.filter(String::new(), cx));
    draw(cx);
    press("delete", cx);
    assert!(asks_to_end(&view, cx));
}

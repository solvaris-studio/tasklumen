//! Names that somebody else chose, in the window: a question about them, and what is copied.

use super::{draw, open, run_until, save_file, sim};
use crate::foreign_names::{all_fit, renamed};
use crate::{MainView, Page, Started};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use std::sync::Arc;
use tasklumen_core::history::NoFile;
use tasklumen_core::model::{
    Answer, Consumer, Demand, ProbeSource, ProcId, Query, RequestId, RowRef, Snapshot, Statics,
};
use tasklumen_core::sim::{SimProbe, Story};
use tasklumen_i18n::Texts;

/// The simulated PC, on which every name is a trick.
struct Renamed(Arc<SimProbe>);

impl ProbeSource for Renamed {
    fn statics(&self) -> Arc<Statics> {
        self.0.statics()
    }

    fn latest(&self) -> Option<Arc<Snapshot>> {
        Some(Arc::new(renamed(&*self.0.latest()?)))
    }

    fn subscribe(&self, consumer: Consumer) -> async_channel::Receiver<()> {
        self.0.subscribe(consumer)
    }

    fn set_demand(&self, consumer: Consumer, demand: Demand) {
        self.0.set_demand(consumer, demand);
    }

    fn request(&self, consumer: Consumer, query: Query) -> RequestId {
        self.0.request(consumer, query)
    }

    fn take(&self, id: RequestId) -> Option<Answer> {
        self.0.take(id)
    }

    fn cancel(&self, id: RequestId) {
        self.0.cancel(id);
    }
}

/// An app with more than one process: the row of the app, and one of its processes.
fn an_app(source: &SimProbe) -> (RowRef, ProcId) {
    let snapshot = source.latest().unwrap();
    let apps = snapshot.apps.get().unwrap();
    let mut apps = apps.iter();
    let group = apps.find(|group| group.members.len() > 1).unwrap();
    (RowRef::App(group.id), group.lead)
}

/// The title of the open question, as the screen reader says it.
fn asked(view: &Entity<MainView>, row: RowRef, cx: &mut VisualTestContext) -> String {
    view.update(cx, |view, cx| {
        view.page = Page::Processes;
        let snapshot = view.latest();
        let target = crate::processes::target(snapshot.as_deref(), row, &view.texts);
        view.question = Some(target.expect("it runs"));
        cx.notify();
    });
    draw(cx);
    let json = cx.update(|window, _| window.debug_a11y_tree_json());
    let tree: serde_json::Value = serde_json::from_str(&json.expect("a tree")).unwrap();
    let mut nodes = tree["nodes"].as_object().unwrap().values();
    let alert = nodes.find(|node| node["aria"]["role"] == "AlertDialog");
    let title = &alert.expect("a question")["aria"]["label"];
    title.as_str().unwrap().to_owned()
}

#[gpui_kit::test]
fn the_question_about_one_process_shows_its_pid(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let source = sim(Story::MemoryPressure);
    let (view, cx, _) = open(source.clone(), cx);
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    run_until(&source, 40);
    let (app, id) = an_app(&source);
    let one = asked(&view, RowRef::Process(id), cx);
    assert!(one.ends_with(&format!(" (PID {})?", id.pid)), "{one}");
    // Several processes have several numbers.
    let all = asked(&view, app, cx);
    assert!(!all.contains("PID"), "{all}");
}

#[gpui_kit::test]
fn a_copied_process_is_one_line_with_its_pid(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::MemoryPressure);
    let started = Started {
        first_frame: Box::new(|| {}),
        settled: Box::new(|_| {}),
        page: Page::Now,
        utc_offset: || 0,
        save_file,
        tray: Arc::new(crate::NoTray::default()),
        speed: Arc::new(crate::NoSpeed::default()),
        assistants: Arc::new(crate::NoAssistants::default()),
        admin: Arc::new(crate::NoAdmin),
        replacement: Arc::new(crate::NoReplacement),
        updates: Arc::new(crate::NoUpdates),
    };
    let (names, actions) = (Arc::new(Renamed(source.clone())), source.clone());
    let (history, texts) = (Arc::new(NoFile::default()), Arc::new(Texts::english()));
    let (view, cx) = cx.add_window_view(|window, cx| {
        MainView::new(names, actions, history, texts, started, window, cx)
    });
    run_until(&source, 40);
    let (_, id) = an_app(&source);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.go_to(Page::Details, window, cx);
            view.details.selected = Some(id);
        });
    });
    draw(cx);
    cx.update(|window, cx| {
        let focus = view.read(cx).table_focus.clone();
        window.focus(&focus, cx);
    });
    cx.simulate_keystrokes("ctrl-c");
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    let copied = copied.expect("a copy");
    let parts: Vec<&str> = copied.split('\t').collect();
    assert_eq!(parts.len(), 2, "{copied:?}");
    assert_eq!(parts[1], id.pid.to_string());
    all_fit(parts);
}

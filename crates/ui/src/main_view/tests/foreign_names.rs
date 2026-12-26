//! Names that somebody else chose, in the window: a question about them, and what is copied.

use super::{Reports, draw, open, run_until, sim, started};
use crate::foreign_names::{all_fit, renamed};
use crate::{MainView, Page};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use std::sync::Arc;
use tasklumen_core::history::NoFile;
use tasklumen_core::model::{
    Answer, Consumer, Demand, ProbeSource, ProcId, ProcList, ProcSnapshot, Query, RequestId,
    RowRef, Sec, Snapshot, Statics,
};
use tasklumen_core::sim::{SimProbe, Story};
use tasklumen_i18n::Texts;

/// The simulated PC with other names.
struct Renamed(Arc<SimProbe>, fn(&Snapshot) -> Snapshot);

impl ProbeSource for Renamed {
    fn statics(&self) -> Arc<Statics> {
        self.0.statics()
    }

    fn latest(&self) -> Option<Arc<Snapshot>> {
        Some(Arc::new((self.1)(&*self.0.latest()?)))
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

/// What Ctrl+C on the page Details copies, and the PID of the process.
fn copied(names: Renamed, texts: Texts, cx: &mut TestAppContext) -> (String, u32) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = names.0.clone();
    let started = started(
        &Reports::default(),
        Arc::new(crate::NoAdmin),
        Arc::new(crate::NoReplacement),
        Arc::new(crate::NoUpdates),
    );
    let (names, actions) = (Arc::new(names), source.clone());
    let (history, texts) = (Arc::new(NoFile::default()), Arc::new(texts));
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
    (copied.expect("a copy"), id.pid)
}

#[gpui_kit::test]
fn a_copied_process_is_one_line_with_its_pid(cx: &mut TestAppContext) {
    let names = Renamed(sim(Story::MemoryPressure), renamed);
    let (copied, pid) = copied(names, Texts::english(), cx);
    let parts: Vec<&str> = copied.split('\t').collect();
    assert_eq!(parts.len(), 2, "{copied:?}");
    assert_eq!(parts[1], pid.to_string());
    all_fit(parts);
}

#[gpui_kit::test]
fn a_copied_process_has_no_marks_of_the_screen(cx: &mut TestAppContext) {
    // The words for such a name are ours, and in Hebrew they have marks of direction.
    let nothing = |snapshot: &Snapshot| {
        let mut snapshot = snapshot.clone();
        if let Some(procs) = snapshot.procs.get() {
            let mut list = ProcList::from(procs.clone());
            for row in &mut list.rows {
                row.name = "\u{200B}".into();
            }
            snapshot.procs = Sec::new(snapshot.procs.at, ProcSnapshot::from(list));
        }
        snapshot
    };
    let names = Renamed(sim(Story::MemoryPressure), nothing);
    let (copied, _) = copied(names, Texts::hebrew(), cx);
    assert!(copied.chars().any(char::is_alphabetic), "{copied:?}");
    assert!(!copied.contains(['\u{200E}', '\u{200F}']), "{copied:?}");
}

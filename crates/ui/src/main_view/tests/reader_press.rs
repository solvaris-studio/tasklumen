//! A press of a screen reader on what something else lies over: it does nothing, as a click there
//! would press the other. The reader keeps a control longer than the window shows it.

use super::{
    Reports,
    crash_reports::{Fake, REPORT},
    draw,
    keyboard::{go_to, press},
    now::now_after,
    reader::{in_front, nodes, told},
    sim, started,
};
use crate::{
    CrashChoice, NoAdmin, NoReplacement, NoUpdates, Page,
    main_view::{
        MainView, Started,
        reach::{Reach as _, for_tests::control},
    },
    processes,
    settings::Ask,
};
use gpui_kit::{
    AppContext as _, Bounds, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Render, StatefulInteractiveElement as _, Styled as _,
    TestAppContext, VisualTestContext, Window, div, point, px, size,
};
use std::sync::Arc;
use tasklumen_core::{
    history::{Deletion, Erasing, HistoryControl as _, MemStore, NoFile},
    model::ProbeSource as _,
    sim::Story,
};
use tasklumen_i18n::Texts;

/// The window, and under it a control that can stand below any button of a question.
struct Over {
    view: Entity<MainView>,
    at: Bounds<Pixels>,
    presses: usize,
    /// What a press on it opens.
    opens: Option<Open>,
}

impl Render for Over {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let under = div()
            .id("under")
            .absolute()
            .left(self.at.left())
            .top(self.at.top())
            .w(self.at.size.width)
            .h(self.at.size.height)
            .in_reach()
            .on_click(cx.listener(|this, _, window, cx| {
                this.presses += 1;
                if let Some(open) = this.opens {
                    this.view.update(cx, |view, cx| open(view, window, cx));
                }
            }));
        let view = self.view.clone();
        div().relative().size_full().child(under).child(view)
    }
}

type Open = fn(&mut MainView, &mut Window, &mut Context<MainView>);

fn open_over(
    fake: Arc<Fake>,
    cx: &mut TestAppContext,
) -> (Entity<Over>, Arc<NoFile>, &mut VisualTestContext) {
    cx.update(gpui_kit::init);
    cx.update(crate::init);
    let source = sim(Story::Calm);
    let history = Arc::new(NoFile::with_past(MemStore::with_past(source.past())));
    let started = Started {
        crash_reports: fake,
        ..started(
            &Reports::default(),
            Arc::new(NoAdmin),
            Arc::new(NoReplacement),
            Arc::new(NoUpdates),
        )
    };
    let (texts, kept) = (Arc::new(Texts::english()), history.clone());
    let (over, cx) = cx.add_window_view(|window, cx| {
        let view =
            cx.new(|cx| MainView::new(source.clone(), source, kept, texts, started, window, cx));
        Over {
            view,
            at: Bounds::default(),
            presses: 0,
            opens: None,
        }
    });
    cx.simulate_resize(size(px(1120.), px(760.)));
    draw(cx);
    (over, history, cx)
}

fn some_frames(cx: &mut VisualTestContext) {
    for _ in 0..6 {
        draw(cx);
    }
}

/// Every kind of question, with the button that must not be pressed by mistake.
const QUESTIONS: [(Open, &str); 7] = [
    (
        |view, window, cx| view.ask_about_history(Ask::Delete(Deletion::All), window, cx),
        "h-go",
    ),
    (
        |view, window, cx| view.ask_about_history(Ask::TurnOff, window, cx),
        "h-go",
    ),
    (
        |view, window, cx| {
            let target = processes::Target {
                name: "Lanternfish Video".into(),
                ids: Vec::new(),
                closable: true,
                windows: false,
                with_started: false,
            };
            // It lies over the page, not over the window.
            view.show(Page::Ports);
            view.ask_before_end(target, window, cx);
        },
        "q-end",
    ),
    (|view, window, cx| view.ask_to_stay(window, cx), "stay-quit"),
    (
        |view, window, cx| {
            view.show(Page::Settings);
            view.ask_replacement(window, cx);
        },
        "instead-go",
    ),
    (
        |view, window, cx| {
            let ask = crate::Ask::Service {
                key: "Spooler".into(),
                name: "Print Spooler".into(),
                op: crate::ServiceOp::Stop,
            };
            // As `press_admin` does on a PC with the service.
            view.admin_explain = Some(ask);
            window.focus(&view.question_focus, cx);
        },
        "admin-explain-go",
    ),
    // This one opens by itself, once real data has been on the screen.
    (
        |view, _, cx| {
            view.settled = None;
            cx.notify();
        },
        "crash-send",
    ),
];

#[gpui_kit::test]
fn a_press_on_what_a_question_covers_does_not_answer_it(cx: &mut TestAppContext) {
    let fake = Fake::with(true, CrashChoice::Ask);
    let (over, history, cx) = open_over(fake.clone(), cx);
    let view = over.read_with(cx, |over, _| over.view.clone());
    let asks = |cx: &mut VisualTestContext| view.read_with(cx, |view, _| view.asks());
    for (open, yes) in QUESTIONS {
        let ask = |cx: &mut VisualTestContext| {
            if yes == "crash-send" {
                fake.change(|now| now.question = Some(REPORT.into()));
                cx.run_until_parked();
            }
            cx.update(|window, cx| view.update(cx, |view, cx| open(view, window, cx)));
        };
        ask(cx);
        some_frames(cx);
        assert!(asks(cx), "{yes}");
        let button = cx.debug_bounds(yes).unwrap_or_else(|| panic!("no {yes}"));
        // Whole pixels, and a little larger, so that it is told from the button.
        let at = Bounds {
            origin: point(
                button.left().floor() - px(1.),
                button.top().floor() - px(1.),
            ),
            size: size(
                button.size.width.ceil() + px(2.),
                button.size.height.ceil() + px(2.),
            ),
        };
        over.update(cx, |over, cx| {
            over.at = at;
            cx.notify();
        });
        some_frames(cx);

        // Twice while the question is open.
        let under = control(at);
        for _ in 0..2 {
            cx.update(|window, _| under.press(window));
            some_frames(cx);
            assert!(asks(cx), "{yes} was pressed");
        }
        press("escape", cx);
        some_frames(cx);
        assert!(!asks(cx), "{yes}");

        // The question opens between the press and the frame that would bring it. The one about a
        // crash cannot: it comes with news from the disk, and so after a frame.
        if yes == "crash-send" {
            continue;
        }
        cx.update(|window, cx| {
            under.press(window);
            view.update(cx, |view, cx| open(view, window, cx));
        });
        some_frames(cx);
        assert!(asks(cx), "{yes} was pressed as it opened");
        press("escape", cx);
        some_frames(cx);
        assert!(!asks(cx), "{yes}");
        assert_eq!(over.read_with(cx, |over, _| over.presses), 0, "{yes}");
    }
    assert!(history.state().keep && history.state().erasing == Erasing::None);
    assert_eq!(fake.calls(), ["answer false"]);
}

#[gpui_kit::test]
fn the_second_press_does_not_answer_the_question_of_the_first(cx: &mut TestAppContext) {
    let (over, _, cx) = open_over(Fake::with(true, CrashChoice::Ask), cx);
    let view = over.read_with(cx, |over, _| over.view.clone());
    let asks = |cx: &mut VisualTestContext| view.read_with(cx, |view, _| view.asks());
    let (open, yes) = QUESTIONS[0];
    cx.update(|window, cx| view.update(cx, |view, cx| open(view, window, cx)));
    draw(cx);
    let button = cx.debug_bounds(yes).expect("the button");
    press("escape", cx);
    let at = Bounds {
        origin: point(
            button.left().floor() - px(1.),
            button.top().floor() - px(1.),
        ),
        size: size(px(80.), px(40.)),
    };
    over.update(cx, |over, cx| {
        (over.at, over.opens) = (at, Some(open));
        cx.notify();
    });
    some_frames(cx);
    let under = control(at);
    cx.update(|window, _| under.press(window));
    for _ in 0..6 {
        if asks(cx) {
            break;
        }
        draw(cx);
    }
    assert!(asks(cx), "nothing lay over it the first time");
    cx.update(|window, _| under.press(window));
    some_frames(cx);
    assert!(asks(cx), "the second press answered");
    assert_eq!(over.read_with(cx, |over, _| over.presses), 1);
}

#[gpui_kit::test]
fn a_press_does_not_go_through_the_palette(cx: &mut TestAppContext) {
    let (over, _, cx) = open_over(Fake::with(true, CrashChoice::Ask), cx);
    let view = over.read_with(cx, |over, _| over.view.clone());
    press("ctrl-k", cx);
    some_frames(cx);
    let entry = cx.debug_bounds("palette-entry-1").expect("an entry");
    let at = Bounds {
        origin: point(entry.left().floor(), entry.top().floor() - px(1.)),
        size: size(px(300.), px(40.)),
    };
    over.update(cx, |over, cx| {
        over.at = at;
        cx.notify();
    });
    some_frames(cx);
    let under = control(at);
    cx.update(|window, _| under.press(window));
    some_frames(cx);
    assert!(view.read_with(cx, |view, _| view.palette.is_some()));
    assert_eq!(view.read_with(cx, |view, _| view.page), Page::Now);
    assert_eq!(over.read_with(cx, |over, _| over.presses), 0);
}

#[gpui_kit::test]
fn a_word_of_the_sentence_leads_nowhere_under_a_question_or_the_palette(cx: &mut TestAppContext) {
    let (_, view, cx) = now_after(Story::MemoryPressure, 40, cx);
    in_front(cx);
    draw(cx);
    let page = |cx: &mut VisualTestContext| view.read_with(cx, |view, _| view.page);
    // It has no place for a click, so a reader calls the same as Enter does.
    let press_word = |cx: &mut VisualTestContext| {
        let word = view.read_with(cx, |view, _| view.word_focus[0].clone());
        cx.update(|window, cx| window.focus(&word, cx));
        press("enter", cx);
    };
    cx.update(|window, cx| view.update(cx, |view, cx| view.ask_to_stay(window, cx)));
    draw(cx);
    press_word(cx);
    assert_eq!(page(cx), Page::Now, "under a question");
    cx.update(|window, cx| view.update(cx, |view, cx| view.answer_stay(None, window, cx)));
    draw(cx);
    press("ctrl-k", cx);
    press_word(cx);
    assert_eq!(page(cx), Page::Now, "under the palette");
    cx.update(|window, cx| view.update(cx, |view, cx| view.close_palette(window, cx)));
    draw(cx);
    press_word(cx);
    assert_ne!(page(cx), Page::Now);
}

#[gpui_kit::test]
fn the_same_note_is_told_each_time_and_not_on_another_page(cx: &mut TestAppContext) {
    let (source, view, cx) = now_after(Story::CpuHog, 40, cx);
    in_front(cx);
    go_to(&view, Page::Processes, cx);
    draw(cx);
    let texts = Texts::english();
    let snapshot = source.latest();
    let target = snapshot.as_ref().and_then(|now| {
        let mut apps = now.apps.data.value()?.iter();
        let app = apps.find(|group| texts.title(&group.title) == "Lanternfish Video")?;
        let row = tasklumen_core::model::RowRef::App(app.id);
        processes::target(Some(now.as_ref()), row, &texts)
    });
    let target = target.expect("the app");
    let mut heard = Vec::new();
    for _ in 0..3 {
        view.update(cx, |view, cx| {
            view.ask_to_close(&target);
            cx.notify();
        });
        draw(cx);
        heard.push(told(&nodes(cx)).expect("what came of it"));
    }
    // The first time it is asked. After that it has no window any more, and that twice.
    assert_eq!(heard[1].trim_end(), heard[2].trim_end());
    assert_ne!(
        heard[1], heard[2],
        "other words, or the reader says nothing"
    );
    go_to(&view, Page::Settings, cx);
    draw(cx);
    assert_eq!(told(&nodes(cx)), None);
}

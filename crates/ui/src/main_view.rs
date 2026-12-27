use crate::direction::{Sides as _, h_flex};
use crate::{
    now, processes,
    theme::{self, Tokens},
};
use gpui_kit::{
    AppContext as _, Context, Entity, FocusHandle, FontWeight, HighlightStyle, Hsla,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, Role,
    StatefulInteractiveElement as _, Styled as _, Subscription, Task, UnderlineStyle,
    UniformListScrollHandle, Window, accesskit,
    component::{
        ActiveTheme as _,
        input::{InputEvent, InputState},
        v_flex,
    },
    div, px,
};
use marked::{Marked, marked};
use std::sync::Arc;
use tasklumen_core::history::HistoryControl;
pub use tasklumen_core::model::Page;
use tasklumen_core::model::{Actions, Consumer, GroupId, PerfView, ProbeSource, Speed};
use tasklumen_i18n::Texts;

/// Whether this is the demo in a browser. It has no dialogs for files, and its window has no buttons.
const IN_BROWSER: bool = cfg!(target_family = "wasm");

/// Why no file could be chosen: the words of the system, or in a browser those of the demo.
fn no_dialog(error: &impl ToString, texts: &Texts) -> String {
    match texts.text("demo-saves-nothing", &[]) {
        Some(text) if IN_BROWSER => text,
        _ => error.to_string(),
    }
}

/// What the app wants to hear about the start.
pub struct Started {
    /// Right after the first frame was handed to the screen.
    pub first_frame: Box<dyn FnOnce()>,
    /// Right after the gate frame of `contracts.md` 5.3, or after a frame that shows that one of its
    /// inputs cannot be read, so that it will never come.
    pub settled: Box<dyn FnOnce(Gate)>,
    /// The page that opens first.
    pub page: Page,
    /// Seconds from UTC to the time of this PC now, for the times that Users shows.
    pub utc_offset: fn() -> i64,
    /// Writes a file that the user chose, such as a copy of the history. The view itself writes
    /// nothing.
    pub save_file: fn(&std::path::Path, &[u8]) -> std::io::Result<()>,
    /// What the user chooses about the icon in the tray.
    pub tray: Arc<dyn crate::TrayControl>,
    /// How often the numbers change.
    pub speed: Arc<dyn crate::SpeedControl>,
    /// What AI assistants may read.
    pub assistants: Arc<dyn crate::AssistantsControl>,
    /// What needs an administrator: Start, Stop and Restart on Services.
    pub admin: Arc<dyn crate::AdminControl>,
    /// Whether Ctrl+Shift+Esc opens Tasklumen.
    pub replacement: Arc<dyn crate::ReplacementControl>,
    /// Whether Tasklumen asks for a new version, and what it found.
    pub updates: Arc<dyn crate::UpdatesControl>,
    /// What happens after a crash, and the report about the last one.
    pub crash_reports: Arc<dyn crate::CrashReportsControl>,
}

/// Why the start is settled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate {
    /// The real list of processes, processor and memory are on the screen.
    RealData,
    /// One of them cannot be read.
    Missing,
}

/// The content of the main window.
pub struct MainView {
    source: Arc<dyn ProbeSource>,
    texts: Arc<Texts>,
    first_frame: Option<Box<dyn FnOnce()>>,
    settled: Option<Box<dyn FnOnce(Gate)>>,
    page: Page,
    /// How the table on Processes is sorted, and what is selected and opened in it.
    table: processes::View,
    actions: Arc<dyn Actions>,
    /// The question before a task is ended (`system.md` 10.2).
    question: Option<processes::Target>,
    /// What came of the last action, under the commands.
    note: Option<String>,
    /// Who the note says was asked to close, and the app if that is all of it.
    asked: Option<(processes::Target, Option<GroupId>)>,
    /// What came of the click on the main button of Now.
    said: Option<now::Said>,
    /// The last new finding, and the words that the screen reader told of it.
    finding_told: Option<now::Told>,
    aloud: gpui_kit::SharedString,
    /// The table of what was measured for a finding of this rule is open, and where its line is.
    evidence: Option<tasklumen_core::rules::RuleId>,
    sure_bounds: menu::RowBounds,
    /// The search field in the title bar (`system.md` 5.2, 10.7).
    search: Entity<InputState>,
    /// Waits until the typing rests, then the field says its hits.
    search_rests: Option<Task<()>>,
    /// How many it found when they were last counted, "4 of 312".
    search_hits: Option<String>,
    /// The words with numbers that a screen reader has now, by their place on the page.
    heard: std::cell::RefCell<std::collections::HashMap<String, grid::Said>>,
    /// The window itself, so that its keys work before anything else has the focus.
    focus: FocusHandle,
    /// The table of Processes, for its keys.
    table_focus: FocusHandle,
    /// The list of pages, the devices on Performance, and the words in the sentence on Now.
    pages_focus: FocusHandle,
    devices_focus: FocusHandle,
    word_focus: [FocusHandle; stops::WORDS],
    /// The main button on Now and the link under it. They stay while what they do changes.
    now_focus: [FocusHandle; 2],
    /// The picture on Now, and the column that the arrows chose in it.
    picture_focus: FocusHandle,
    picture_at: usize,
    /// How far the page is scrolled, and whether the next frame brings the focus into view.
    page_scroll: gpui_kit::ScrollHandle,
    reveal: std::rc::Rc<stops::Reveal>,
    _focus_lost: Subscription,
    /// The stops of Settings that stay where a control goes.
    stops: settings::Stops,
    /// What the screen reader is told by itself, besides a new finding.
    news: heard::News,
    /// The question before a task is ended: Enter presses its main button.
    question_focus: FocusHandle,
    /// The menu of a row, while it is open, and its keys.
    menu: Option<menu::Open>,
    menu_focus: FocusHandle,
    /// Where the selected row was drawn last.
    row_bounds: menu::RowBounds,
    /// Keeps the row with the focus in view.
    scroll: UniformListScrollHandle,
    /// The last minute, for the charts of Performance (`system.md` 11.2). It goes on also while the
    /// window keeps its picture.
    recent: crate::performance::Recent,
    speeds: Arc<dyn crate::SpeedControl>,
    /// Only Settings looks at it.
    assistants: Arc<dyn crate::AssistantsControl>,
    /// The service of Tasklumen, what it does now, and the question before the question of Windows.
    admin: Arc<dyn crate::AdminControl>,
    admin_now: crate::Admin,
    admin_explain: Option<crate::Ask>,
    /// Whether Services has asked whether this copy has a service.
    admin_looked: std::cell::Cell<bool>,
    _admin: Task<()>,
    /// Whether Ctrl+Shift+Esc opens Tasklumen. Only Settings looks at it.
    replacement: Arc<dyn crate::ReplacementControl>,
    /// The question before it is turned on is open.
    replacement_ask: bool,
    /// Whether Settings has read it again since it was opened.
    replacement_looked: std::cell::Cell<bool>,
    _replacement: Task<()>,
    /// Whether Tasklumen asks for a new version. Only Settings shows it.
    updates: Arc<dyn crate::UpdatesControl>,
    _updates: Task<()>,
    /// What happens after a crash, and whether its question is open.
    crash_reports: Arc<dyn crate::CrashReportsControl>,
    crash_ask: bool,
    _crash_reports: Task<()>,
    /// The numbers stand still until the user goes on or the window closes.
    paused: bool,
    /// The speed that the source was told.
    told_speed: Option<Speed>,
    /// What the window shows at a slow speed. `None`: the newest snapshot.
    held: Option<crate::speed::Held>,
    /// The device that Performance opened last.
    last_perf: PerfView,
    /// The service selected on Services, by the name Windows uses.
    service: Option<Arc<str>>,
    service_scroll: UniformListScrollHandle,
    /// How Details is sorted, and the process selected in it.
    details: crate::details::View,
    details_scroll: UniformListScrollHandle,
    /// The first row of Details on the screen when the demand was made.
    details_top: usize,
    /// Who is selected and opened on Users.
    users: crate::users::View,
    utc_offset: fn() -> i64,
    /// The list of Startup apps, asked for when the page opens.
    startup: crate::startup_apps::Asked,
    /// What App history shows, asked for when the page opens.
    app_history: crate::app_history::Asked,
    /// What Look back shows, asked for when the page opens.
    look_back: crate::look_back::Asked,
    /// The last hour on the calm page Now.
    now_hour: crate::look_back::Asked,
    /// How the last "Save a copy" went.
    copying: crate::settings::Copying,
    /// The choice of an app that is not to be recorded.
    picking: crate::settings::Picking,
    save_file: fn(&std::path::Path, &[u8]) -> std::io::Result<()>,
    /// "Record one minute". It goes with the window.
    minute: crate::minute::Minute,
    /// What Settings changes of the history, and what App history reads of it.
    history: Arc<dyn HistoryControl>,
    /// The question before history is deleted.
    history_ask: Option<crate::settings::Ask>,
    /// Whether this window says that a history is kept.
    told: first_run::Told,
    /// Not while the window is minimized.
    is_visible: bool,
    tray: Arc<dyn crate::TrayControl>,
    /// The question at the first close is open.
    stay_ask: bool,
    /// The command palette, while it is open, and its field (`system-pages.md` 2.7).
    palette: Option<crate::palette::Open>,
    /// Made the first time the palette opens: nothing of it is needed before the first frame.
    palette_field: Option<(Entity<InputState>, Subscription)>,
    palette_scroll: gpui_kit::ScrollHandle,
    /// The commands carried out last, newest first.
    palette_last: Vec<crate::palette::Does>,
    /// Where the focus goes back when the palette closes.
    palette_return: Option<FocusHandle>,
    /// What Find looks for, and its field, made when the page is first opened.
    find: crate::find::Asked,
    find_field: Option<(Entity<InputState>, Subscription)>,
    find_scroll: UniformListScrollHandle,
    _news: Task<()>,
    _search: Subscription,
}

/// The names under which the keys of the window, of a table and of a question are bound.
pub(crate) const KEYS: &str = "Tasklumen";
pub(crate) const TABLE: &str = "Table";
/// A table whose rows have a switch. Only there the space bar is not a letter for a search.
pub(crate) const SWITCHES: &str = "Table Switches";
pub(crate) const QUESTION: &str = "Question";
/// The list of pages, where the arrows open the page above or below.
pub(crate) const PAGES: &str = "Pages";
/// The columns of the picture on Now.
pub(crate) const COLUMNS: &str = "Columns";
pub(crate) use choices::CHOICES;
pub(crate) use menu::MENU;
pub(crate) use quick_view::QUICK;
pub use quick_view::{Goes, QUICK_WIDTH, QuickStarted, QuickView};
pub use widget::{Widget, WidgetSize, WidgetStarted};

/// What every window does first. Any of them can be the first one that opens.
fn begin<V: 'static>(texts: &Texts, window: &mut Window, cx: &mut Context<V>) {
    // Left or right to left as the texts read, not as the language of Windows: Hebrew texts from
    // right to left, English texts from left to right in any Windows.
    crate::direction::set(
        gpui_kit::base::LayoutDirection::from_locale(&texts.language()),
        cx,
    );
    // The face of the words, by the same texts: Hebrew, Japanese and Chinese have their own.
    crate::theme::Voice::of(&texts.language()).set();
    // Light or dark as chosen in Windows, also when that changes while the window is open.
    theme::follow(window, cx);
    cx.observe_window_appearance(window, |_, window, cx| {
        theme::follow(window, cx);
    })
    .detach();
}

impl MainView {
    pub fn new(
        source: Arc<dyn ProbeSource>,
        actions: Arc<dyn Actions>,
        history: Arc<dyn HistoryControl>,
        texts: Arc<Texts>,
        started: Started,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        begin(&texts, window, cx);
        cx.observe_window_visibility(window, |this, visibility, _, cx| {
            this.is_visible = visibility.is_visible();
            if this.look_for_first_run() {
                cx.notify();
            }
        })
        .detach();
        pages::measure_list(&texts, window);
        let news = source.subscribe(Consumer::Window);
        let news = cx.spawn(async move |this, cx| {
            // One message can stand for several changes: whoever draws looks at the latest.
            while news.recv().await.is_ok() {
                let shown = this.update(cx, |this, cx| {
                    let changed = this.take_news() | this.look_for_first_run();
                    this.take_answers();
                    this.take_find();
                    this.ask_app_history(cx);
                    this.ask_look(look_back::Look::Back, cx);
                    this.ask_look(look_back::Look::Hour, cx);
                    if changed || !this.shows_only_numbers() {
                        cx.notify();
                    }
                });
                if shown.is_err() {
                    break;
                }
            }
        });
        let replacing = started.replacement.subscribe();
        let replacement_news = cx.spawn_in(window, async move |this, cx| {
            while replacing.recv().await.is_ok() {
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        });
        let asking = started.updates.subscribe();
        let updates_news = cx.spawn_in(window, async move |this, cx| {
            while asking.recv().await.is_ok() {
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        });
        let crashes = started.crash_reports.subscribe();
        let crash_news = cx.spawn_in(window, async move |this, cx| {
            while crashes.recv().await.is_ok() {
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        });
        let changes = started.admin.subscribe();
        let admin_now = started.admin.now();
        let lacks = admin_now.missing;
        let admin_news = cx.spawn_in(window, async move |this, cx| {
            while changes.recv().await.is_ok() {
                if this
                    .update_in(cx, |this, window, cx| this.take_admin(window, cx))
                    .is_err()
                {
                    break;
                }
            }
        });
        let placeholder = texts.text("search", &[]).unwrap_or_default();
        let search = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(placeholder)
                .clean_on_escape()
        });
        let typed = cx.subscribe_in(&search, window, |this, search, event, _, cx| {
            if matches!(event, InputEvent::Change) {
                let value = search.read(cx).value().to_string();
                this.filter(value, cx);
            }
            // The reader says the field when it comes there, so the number is that of now.
            if matches!(event, InputEvent::Focus) {
                this.count_hits();
                cx.notify();
            }
        });
        let focus = cx.focus_handle();
        let stop = || cx.focus_handle().tab_index(0).tab_stop(true);
        let (table_focus, pages_focus, devices_focus) = (stop(), stop(), stop());
        let picture_focus = stop();
        let word_focus = std::array::from_fn(|_| stop());
        let now_focus = std::array::from_fn(|_| stop());
        let stops = settings::Stops::new(stop);
        // The content of the first page has the keyboard: on Processes the table.
        window.focus(
            if stops::has_rows(started.page) {
                &table_focus
            } else {
                &pages_focus
            },
            cx,
        );
        let mut recent = crate::performance::Recent::default();
        if let Some(snapshot) = source.latest() {
            recent.push(&snapshot);
        }
        let last_perf = match started.page {
            Page::Performance(view) => view,
            _ => PerfView::Cpu,
        };
        let mut view = Self {
            source,
            texts,
            first_frame: Some(started.first_frame),
            settled: Some(started.settled),
            page: started.page,
            table: processes::View::default(),
            actions,
            question: None,
            note: None,
            asked: None,
            said: None,
            finding_told: None,
            aloud: gpui_kit::SharedString::default(),
            evidence: None,
            sure_bounds: menu::RowBounds::default(),
            search,
            search_rests: None,
            search_hits: None,
            heard: std::cell::RefCell::default(),
            focus,
            table_focus,
            pages_focus,
            devices_focus,
            word_focus,
            now_focus,
            picture_focus,
            picture_at: 0,
            page_scroll: gpui_kit::ScrollHandle::new(),
            reveal: std::rc::Rc::default(),
            _focus_lost: cx.on_focus_lost(window, Self::focus_lost),
            stops,
            news: heard::News::default(),
            question_focus: cx.focus_handle(),
            menu: None,
            menu_focus: cx.focus_handle(),
            row_bounds: menu::RowBounds::default(),
            scroll: UniformListScrollHandle::new(),
            recent,
            speeds: started.speed,
            assistants: started.assistants,
            admin_now,
            admin: started.admin,
            admin_explain: None,
            admin_looked: std::cell::Cell::new(false),
            _admin: admin_news,
            replacement: started.replacement,
            replacement_ask: false,
            replacement_looked: std::cell::Cell::new(false),
            _replacement: replacement_news,
            updates: started.updates,
            _updates: updates_news,
            crash_reports: started.crash_reports,
            crash_ask: false,
            _crash_reports: crash_news,
            paused: false,
            told_speed: None,
            held: None,
            last_perf,
            service: None,
            service_scroll: UniformListScrollHandle::new(),
            details: crate::details::View::default(),
            details_scroll: UniformListScrollHandle::new(),
            details_top: 0,
            users: crate::users::View::default(),
            utc_offset: started.utc_offset,
            copying: crate::settings::Copying::Idle,
            picking: crate::settings::Picking::Closed,
            save_file: started.save_file,
            minute: crate::minute::Minute::default(),
            startup: crate::startup_apps::Asked {
                admin: lacks,
                ..crate::startup_apps::Asked::default()
            },
            app_history: crate::app_history::Asked::default(),
            look_back: crate::look_back::Asked::default(),
            now_hour: crate::look_back::Asked {
                range: 0,
                ..crate::look_back::Asked::default()
            },
            history,
            history_ask: None,
            told: first_run::Told::default(),
            is_visible: window.is_visible(),
            tray: started.tray,
            stay_ask: false,
            palette: None,
            palette_field: None,
            palette_scroll: gpui_kit::ScrollHandle::new(),
            palette_last: Vec::new(),
            palette_return: None,
            find: crate::find::Asked::default(),
            find_field: None,
            find_scroll: UniformListScrollHandle::new(),
            _news: news,
            _search: typed,
        };
        view.keep_speed();
        // The small window at the tray goes on.
        cx.on_release(|this, _| {
            let speed = this.speeds.speed();
            if this.told_speed != Some(speed) {
                this.source.set_update_speed(speed);
            }
        })
        .detach();
        view.demand();
        if view.page == Page::Startup {
            view.ask_startup();
        }
        view.app_history.wanted = true;
        view.ask_app_history(cx);
        view.look_back.wanted = true;
        view
    }
}

impl Render for MainView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.keep_menu(window, cx);
        self.keep_evidence();
        self.keep_crash_question(window, cx);
        // The window opened with this page.
        if self.page == Page::Ports && self.find_field.is_none() {
            self.enter_find(window, cx);
        }
        if self.page == Page::Details {
            self.follow_details_scroll();
        }
        let snapshot = self.latest();
        let snapshot = snapshot.as_deref();
        if let Some(report) = self.first_frame.take() {
            // The callback runs before the frame is presented. The task it starts runs after the
            // UI thread has finished with the frame.
            window.on_next_frame(move |_, cx| cx.spawn(async move |_| report()).detach());
        }
        let gate = snapshot.and_then(|snapshot| {
            if now::has_real_data(snapshot) {
                Some(Gate::RealData)
            } else if now::cannot_have_real_data(snapshot) {
                Some(Gate::Missing)
            } else {
                None
            }
        });
        if let Some(gate) = gate
            && let Some(settled) = self.settled.take()
        {
            window.on_next_frame(move |_, cx| cx.spawn(async move |_| settled(gate)).detach());
        }

        let aloud = self.aloud(snapshot, window);
        let palette = Tokens::get().now(cx.theme().mode.is_dark());
        theme::dress(&palette, cx);
        // The table is made once a frame: the page and the hits in the search field share it.
        let table = (self.page == Page::Processes)
            .then(|| processes::table(snapshot, &self.table, &self.texts))
            .flatten();
        let hits = match &table {
            Some(table) if self.table.filter.trim().is_empty() => None,
            Some(table) => Some(table.count.clone()),
            None => self.hits(snapshot),
        };
        let page = match self.page {
            Page::Processes => self
                .processes_page(snapshot, table, &palette, window, cx)
                .into_any_element(),
            Page::Performance(view) => self.performance_page(view, snapshot, &palette, window, cx),
            Page::Startup => self.startup_page(&palette, window, cx),
            Page::Users => self.users_page(snapshot, &palette, window, cx),
            Page::Details => self.details_page(snapshot, &palette, window, cx),
            Page::Services => self.services_page(snapshot, &palette, window, cx),
            Page::AppHistory => self.app_history_page(&palette, window, cx),
            Page::LookBack => self.look_back_page(&palette, window, cx),
            Page::Ports => self.find_page(snapshot, &palette, window, cx),
            Page::Settings => self.settings_page(&palette, window, cx),
            _ => self
                .now_page(snapshot, &palette, window, cx)
                .into_any_element(),
        };
        v_flex()
            .size_full()
            .key_context(KEYS)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &crate::Search, window, cx| {
                this.search
                    .update(cx, |search, cx| search.focus(window, cx));
            }))
            .on_action(cx.listener(Self::toggle_palette))
            .on_action(cx.listener(Self::measure_now))
            .on_action(cx.listener(Self::next_page))
            .on_action(cx.listener(Self::previous_page))
            .on_action(cx.listener(Self::cancel))
            .on_action(cx.listener(Self::next_stop))
            .on_action(cx.listener(Self::previous_stop))
            .on_action(cx.listener(|this, _: &crate::PageUp, _, cx| this.scroll_page(-0.9, cx)))
            .on_action(cx.listener(|this, _: &crate::PageDown, _, cx| this.scroll_page(0.9, cx)))
            .on_action(cx.listener(|this, _: &crate::Back, window, cx| {
                if !this.leave_find(window, cx) {
                    this.leave_look_back(window, cx);
                }
            }))
            .bg(palette.mica_flat)
            .text_color(palette.ink)
            .text_start()
            .child(self.title_bar(snapshot, hits, &palette, window, cx))
            .child(
                h_flex()
                    .relative()
                    .w_full()
                    .flex_1()
                    .min_h_0()
                    // The list of pages stands in the landmark of the navigation (`system.md` 15).
                    .child(
                        v_flex()
                            .id("navigation")
                            .role(Role::Navigation)
                            .h_full()
                            .flex_none()
                            .child(self.pages(&palette, window, cx)),
                    )
                    .child(
                        div()
                            .id("page")
                            // For the tests. A release build leaves it out.
                            .debug_selector(|| "page".to_owned())
                            .role(Role::Main)
                            .a11y_synthetic_children(move |tree| told_aloud(tree, aloud))
                            .relative()
                            .flex_1()
                            .h_full()
                            .overflow_hidden()
                            .bg(palette.layer)
                            .border_t_1()
                            .border_s(px(1.))
                            .border_color(palette.rule)
                            .rounded_ts(shapes::clip_radius(8.))
                            .capture_action(to_rows::<crate::Up>(cx))
                            .capture_action(to_rows::<crate::Down>(cx))
                            .capture_action(to_rows::<crate::First>(cx))
                            .capture_action(to_rows::<crate::Last>(cx))
                            .capture_action(to_rows::<crate::PageUp>(cx))
                            .capture_action(to_rows::<crate::PageDown>(cx))
                            .capture_action(to_rows::<crate::Open>(cx))
                            .capture_action(to_rows::<crate::Shut>(cx))
                            .child(stops::outside(&self.reveal))
                            .child(page)
                            .child(stops::reveal(&self.reveal, &self.page_scroll))
                            .children(
                                self.no_row_chosen()
                                    .then(|| stops::frame(&self.table_focus, &palette)),
                            ),
                    )
                    .children(self.crash_question(&palette, cx))
                    .children(self.stay_question(&palette, cx))
                    .children(self.admin_question(&palette, cx)),
            )
            .children(self.menu(&palette, cx))
            .children(self.palette_overlay(&palette, window, cx))
    }
}

/// The region that the screen reader tells by itself, once, when its words change (`system.md` 15).
/// It is not on the screen.
fn told_aloud(tree: &mut gpui_kit::A11ySubtreeBuilder, words: gpui_kit::SharedString) {
    let mut node = accesskit::Node::new(Role::Status);
    if !words.is_empty() {
        node.set_label(words.to_string());
    }
    node.set_live(accesskit::Live::Polite);
    tree.push_child(tree.synthetic_node_id("told"), node);
}

impl MainView {
    /// The words of a new finding for the screen reader, made only when one comes: numbers that
    /// change every second are never told again. Nothing is told while another window is active;
    /// the message of the tray does that. The rest of what is told is in [`heard`].
    fn aloud(
        &mut self,
        snapshot: Option<&tasklumen_core::model::Snapshot>,
        window: &Window,
    ) -> gpui_kit::SharedString {
        let mut words = self.news(window);
        let told = now::told(&now::verdict(snapshot));
        if told.is_some() && told != self.finding_told {
            self.finding_told = told;
            if window.is_a11y_active() && window.is_window_active() {
                words.insert(0, now::aloud(snapshot, &self.texts));
            }
        }
        // Words about a page that is gone would mislead whoever reads on to them.
        let stale = std::mem::take(&mut self.news.stale);
        if !words.is_empty() {
            self.say(words.join(" "));
        } else if stale {
            self.aloud = gpui_kit::SharedString::default();
        }
        self.aloud.clone()
    }

    /// The page on the screen.
    pub fn page(&self) -> Page {
        self.page
    }

    /// Opens a page that another program asked for, as if the user had chosen it in the list.
    pub fn go_to(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        self.open_page(page, window, cx);
    }
}

/// Before a key moves the row: the rows get the keyboard.
fn to_rows<A: gpui_kit::Action>(
    cx: &Context<MainView>,
) -> impl Fn(&A, &mut Window, &mut gpui_kit::App) + use<A> {
    let view = cx.weak_entity();
    move |_, window, cx| {
        let _ = view.update(cx, |this, cx| this.focus_rows(window, cx));
    }
}

/// One paragraph of the sentence. The subject, the word for a resource and the name of an app are
/// strong; a resource also has a thin line (`system.md` 7).
fn paragraph(spans: &[tasklumen_i18n::Span], strong: FontWeight, line: Hsla) -> Marked {
    lit_paragraph(spans, strong, line, None)
}

/// The same, with the line of the light under the lit words: `(colour, thickness)`.
fn lit_paragraph(
    spans: &[tasklumen_i18n::Span],
    strong: FontWeight,
    line: Hsla,
    light: Option<(Hsla, f32)>,
) -> Marked {
    let mut text = String::new();
    let mut highlights = Vec::new();
    for span in spans {
        let start = text.len();
        text.push_str(&span.text);
        if span.lit || span.res || span.app || span.strong {
            let underline = match (span.lit, light) {
                (true, Some((colour, thickness))) => Some(UnderlineStyle {
                    thickness: px(thickness),
                    color: Some(colour),
                    ..Default::default()
                }),
                _ => span.res.then(|| UnderlineStyle {
                    thickness: px(1.),
                    color: Some(line),
                    ..Default::default()
                }),
            };
            highlights.push((
                start..text.len(),
                HighlightStyle {
                    font_weight: Some(strong),
                    underline,
                    ..Default::default()
                },
            ));
        }
    }
    marked(text, highlights)
}

/// For the tests: the sentence as it stands on the screen.
#[cfg(test)]
fn sentence_of(view: &MainView) -> tasklumen_i18n::Sentence {
    now::sentence(view.latest().as_deref(), &view.texts)
}

mod admin;
mod app_history;
mod choices;
mod crash_reports;
mod details;
mod evidence;
mod find;
mod first_run;
mod grid;
mod heard;
mod keys;
mod look_back;
mod marked;
mod menu;
mod minute;
mod now_page;
mod pages;
mod palette;
mod performance;
mod quick_view;
mod reach;
mod services;
mod settings;
mod shapes;
mod speed;
mod startup_apps;
mod stops;
mod title_bar;
mod tray;
mod users;
mod widget;

#[cfg(test)]
mod tests;

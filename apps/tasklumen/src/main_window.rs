pub(crate) mod widget;

use crate::{
    admin,
    app::{Args, Source},
    history, instance,
    marks::{self, Mark},
    settings, startup, themes,
    tray::{self, Click, Spot},
};
use gpui_renderer_d3d11::{Rendering, rendering};
use serde_json::json;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};
use tasklumen_core::{
    history::{HistoryControl, MemStore, NoFile},
    model::{Actions, Consumer, Demand, Page, ProbeSource},
};
use tasklumen_ipc::{ids::Nonce, instance::Surface, win::instance::Instance};
use tasklumen_probe::{LiveProbe, StartInfo};
use tasklumen_ui::{
    AdminControl, AssistantsControl, CrashReportsControl, Goes, MainView, NoAdmin, NoAssistants,
    NoCrashReports, NoReplacement, NoSpeed, NoThemes, NoTray, NoUpdates, QUICK_WIDTH, QuickStarted,
    QuickView, ReplacementControl, SpeedControl, Started, Texts, ThemeControl, TrayControl,
    UpdatesControl,
    gpui_kit::{
        self, AnyWindowHandle, App, AppContext as _, AsyncApp, Bounds, Entity,
        GraphicalEnvironment, Keystroke, Task, TitlebarOptions, Window, WindowBounds, WindowId,
        WindowKind, WindowOptions, WindowingRequest, px, size,
    },
};

/// Whether this start is only for the icon in the tray: no window, and no graphics before the first
/// one opens.
pub(crate) fn only_tray(args: &Args) -> bool {
    args.tray && tray::wanted(args)
}

/// Opens the main window, or only puts the icon into the tray. Returns when the first window is open.
/// `instance` answers other programs once the start is settled.
pub(crate) async fn start(
    args: Args,
    probe: Source,
    instance: Option<Instance>,
    cx: &mut AsyncApp,
) -> anyhow::Result<()> {
    let is_the_one = instance.is_some();
    let (to_window, requests) = async_channel::unbounded();
    let pending = instance.map(|instance| instance::Pending::new(instance, to_window.clone()));
    let mut shell = Shell::new(args, probe, is_the_one);
    // The start is settled once (`contracts.md` 5.3). Only then may the probe do what would have
    // made the start slower; its own tests that write files wait for the settings. Then the
    // launcher hears that the window is there, the icon comes, other programs can reach this one, and
    // the history opens its file.
    shell.settle = {
        let (live, source, texts) = (
            shell.live.clone(),
            shell.source.clone(),
            shell.texts.clone(),
        );
        let (done, pending) = (Cell::new(false), RefCell::new(pending));
        let (keeps_history, has_icon) = (shell.keeps_history, shell.has_icon);
        let updates = shell.updates.clone();
        let crashes = shell.crashes.clone();
        Rc::new(move || {
            if done.replace(true) {
                return;
            }
            if let Some(live) = &live {
                live.settled(StartInfo::default());
            }
            if has_icon {
                tray::settled(source.clone(), texts.clone(), to_window.clone());
            }
            instance::settled(args.ready, pending.borrow_mut().take(), source.clone());
            if keeps_history || has_icon {
                themes::settled();
            }
            if keeps_history {
                history::settled(source.clone());
            }
            if let Some(updates) = &updates {
                updates.settled();
            }
            if let Some(crashes) = &crashes {
                crashes.settled();
            }
            #[cfg(feature = "fault-switches")]
            crate::faults::panic_after_start();
        })
    };
    let shell = Rc::new(shell);
    let closing = shell.clone();
    cx.update(|cx| {
        cx.on_window_closed(move |cx, window| closing.closed(window, cx))
            .detach();
    });
    if shell.has_icon {
        let (following, changes) = (shell.clone(), widget::changes());
        cx.spawn(async move |cx| following.follow_the_widget(changes, cx).await)
            .detach();
    }
    let changes = themes::changes();
    cx.spawn(async move |cx| {
        while changes.recv().await.is_ok() {
            cx.update(|cx| {
                themes::show();
                cx.refresh_windows();
            });
        }
    })
    .detach();
    themes::before_the_first_window();
    if only_tray(&args) && is_the_one {
        instance::set_surface(Surface::Hidden);
        history::set_window_open(false);
        (shell.settle)();
    } else {
        shell.open(args.page, None, cx).await?;
    }
    let answering = shell.clone();
    cx.spawn(async move |cx| {
        while let Ok(request) = requests.recv().await {
            answering.answer(request, cx).await;
        }
    })
    .detach();
    let Some((window, view)) = shell.window() else {
        return Ok(());
    };
    if let Some(keys) = args.demo_keys.filter(|_| args.demo.is_some()) {
        press(window, keys, cx).await;
    }
    if args.startup_bench {
        report(cx).await;
        cx.update(|cx| cx.quit());
    }
    if args.page_bench {
        page_bench(window, view, cx).await;
        cx.update(|cx| cx.quit());
    }
    Ok(())
}

/// What every window of this run is made of, and the one that is open now. While Tasklumen stays in
/// the tray there is none.
struct Shell {
    args: Args,
    live: Option<Arc<LiveProbe>>,
    source: Arc<dyn ProbeSource>,
    actions: Arc<dyn Actions>,
    history: Arc<dyn HistoryControl>,
    tray: Arc<dyn TrayControl>,
    speed: Arc<dyn SpeedControl>,
    assistants: Arc<dyn AssistantsControl>,
    themes: Arc<dyn ThemeControl>,
    admin: Arc<dyn AdminControl>,
    /// The connection to the service, which a demo does not have.
    service: Option<Arc<admin::Control>>,
    /// Whether Ctrl+Shift+Esc opens Tasklumen. A demo changes nothing on this PC.
    replacement: Arc<dyn ReplacementControl>,
    /// Whether a new version is out. Only the one Tasklumen of the user asks, never a demo.
    updates: Option<Arc<crate::updates::Control>>,
    /// The same for reports about crashes.
    crashes: Option<Arc<crate::crashes::Control>>,
    texts: Arc<Texts>,
    /// Only the one Tasklumen of the user writes the history (`contracts.md` C34) and has an icon.
    keeps_history: bool,
    has_icon: bool,
    settle: Rc<dyn Fn()>,
    window: RefCell<Option<(AnyWindowHandle, Entity<MainView>)>>,
    quick: Quick,
    widget: widget::Floating,
}

/// The small window at the icon in the tray.
#[derive(Default)]
struct Quick {
    window: Cell<Option<AnyWindowHandle>>,
    closed: Cell<Option<Instant>>,
    /// The last click on the icon.
    clicked: Cell<Option<Instant>>,
}

/// A click on the icon takes the focus away from the small window, which closes it. So long after that
/// the click still belongs to the window that was there.
const CLOSED_BY_CLICK: Duration = Duration::from_millis(500);

impl Shell {
    fn new(args: Args, probe: Source, is_the_one: bool) -> Self {
        let live = match &probe {
            Source::Live(probe) => Some(probe.clone()),
            Source::Demo(_) => None,
        };
        let keeps_history = is_the_one && live.is_some() && history::wanted(&args);
        let has_icon = is_the_one && live.is_some() && tray::wanted(&args);
        // The demo has the 30 days of its story, and records what comes, only in memory. The
        // measurements have a history only in their settings.
        let history: Arc<dyn HistoryControl> = match &probe {
            _ if keeps_history => Arc::new(history::Control),
            Source::Demo(probe) => {
                let store = MemStore::with_past(probe.past());
                probe.record(store.clone());
                Arc::new(NoFile::with_past(store))
            }
            Source::Live(_) => Arc::new(NoFile::default()),
        };
        // Nothing of the service before somebody asks for it (service.md 6).
        let service = live.as_ref().map(|_| admin::control());
        let admin: Arc<dyn AdminControl> = match &service {
            Some(service) => service.clone(),
            None => Arc::new(NoAdmin),
        };
        let replacement: Arc<dyn ReplacementControl> = match &live {
            Some(_) => Arc::new(crate::replacement::Control::new()),
            None => Arc::new(NoReplacement),
        };
        let (source, actions): (Arc<dyn ProbeSource>, Arc<dyn Actions>) = match probe {
            Source::Live(probe) => (probe.clone(), probe),
            // The apps of the story close in the story, never on this PC.
            Source::Demo(probe) => (probe.clone(), probe),
        };
        Self {
            args,
            live,
            source,
            actions,
            history,
            tray: if has_icon {
                Arc::new(tray::Control)
            } else {
                Arc::new(NoTray::default())
            },
            // Whoever keeps a history or has an icon reads the settings.
            speed: if keeps_history || has_icon {
                Arc::new(settings::UpdateSpeed)
            } else {
                Arc::new(NoSpeed::default())
            },
            assistants: if keeps_history || has_icon {
                Arc::new(settings::ForAssistants)
            } else {
                Arc::new(NoAssistants::default())
            },
            themes: match &live {
                Some(_) => Arc::new(themes::Control {
                    keeps: keeps_history || has_icon,
                }),
                None => Arc::new(NoThemes::default()),
            },
            admin,
            service,
            replacement,
            updates: (keeps_history || has_icon).then(Arc::default),
            crashes: (keeps_history || has_icon).then(Arc::default),
            texts: Arc::new(crate::language::texts()),
            keeps_history,
            has_icon,
            settle: Rc::new(|| {}),
            window: RefCell::new(None),
            quick: Quick::default(),
            widget: widget::Floating::default(),
        }
    }

    fn window(&self) -> Option<(AnyWindowHandle, Entity<MainView>)> {
        self.window.borrow().clone()
    }

    /// Connects to the graphics system if that was not done yet, and opens the main window. `ready`:
    /// whoever waits for this window hears when it is there.
    async fn open(
        self: &Rc<Self>,
        page: Option<Page>,
        ready: Option<Nonce>,
        cx: &mut AsyncApp,
    ) -> anyhow::Result<()> {
        attach(cx).await?;
        marks::reached(Mark::Attached);
        if let Some(live) = &self.live {
            live.before_window_opens(Consumer::Window);
        }
        instance::set_surface(Surface::Visible);
        let shell = self.clone();
        let opening = cx.update(|cx| {
            gpui_kit::open_window(options(self.args, cx), cx, move |window, cx| {
                marks::reached(Mark::Window);
                let view = shell.view(page, ready, window, cx);
                marks::reached(Mark::View);
                shell
                    .window
                    .replace(Some((window.window_handle(), view.clone())));
                view
            })
        });
        opening.await?;
        Ok(())
    }

    fn view(
        &self,
        page: Option<Page>,
        ready: Option<Nonce>,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<MainView> {
        // A window that the user minimizes at once draws nothing, but it did open. After a first
        // frame no gate frame comes while it is hidden.
        let hidden = self.settle.clone();
        window
            .observe_window_visibility(move |visibility, _, _| {
                instance::set_surface(if visibility.is_visible() {
                    Surface::Visible
                } else {
                    Surface::Minimized
                });
                history::set_window_open(visibility.is_visible());
                if !visibility.is_visible() {
                    startup::settled();
                    if marks::was_reached(Mark::FirstFrame) {
                        hidden();
                    }
                }
            })
            .detach();
        // The question of Windows for an administrator belongs to this window.
        if let Some(service) = &self.service {
            service.set_window(tray::known_to_windows(window));
        }
        let settle = self.settle.clone();
        let updates: Arc<dyn UpdatesControl> = match &self.updates {
            Some(updates) => updates.clone(),
            None => Arc::new(NoUpdates),
        };
        let crash_reports: Arc<dyn CrashReportsControl> = match &self.crashes {
            Some(crashes) => crashes.clone(),
            None => Arc::new(NoCrashReports::new(crate::crashes::has_server())),
        };
        let crashes = self.crashes.clone();
        let started = Started {
            first_frame: Box::new(move || {
                marks::reached(Mark::FirstFrame);
                // Something is on the screen: whatever goes wrong now is not a failed start.
                startup::settled();
                ready.into_iter().for_each(instance::tell);
            }),
            page: page.unwrap_or_default(),
            utc_offset: tasklumen_probe::utc_offset,
            // Where the user chose in the dialog of Windows; never anywhere else.
            save_file: |path, bytes| std::fs::write(path, bytes),
            tray: self.tray.clone(),
            speed: self.speed.clone(),
            assistants: self.assistants.clone(),
            themes: self.themes.clone(),
            admin: self.admin.clone(),
            replacement: self.replacement.clone(),
            updates,
            crash_reports,
            settled: Box::new(move |_| {
                marks::reached(Mark::GateFrame);
                if let Some(crashes) = &crashes {
                    crashes.window_opened();
                }
                settle();
            }),
        };
        let (source, actions) = (self.source.clone(), self.actions.clone());
        let (history, texts) = (self.history.clone(), self.texts.clone());
        let view = cx.new(|cx| MainView::new(source, actions, history, texts, started, window, cx));
        let asked = view.downgrade();
        window.on_window_should_close(cx, move |window, cx| {
            // The first close asks, and the answer closes the window.
            !tray::has_to_ask()
                || asked
                    .update(cx, |view, cx| view.ask_to_stay(window, cx))
                    .is_err()
        });
        view
    }

    /// A window closed. Without the main one Tasklumen goes on only in the tray.
    fn closed(&self, closed: WindowId, cx: &mut App) {
        if (self.quick.window.get()).is_some_and(|quick| quick.window_id() == closed) {
            self.quick.window.set(None);
            self.quick.closed.set(Some(Instant::now()));
            return;
        }
        if self.widget.closed(closed) {
            return;
        }
        let main = self.window().map(|(window, _)| window.window_id());
        if main.is_some_and(|main| main != closed) {
            return;
        }
        self.window.take();
        if let Some(service) = &self.service {
            service.set_window(None);
        }
        if !tray::stays() {
            cx.quit();
            return;
        }
        instance::set_surface(Surface::Hidden);
        history::set_window_open(false);
        self.source.set_demand(Consumer::Window, Demand::none());
    }

    /// The icon, a second start or the launcher wants to see the window.
    async fn answer(self: &Rc<Self>, request: instance::Show, cx: &mut AsyncApp) {
        if !request.accept() {
            return;
        }
        if let Some(click) = request.click {
            self.clicked(click, cx).await;
            return;
        }
        self.close_quick(cx);
        self.show_or_open(request.page, request.ready, cx).await;
    }

    async fn show_or_open(
        self: &Rc<Self>,
        page: Option<Page>,
        ready: Option<Nonce>,
        cx: &mut AsyncApp,
    ) {
        if let Some((window, view)) = self.window()
            && cx
                .update_window(window, |_, window, cx| show(page, ready, &view, window, cx))
                .is_ok()
        {
            return;
        }
        // Whoever waits for `ready` opens Windows Task Manager by itself if the window does not come.
        startup::watch(if ready.is_some() {
            || {}
        } else {
            startup::open_windows_task_manager
        });
        if let Err(error) = self.open(page, ready, cx).await {
            eprintln!("The window could not be opened: {error:#}");
            startup::settled();
            instance::set_surface(Surface::Hidden);
            tray::could_not_open(&self.texts, ready.is_none());
        }
    }
}

impl Shell {
    /// A click on the icon opens the small window, the next one closes it, and a double click opens the
    /// main window.
    async fn clicked(self: &Rc<Self>, click: Click, cx: &mut AsyncApp) {
        let before = self.quick.clicked.replace(Some(click.at));
        let closed = self.quick.closed.take();
        let spot = match (asks_for(&click, before, closed), click.spot) {
            (Asks::Nothing, _) => return,
            (Asks::Small, Some(spot)) => spot,
            (Asks::Main, _) | (_, None) => {
                self.quick.clicked.set(None);
                return self.go(Goes::Open, cx).await;
            }
        };
        if self.close_quick(cx) {
            return;
        }
        startup::watch(startup::open_windows_task_manager);
        if let Err(error) = self.open_quick(spot, cx).await {
            eprintln!("The small window could not be opened: {error:#}");
            startup::settled();
            // The main window may still come; if not, its way ends in Windows Task Manager.
            return self.go(Goes::Open, cx).await;
        }
        startup::settled();
    }

    /// Returns whether it was open.
    fn close_quick(&self, cx: &mut AsyncApp) -> bool {
        self.quick.window.get().is_some_and(|quick| {
            cx.update_window(quick, |_, window, _| window.remove_window())
                .is_ok()
        })
    }

    async fn open_quick(self: &Rc<Self>, spot: Spot, cx: &mut AsyncApp) -> anyhow::Result<()> {
        attach(cx).await?;
        if let Some(live) = &self.live {
            live.before_window_opens(Consumer::Flyout);
        }
        let shell = self.clone();
        let opening = cx.update(|cx| {
            gpui_kit::open_window(quick_options(), cx, move |window, cx| {
                shell.quick.window.set(Some(window.window_handle()));
                shell.quick_view(spot, window, cx)
            })
        });
        opening.await?;
        Ok(())
    }

    fn quick_view(
        self: &Rc<Self>,
        spot: Spot,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<QuickView> {
        let shell = self.clone();
        let open = move |goes, cx: &mut App| {
            let shell = shell.clone();
            cx.spawn(async move |cx| shell.go(goes, cx).await).detach();
        };
        // Windows 10 has no round corners.
        let is_round = self.source.statics().os_build >= 22_000;
        let was_shown = Rc::new(Cell::new(false));
        let fit = move |height: f32, window: &mut Window, cx: &mut App| {
            let (shown, handle) = (was_shown.clone(), window.window_handle());
            let Some(hwnd) = tray::known_to_windows(window) else {
                return;
            };
            // Windows tells the window at once, and it must not be in use then.
            cx.spawn(async move |cx| {
                if is_round && !shown.get() {
                    let _ = tray::round(hwnd);
                }
                if let Err(error) = spot.place(hwnd, QUICK_WIDTH, height) {
                    eprintln!("The small window is not in its place: {error}");
                }
                if !shown.replace(true) {
                    let _ = cx.update_window(handle, |_, window, _| window.activate_window());
                }
            })
            .detach();
        };
        let started = QuickStarted {
            open: Rc::new(open),
            fit: Rc::new(fit),
            utc_offset: tasklumen_probe::utc_offset,
            is_round,
        };
        let (source, actions) = (self.source.clone(), self.actions.clone());
        let (history, texts) = (self.history.clone(), self.texts.clone());
        cx.new(|cx| QuickView::new(source, actions, history, texts, started, window, cx))
    }

    /// From the small window to the main one.
    async fn go(self: &Rc<Self>, goes: Goes, cx: &mut AsyncApp) {
        self.close_quick(cx);
        self.show_or_open(None, None, cx).await;
        if goes != Goes::Open
            && let Some((window, view)) = self.window()
        {
            let _ = cx.update_window(window, |_, window, cx| {
                view.update(cx, |view, cx| view.go(goes, window, cx));
            });
        }
    }
}

/// What a click on the icon asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asks {
    /// It was done already.
    Nothing,
    /// The small window opens, or closes if it is open.
    Small,
    Main,
}

/// `before` is the click before this one, and `closed` is when the small window closed.
fn asks_for(click: &Click, before: Option<Instant>, closed: Option<Instant>) -> Asks {
    let since = |time: Option<Instant>| time.map(|time| click.at.saturating_duration_since(time));
    if since(before).is_some_and(|time| time < click.double) {
        // Windows can report Enter twice, and a key has no double click.
        return if click.by_key {
            Asks::Nothing
        } else {
            Asks::Main
        };
    }
    if since(closed).is_some_and(|time| time < CLOSED_BY_CLICK) {
        Asks::Nothing
    } else {
        Asks::Small
    }
}

/// Connects to the graphics system if that was not done yet.
async fn attach(cx: &mut AsyncApp) -> anyhow::Result<()> {
    #[cfg(feature = "fault-switches")]
    crate::faults::before_graphics()?;
    let attach = cx.update(|cx| match cx.graphical_environment() {
        Some(_) => Task::ready(Ok(())),
        None => cx.request_windowing(WindowingRequest::Windowed(GraphicalEnvironment::detect())),
    });
    attach.await
}

/// It opens hidden. It is shown once it has its size and its place.
fn quick_options() -> WindowOptions {
    let bounds = Bounds::new(Default::default(), size(px(QUICK_WIDTH), px(400.)));
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: None,
        show: false,
        kind: WindowKind::PopUp,
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        ..Default::default()
    }
}

/// Brings the open window to the front.
fn show(
    page: Option<Page>,
    ready: Option<Nonce>,
    view: &Entity<MainView>,
    window: &mut Window,
    cx: &mut App,
) {
    if let Some(page) = page {
        view.update(cx, |view, cx| view.go_to(page, window, cx));
    }
    // Restores a minimized window. Windows lets it come to the front because the other program
    // allowed that; if not, its button in the taskbar flashes.
    window.activate_window();
    window.on_next_frame(move |window, _| {
        if !window.is_window_active() {
            window.request_attention();
        }
        ready.into_iter().for_each(instance::tell);
    });
    window.refresh();
}

fn options(args: Args, cx: &App) -> WindowOptions {
    let mut content = size(px(1120.), px(760.));
    if let Some(display) = cx.primary_display() {
        // The title bar and the borders come on top of the content.
        let space = display.visible_bounds().size;
        content = content.min(&size(space.width - px(16.), space.height - px(80.)));
    }
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, content, cx))),
        window_min_size: Some(size(px(720.), px(480.))),
        // The title bar is our own row (`system.md` 5.2). Windows keeps the border, the shadow,
        // snapping and the menu of the caption buttons.
        titlebar: Some(TitlebarOptions {
            title: Some("Tasklumen".into()),
            appears_transparent: true,
            ..Default::default()
        }),
        // A measurement does not take the keyboard away from whoever is using the PC.
        focus: !args.startup_bench && !args.page_bench,
        ..Default::default()
    }
}

/// The keys of `--demo-keys`, one every 400 ms, after the data of the story is on the screen.
async fn press(window: AnyWindowHandle, keys: &'static str, cx: &mut AsyncApp) {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(30) && !marks::was_reached(Mark::GateFrame) {
        cx.background_executor()
            .timer(Duration::from_millis(50))
            .await;
    }
    for key in keys.split_whitespace() {
        cx.background_executor()
            .timer(Duration::from_millis(400))
            .await;
        let Ok(keystroke) = Keystroke::parse(key) else {
            eprintln!("--demo-keys: {key} is not a key");
            continue;
        };
        let _ = cx.update_window(window, |_, window, cx| {
            window.dispatch_keystroke(keystroke, cx);
        });
    }
}

/// How often `--page-bench` turns the page: every page twice, App history and Settings included.
const PAGE_CHANGES: usize = 18;

/// Once real data is on the screen, presses Ctrl+Tab and measures the time from the key until the
/// work of the frame that shows the next page is done, with a pause before each change so that the
/// page before has settled. Prints one line of JSON.
async fn page_bench(window: AnyWindowHandle, view: Entity<MainView>, cx: &mut AsyncApp) {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(30) && !marks::was_reached(Mark::GateFrame) {
        cx.background_executor()
            .timer(Duration::from_millis(50))
            .await;
    }
    let Ok(key) = Keystroke::parse("ctrl-tab") else {
        return;
    };
    let mut changes = Vec::new();
    for _ in 0..PAGE_CHANGES {
        cx.background_executor()
            .timer(Duration::from_millis(500))
            .await;
        let drawn = Rc::new(Cell::new(None));
        let done = drawn.clone();
        let pressed = Instant::now();
        let sent = cx.update_window(window, |_, window, cx| {
            window.dispatch_keystroke(key.clone(), cx);
            // As for the first frame: the task runs once the UI thread has finished the frame.
            window.on_next_frame(move |_, cx| {
                cx.spawn(async move |_| done.set(Some(pressed.elapsed())))
                    .detach();
            });
        });
        if sent.is_err() {
            break;
        }
        while drawn.get().is_none() && pressed.elapsed() < Duration::from_secs(5) {
            cx.background_executor()
                .timer(Duration::from_millis(2))
                .await;
        }
        let page = cx.read_entity(&view, |view, _| format!("{:?}", view.page()));
        let ms = drawn.get().map(|took| took.as_secs_f64() * 1000.);
        changes.push(json!({ "page": page, "ms": ms }));
    }
    println!(
        "{}",
        json!({
            "version": env!("CARGO_PKG_VERSION"),
            "arch": std::env::consts::ARCH,
            "rendering": format!("{:?}", rendering()),
            "changes": changes,
        })
    );
}

/// Waits for the gate frame and for the graphics driver, then prints one line of JSON.
async fn report(cx: &mut AsyncApp) {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(30)
        && (!marks::was_reached(Mark::GateFrame) || rendering() == Rendering::Starting)
    {
        cx.background_executor()
            .timer(Duration::from_millis(50))
            .await;
    }
    println!("{}", marks::to_json(&format!("{:?}", rendering())));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_click_is_the_small_window_and_two_are_the_main_one() {
        let start = Instant::now();
        let click = |ms: u64, by_key| Click {
            at: start + Duration::from_millis(ms),
            by_key,
            double: Duration::from_millis(500),
            spot: None,
        };
        let at = |ms: u64| Some(start + Duration::from_millis(ms));
        assert_eq!(asks_for(&click(0, false), None, None), Asks::Small);
        assert_eq!(asks_for(&click(900, false), at(0), None), Asks::Small);
        assert_eq!(asks_for(&click(300, false), at(0), None), Asks::Main);
        // The small window closed because of this click: the app heard of it before the click, or after.
        for closed in [880, 901] {
            let asks = asks_for(&click(900, false), at(0), at(closed));
            assert_eq!(asks, Asks::Nothing, "{closed}");
        }
        assert_eq!(asks_for(&click(900, false), at(0), at(300)), Asks::Small);
        // The second click of two, after the first one closed the small window.
        assert_eq!(asks_for(&click(300, false), at(0), at(0)), Asks::Main);
    }

    #[test]
    fn enter_that_is_reported_twice_counts_once() {
        let start = Instant::now();
        let double = Duration::from_millis(500);
        let enter = |at| Click {
            at,
            by_key: true,
            double,
            spot: None,
        };
        assert_eq!(asks_for(&enter(start), None, None), Asks::Small);
        assert_eq!(asks_for(&enter(start), Some(start), None), Asks::Nothing);
        let later = start + double;
        assert_eq!(asks_for(&enter(later), Some(start), None), Asks::Small);
    }
}

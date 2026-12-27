//! What runs in the page `web/frame.html`: the library, the fonts, and the window with the invented PC.

use crate::story::Pc;
use async_channel::Receiver;
use std::{
    borrow::Cow,
    io,
    rc::Rc,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Duration,
};
use tasklumen_core::{
    history::{NoFile, UserMark},
    model::{Actions, Page, ProcId, Refused, StartupSource},
    sim::SimProbe,
};
use tasklumen_ui::{
    Found, MainView, NoAdmin, NoAssistants, NoCrashReports, NoReplacement, NoSpeed, NoTray,
    NoUpdates, Replacement, ReplacementControl, Started, Texts, Updates, UpdatesControl,
    gpui_kit::{
        self, App, AppContext as _, Application, WindowOptions,
        component::Theme,
        platform, px, size,
        web::{CanvasFontFallback, WebBackendPreference, WebPlatform},
    },
    theme,
};
use wasm_bindgen::prelude::wasm_bindgen;
use web_time::{Instant, SystemTime, UNIX_EPOCH};

/// What `web/frame.js` does for the demo.
#[wasm_bindgen]
extern "C" {
    /// The languages of the visitor, the preferred one first.
    #[wasm_bindgen(js_namespace = demoPage)]
    fn languages() -> Vec<String>;

    /// The words for a click that would open another window: of Windows, or of the browser.
    #[wasm_bindgen(js_namespace = demoPage, js_name = wordsForWindow)]
    fn words_for_window(text: &str, language: &str, rtl: bool);

    /// Shows them.
    #[wasm_bindgen(js_namespace = demoPage, js_name = opensWindow)]
    fn opens_window();

    /// The first frame is on the screen.
    #[wasm_bindgen(js_namespace = demoPage)]
    fn ready();

    /// It cannot go on.
    #[wasm_bindgen(js_namespace = demoPage)]
    fn failed(why: &str);
}

/// Every text is drawn in this face: the demo may not bring the fonts of Windows.
const FACE: &str = "Open Sans";
const FONTS: [&[u8]; 6] = [
    include_bytes!("../fonts/OpenSans-Regular.ttf"),
    include_bytes!("../fonts/OpenSans-Light.ttf"),
    include_bytes!("../fonts/OpenSans-SemiBold.ttf"),
    include_bytes!("../fonts/OpenSans-Bold.ttf"),
    include_bytes!("../fonts/NotoSansHebrew.ttf"),
    include_bytes!("../fonts/TasklumenSigns.ttf"),
];

/// How often the invented PC looks at the time.
const TICK: Duration = Duration::from_millis(250);

pub(crate) fn start() {
    platform::web_init();
    // The console of somebody else's page stays quiet, unless something is wrong. With WebGL the
    // library always warns that text has no subpixels.
    log::set_max_level(log::LevelFilter::Error);
    let platform = WebPlatform::new_with_backend_and_font_fallback(
        // One thread: more would need two headers that forbid other content on the page.
        false,
        // Not WebGPU: there, version 0.1.23 of the library draws every frame a second time without what
        // is inside boxes with round corners, and the page stays empty. `Queue::submit` of `wgpu` has no
        // number to return in a browser, and the library takes that for "nothing was drawn".
        WebBackendPreference::WebGl,
        // Chinese and Japanese come from the fonts of the visitor.
        CanvasFontFallback::EmojiAndCjk,
    );
    Application::with_platform(Rc::new(platform))
        .with_assets(tasklumen_ui::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            if let Err(error) = set_fonts(cx) {
                failed(&error);
                return;
            }
            tasklumen_ui::init(cx);
            open(cx);
        });
}

/// After the library is set up: before, it would look for fonts that a browser does not have.
fn set_fonts(cx: &mut App) -> Result<(), String> {
    cx.text_system()
        .add_fonts(FONTS.map(Cow::Borrowed).to_vec())
        .map_err(|error| error.to_string())?;
    theme::draw_with(FACE);
    Theme::update(cx, |theme| {
        theme.font_family = FACE.into();
        theme.mono_font_family = FACE.into();
    });
    Ok(())
}

fn open(cx: &mut App) {
    let texts = Arc::new(Texts::for_languages(&languages()));
    let words = texts.text("demo-opens-window", &[]).unwrap_or_default();
    words_for_window(&words, &texts.language(), texts.is_rtl());

    let mut pc = Pc::new(unix_s());
    let source = pc.probe.clone();
    let actions = Arc::new(InventedPc(pc.probe.clone()));
    let history = Arc::new(NoFile::with_past(pc.history.clone()));
    let started = Started {
        first_frame: Box::new(ready),
        settled: Box::new(|_| {}),
        page: Page::Now,
        utc_offset,
        // Never called, because a browser has no dialog to choose a file with.
        save_file: |_, _| Err(io::ErrorKind::Unsupported.into()),
        tray: Arc::new(NoTray::default()),
        speed: Arc::new(NoSpeed::default()),
        assistants: Arc::new(NoAssistants::default()),
        admin: Arc::new(NoAdmin),
        replacement: Arc::new(NoTaskManager),
        updates: Arc::new(InventedUpdates::default()),
        // Settings says that there is no address for them, which is true here.
        crash_reports: Arc::new(NoCrashReports::default()),
    };
    let options = WindowOptions {
        window_min_size: Some(size(px(720.), px(480.))),
        ..Default::default()
    };
    let opening = gpui_kit::open_window(options, cx, move |window, cx| {
        cx.new(|cx| MainView::new(source, actions, history, texts, started, window, cx))
    });
    cx.spawn(async move |cx| {
        if let Err(error) = opening.await {
            failed(&format!("{error:#}"));
            return;
        }
        let mut last = Instant::now();
        loop {
            cx.background_executor().timer(TICK).await;
            pc.goes_on(last.elapsed());
            last = Instant::now();
        }
    })
    .detach();
}

fn unix_s() -> i64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    now.map_or(0, |now| i64::try_from(now.as_secs()).unwrap_or_default())
}

/// Seconds from UTC to the time of the visitor.
#[expect(clippy::cast_possible_truncation, reason = "a day has 1440 minutes")]
fn utc_offset() -> i64 {
    // The browser counts the minutes the other way round.
    -60 * js_sys::Date::new_0().get_timezone_offset() as i64
}

/// The apps of the story end and change in the story. Only the page can say that there is no File
/// Explorer.
struct InventedPc(Arc<SimProbe>);

impl Actions for InventedPc {
    fn ask_to_close(&self, ids: &[ProcId]) -> Result<(), Refused> {
        self.0.ask_to_close(ids)
    }

    fn end(&self, id: ProcId) -> Result<(), Refused> {
        self.0.end(id)
    }

    fn efficiency(&self, id: ProcId, on: bool) -> Result<(), Refused> {
        self.0.efficiency(id, on)
    }

    fn show_file(&self, _path: &str) -> Result<(), Refused> {
        opens_window();
        Ok(())
    }

    fn switch_startup(&self, source: StartupSource, entry: &str, on: bool) -> Result<(), Refused> {
        self.0.switch_startup(source, entry, on)
    }

    fn user_marked(&self, what: UserMark) {
        self.0.user_marked(what);
    }
}

/// There is no Windows Task Manager to open.
struct NoTaskManager;

impl ReplacementControl for NoTaskManager {
    fn now(&self) -> Replacement {
        NoReplacement.now()
    }

    fn subscribe(&self) -> Receiver<()> {
        NoReplacement.subscribe()
    }

    fn look(&self) {}

    fn set(&self, _: bool) {}

    fn open_task_manager(&self) {
        opens_window();
    }
}

/// The switch keeps its answer until the page closes. Nobody is asked: the invented PC always has the
/// newest version.
#[derive(Default)]
struct InventedUpdates(Mutex<Updates>);

impl InventedUpdates {
    fn lock(&self) -> MutexGuard<'_, Updates> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl UpdatesControl for InventedUpdates {
    fn now(&self) -> Updates {
        self.lock().clone()
    }

    fn subscribe(&self) -> Receiver<()> {
        // Settings draws itself again with each reading, so nobody has to wake it.
        NoUpdates.subscribe()
    }

    fn allow(&self, on: bool) {
        self.lock().allowed = Some(on);
    }

    fn check(&self) {
        self.lock().found = Found::Newest;
    }

    fn open_releases(&self) {
        opens_window();
    }

    fn install(&self) {}

    fn cancel(&self) {}
}

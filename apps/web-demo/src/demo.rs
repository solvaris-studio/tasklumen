//! What runs in the page `web/frame.html`: the library, the fonts, and the window with the invented PC.

use crate::story::Pc;
use std::{borrow::Cow, io, rc::Rc, sync::Arc, time::Duration};
use tasklumen_core::{
    history::{NoFile, UserMark},
    model::{Actions, Page, ProcId, Refused, StartupSource},
    sim::SimProbe,
};
use tasklumen_ui::{
    MainView, NoAdmin, NoAssistants, NoReplacement, NoSpeed, NoTray, NoUpdates, Started, Texts,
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

    /// The words for a click that would open a window of Windows.
    #[wasm_bindgen(js_namespace = demoPage, js_name = wordsForWindows)]
    fn words_for_windows(text: &str, language: &str, rtl: bool);

    /// Shows them.
    #[wasm_bindgen(js_namespace = demoPage, js_name = opensWindows)]
    fn opens_windows();

    /// The first frame is on the screen.
    #[wasm_bindgen(js_namespace = demoPage)]
    fn ready();

    /// It cannot go on.
    #[wasm_bindgen(js_namespace = demoPage)]
    fn failed(why: &str);
}

/// Every text is drawn in this face: the demo may not bring the fonts of Windows. One file for each
/// weight, because the library does not draw the weights of a variable font.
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
    // The console of somebody else's page stays quiet, unless something is wrong.
    log::set_max_level(log::LevelFilter::Warn);
    let platform = WebPlatform::new_with_backend_and_font_fallback(
        // One thread: more would need two headers that forbid other content on the page.
        false,
        WebBackendPreference::Auto,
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
    let words = texts.text("demo-opens-windows", &[]).unwrap_or_default();
    words_for_windows(&words, &texts.language(), texts.is_rtl());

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
        replacement: Arc::new(NoReplacement),
        updates: Arc::new(NoUpdates),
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
        opens_windows();
        Ok(())
    }

    fn switch_startup(&self, source: StartupSource, entry: &str, on: bool) -> Result<(), Refused> {
        self.0.switch_startup(source, entry, on)
    }

    fn user_marked(&self, what: UserMark) {
        self.0.user_marked(what);
    }
}

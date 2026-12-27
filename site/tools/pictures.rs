//! The pictures of the app on the website, drawn without a window, with the invented PC. README.md in
//! the folder above says how to use this file. It is no part of the workspace.

use gpui_kit::{
    AppContext as _, HeadlessAppContext, WindowHandle,
    component::{Theme, ThemeMode},
    point, px, size,
    test::TestWindowExt as _,
};
use std::sync::Arc;
use tasklumen_core::history::{MemStore, NoFile};
use tasklumen_core::model::{Mono, Page, PerfView, ProbeSource};
use tasklumen_core::sim::{SimProbe, Story};
use tasklumen_i18n::Texts;
use tasklumen_ui::{
    MainView, NoAdmin, NoAssistants, NoCrashReports, NoReplacement, NoSpeed, NoTray, NoUpdates,
    Started,
};

#[test]
#[ignore = "draws the pictures"]
fn pictures() {
    let out = std::env::var("PICTURES").expect("set PICTURES");
    let mut cx = HeadlessAppContext::with_platform(
        gpui_kit::platform::current_text_system(),
        Arc::new(tasklumen_ui::Assets),
        gpui_kit::platform::current_headless_renderer,
    );
    cx.update(|cx| {
        gpui_kit::init(cx);
        tasklumen_ui::init(cx);
    });
    let wide = [("wide", 1120., 700., 2.0_f32), ("phone", 720., 860., 1.5)];
    let page = [("wide", 1120., 640., 2.0_f32)];
    // For the README of each language, in dark.
    let readme = [("readme", 1024., 641.6, 1.25_f32)];
    let shots: Vec<(&str, Story, Page, &[(&str, f32, f32, f32)])> = vec![
        ("memory", Story::MemoryPressure, Page::Now, &wide),
        ("processor", Story::CpuHog, Page::Now, &wide),
        ("disk", Story::DiskStorm, Page::Now, &wide),
        ("calm", Story::Calm, Page::Now, &wide),
        ("processes", Story::Calm, Page::Processes, &page),
        ("look-back", Story::Calm, Page::LookBack, &page),
        ("now", Story::CpuHog, Page::Now, &readme),
        ("processes", Story::CpuHog, Page::Processes, &readme),
        (
            "performance",
            Story::MemoryPressure,
            Page::Performance(PerfView::Cpu),
            &readme,
        ),
        ("history", Story::Calm, Page::AppHistory, &readme),
    ];
    // Every language of the site, or those in LANGUAGES, such as "de es".
    let languages = std::env::var("LANGUAGES").unwrap_or("en de es fr pt ru he zh ja".into());
    for language in languages.split(' ') {
        let texts = Arc::new(Texts::for_languages(&[language]));
        for (name, story, page, sizes) in &shots {
            for (kind, width, height, scale) in *sizes {
                let source = Arc::new(SimProbe::new(*story, 7, 1_766_000_000));
                let store = MemStore::with_past(source.past());
                source.record(store.clone());
                let history = Arc::new(NoFile::with_past(store));
                let started = Started {
                    first_frame: Box::new(|| {}),
                    settled: Box::new(|_| {}),
                    page: *page,
                    utc_offset: || 0,
                    save_file: |_, _| Ok(()),
                    tray: Arc::new(NoTray::default()),
                    speed: Arc::new(NoSpeed::default()),
                    assistants: Arc::new(NoAssistants::default()),
                    admin: Arc::new(NoAdmin),
                    replacement: Arc::new(NoReplacement),
                    updates: Arc::new(NoUpdates),
                    crash_reports: Arc::new(NoCrashReports::default()),
                };
                let (probe, texts) = (source.clone(), texts.clone());
                let window: WindowHandle<MainView> = cx
                    .open_window(size(px(*width), px(*height)), |window, cx| {
                        cx.new(|cx| {
                            MainView::new(probe.clone(), probe, history, texts, started, window, cx)
                        })
                    })
                    .unwrap();
                cx.simulate_window_scale_factor_change(window.into(), *scale);
                let begins = source.begins().0;
                for second in 0..=70u64 {
                    source.pump(Mono(begins + second * 1000));
                    cx.run_until_parked();
                }
                for (theme, mode) in [("light", ThemeMode::Light), ("dark", ThemeMode::Dark)] {
                    for _ in 0..4 {
                        cx.update_window(window.into(), |_, window, cx| {
                            Theme::change(mode, Some(window), cx);
                            // Away from the buttons of the title bar, which light up under it.
                            window.simulate_mouse_move(point(px(width / 2.), px(height - 2.)), cx);
                            window.render_frame(cx);
                            window.simulate_next_frame(cx);
                        })
                        .unwrap();
                        cx.run_until_parked();
                    }
                    let picture = cx.capture_screenshot(window.into()).unwrap();
                    picture
                        .save(format!("{out}/{name}.{kind}.{language}.{theme}.png"))
                        .unwrap();
                }
                println!("{name} {kind} {language}");
                cx.update_window(window.into(), |_, window, _| window.remove_window())
                    .unwrap();
            }
        }
    }
}

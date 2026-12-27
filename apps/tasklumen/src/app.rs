use crate::{
    crashes, history, instance, main_window,
    marks::{self, Mark},
    rights,
    startup::{self, Ending},
    tray, uninstall,
};
use std::future::Ready;
use std::io::Write as _;
use std::sync::Arc;
use std::time::Duration;
use tasklumen_core::{
    model::{Mono, Page, PerfView, ProbeSource as _, Speed},
    rules::Thresholds,
    sim::{SimProbe, Story},
};
use tasklumen_ipc::ids::Nonce;
use tasklumen_ipc::names::{arg, exit};
use tasklumen_probe::{LiveProbe, ProbeOptions};
use tasklumen_ui::gpui_kit::{self, QuitMode, WindowingRequest};
use tasklumen_update::order::Order;

/// What the command line asked for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Args {
    /// `--startup-bench`: print when each step of the start was reached, then quit.
    pub(crate) startup_bench: bool,
    /// `--page-bench`: once real data is on the screen, turn every page twice, print how long each
    /// change took, then quit.
    pub(crate) page_bench: bool,
    /// `--selfcheck`: print the place of this program among the releases, as "1.7", and end at once.
    /// Setup asks every program, to know that Windows lets it run, and does not read what it prints.
    pub(crate) self_check: bool,
    /// `--replacement-test <nonce>`: ask Windows for its Task Manager once, see whether the
    /// launcher answers, and end. Setup asks this before it replaces Windows Task Manager.
    pub(crate) replacement_test: Option<Nonce>,
    /// `--demo <story>`: show a simulated PC instead of this one, for pictures and videos that
    /// show nothing of the PC they were made on. The stories are those of the tests. Without a
    /// story of that name it is the calm one: who asks for a demo never sees this PC.
    pub(crate) demo: Option<Story>,
    /// `--page processes`: the page that opens first. The tray and the launcher ask for one. A
    /// second start passes it on to the running Tasklumen, which otherwise stays on its page.
    pub(crate) page: Option<Page>,
    /// `--demo-keys "down shift-f10"`: keys that the demo presses by itself once its data is on
    /// the screen, for pictures of what they open. Only with `--demo`: it never acts on this PC.
    pub(crate) demo_keys: Option<&'static str>,
    /// `--ready <nonce>`: the launcher waits for this event, which is set once the start is
    /// settled.
    pub(crate) ready: Option<Nonce>,
    /// `--takes-over <nonce>`: one with administrator rights waits for this event, and goes on itself
    /// if it does not come. See [`rights`].
    pub(crate) takes_over: Option<Nonce>,
    /// `--tray`: only the icon in the tray, without a window. A second start with it does nothing.
    pub(crate) tray: bool,
    /// `--uninstall`: ask about settings and history, and end. Setup waits for it.
    pub(crate) uninstall: bool,
    /// `--silent`: with `--uninstall`, ask nothing and delete nothing.
    pub(crate) silent: bool,
}

/// Where the window gets its data.
pub(crate) enum Source {
    Live(Arc<LiveProbe>),
    Demo(Arc<SimProbe>),
}

const DEMO: &str = "--demo";
const PAGE: &str = "--page";
const DEMO_KEYS: &str = "--demo-keys";
const PAGE_BENCH: &str = "--page-bench";

/// What `--page` calls them.
const PAGES: [(&str, Page); 12] = [
    ("now", Page::Now),
    ("processes", Page::Processes),
    ("find", Page::Ports),
    ("performance", Page::Performance(PerfView::Cpu)),
    ("memory", Page::Performance(PerfView::Memory)),
    ("history", Page::AppHistory),
    ("startup", Page::Startup),
    ("users", Page::Users),
    ("details", Page::Details),
    ("services", Page::Services),
    ("settings", Page::Settings),
    ("look-back", Page::LookBack),
];

fn page(name: &str) -> Option<Page> {
    let found = PAGES.iter().find(|(known, _)| *known == name);
    found.map(|(_, page)| *page)
}

/// "cpu-hog" and "CpuHog" both name [`Story::CpuHog`].
fn story(name: &str) -> Option<Story> {
    let name = name.replace('-', "").to_lowercase();
    Story::ALL
        .iter()
        .copied()
        .find(|story| format!("{story:?}").to_lowercase() == name)
}

impl Args {
    /// An unknown argument is ignored: someone who asked for a task manager must get one.
    fn parse(args: impl Iterator<Item = std::ffi::OsString>) -> Self {
        let mut parsed = Self::default();
        let mut args = args.peekable();
        while let Some(word) = args.next() {
            if word == arg::STARTUP_BENCH {
                parsed.startup_bench = true;
            } else if word == arg::SELF_CHECK {
                parsed.self_check = true;
            } else if word == PAGE_BENCH {
                parsed.page_bench = true;
            } else if word == arg::TRAY {
                parsed.tray = true;
            } else if word == arg::UNINSTALL {
                parsed.uninstall = true;
            } else if word == arg::SILENT {
                parsed.silent = true;
            } else if word == PAGE {
                if let Some(page) = args.peek().and_then(|next| page(next.to_str()?)) {
                    parsed.page = Some(page);
                    args.next();
                }
            } else if word == arg::READY {
                parsed.ready = args.peek().and_then(|next| next.to_str()?.parse().ok());
                if parsed.ready.is_some() {
                    args.next();
                }
            } else if word == arg::TAKES_OVER {
                parsed.takes_over = args.peek().and_then(|next| next.to_str()?.parse().ok());
                if parsed.takes_over.is_some() {
                    args.next();
                }
            } else if word == DEMO_KEYS {
                if let Some(keys) = args.peek().and_then(|next| next.to_str()) {
                    // Once per start, a few words.
                    parsed.demo_keys = Some(Box::leak(keys.to_owned().into_boxed_str()));
                    args.next();
                }
            } else if word == DEMO {
                let named = args.peek().and_then(|next| story(next.to_str()?));
                if named.is_some() {
                    args.next();
                }
                parsed.demo = Some(named.unwrap_or(Story::Calm));
            } else if word == arg::REPLACEMENT_TEST {
                parsed.replacement_test = args.peek().and_then(|next| next.to_str()?.parse().ok());
                if parsed.replacement_test.is_some() {
                    args.next();
                }
            }
        }
        if parsed.demo.is_none() {
            parsed.demo_keys = None;
        }
        parsed
    }

    /// The words that [`Args::parse`] reads as these arguments, for a second start with other
    /// rights. Without those that end or measure this program itself: they never get there.
    /// [`rights`] adds `--takes-over`.
    pub(crate) fn words(&self) -> Vec<String> {
        let Self {
            demo,
            page,
            demo_keys,
            ready,
            tray,
            takes_over: _,
            startup_bench: _,
            page_bench: _,
            self_check: _,
            replacement_test: _,
            uninstall: _,
            silent: _,
        } = *self;
        let page = page.and_then(|page| PAGES.iter().find(|(_, known)| *known == page));
        let with_a_value = [
            (DEMO, demo.map(|story| format!("{story:?}"))),
            (DEMO_KEYS, demo_keys.map(str::to_owned)),
            (PAGE, page.map(|(name, _)| (*name).to_owned())),
            (arg::READY, ready.map(|nonce| nonce.to_string())),
        ];
        let words = with_a_value
            .into_iter()
            .filter_map(|(name, value)| Some([name.to_owned(), value?]))
            .flatten();
        words.chain(tray.then(|| arg::TRAY.to_owned())).collect()
    }
}

pub(crate) fn run() {
    marks::reached(Mark::Main);
    let args = Args::parse(std::env::args_os().skip(1));
    if args.self_check {
        let Order { epoch, seq } = Order::THIS_BUILD;
        // Only the test of a package reads it. That nobody listens is no reason to fail.
        let _ = writeln!(std::io::stdout(), "{epoch}.{seq}");
        return;
    }
    if args.uninstall {
        startup::end_process(uninstall::run(!args.silent));
    }
    if let Some(nonce) = args.replacement_test {
        // The launcher ends its own test well within this.
        let answered =
            tasklumen_ipc::win::shell::inbox::test_replacement(nonce, Duration::from_secs(5));
        std::process::exit(i32::from(answered.is_err()));
    }
    startup::look_at_priority(args.ready.is_some());
    // Before the single instance, so that the one that runs always has the rights of the user.
    rights::give_up(&args);
    // A second start ends here (`contracts.md` 11). It comes before the watch of the start, because
    // it may wait 5 seconds for the window of the first one and opens Windows Task Manager itself
    // if that does not come.
    let instance = instance::claim_or_hand_over(&args);
    // Nobody waits for a window that nobody asked for.
    if !main_window::only_tray(&args) {
        startup::watch(if args.startup_bench || args.page_bench {
            || eprintln!("This is where Windows Task Manager would open.")
        } else {
            startup::open_windows_task_manager
        });
    }
    // From here on the user gets a window, or Windows Task Manager.
    args.takes_over.into_iter().for_each(instance::tell);
    let probe = match args.demo {
        Some(story) => Source::Demo(demo(story)),
        // Its first snapshot is taken while the window opens (`contracts.md` 5.1, step 5).
        None => match LiveProbe::start(ProbeOptions {
            thresholds: Thresholds::default(),
            history: Box::new(history::Recorder),
            speed: Speed::default(),
            on_session_end: Box::new(|| startup::end(exit::OK, Ending::Windows)),
            // Windows waits about 2 seconds for every program.
            on_sleep: Box::new(|| history::save(Duration::from_millis(1500))),
        }) {
            Ok(probe) => Source::Live(Arc::new(probe)),
            Err(error) => {
                eprintln!("Windows cannot be read: {error}");
                startup::fail();
            }
        },
    };
    if let Source::Live(live) = &probe
        && instance.is_some()
        && (history::wanted(&args) || tray::wanted(&args))
    {
        crashes::watch(&live.statics());
    }
    // Without a graphics session at first, because a failure to create one then is an error that
    // can be handled. The default start panics.
    let app = gpui_kit::application()
        .with_assets(tasklumen_ui::Assets)
        // Tasklumen can go on in the tray: `main_window` decides when the last window closes.
        .with_quit_mode(QuitMode::Explicit)
        .with_windowing(WindowingRequest::Headless);
    marks::reached(Mark::Platform);
    app.run(move |cx| {
        marks::reached(Mark::Run);
        gpui_kit::init(cx);
        tasklumen_ui::init(cx);
        tasklumen_ui::theme::read_contrast_with(crate::contrast::colors);
        marks::reached(Mark::Init);
        cx.on_app_quit(|_| -> Ready<()> { startup::end(exit::OK, Ending::User) })
            .detach();
        cx.spawn(async move |cx| {
            if let Err(error) = main_window::start(args, probe, instance, cx).await {
                eprintln!("The window could not be opened: {error:#}");
                startup::fail();
            }
        })
        .detach();
    });
}

/// Plays the story in real time: a snapshot each second, from a thread of its own.
fn demo(story: Story) -> Arc<SimProbe> {
    // A fixed start, so that every picture of a story shows the same PC.
    let probe = Arc::new(SimProbe::new(story, 7, 1_766_000_000));
    let player = probe.clone();
    std::thread::spawn(move || {
        let begins = player.begins().0;
        let start = std::time::Instant::now();
        loop {
            let elapsed = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
            player.pump(Mono(begins.saturating_add(elapsed)));
            std::thread::sleep(Duration::from_millis(250));
        }
    });
    probe
}

#[cfg(test)]
mod tests {
    use super::{Args, PAGES, Story};

    #[test]
    fn unknown_arguments_do_not_stop_the_app() {
        let parse = |args: &[&str]| Args::parse(args.iter().map(std::ffi::OsString::from));
        assert_eq!(parse(&["--from-a-newer-version", "x"]), Args::default());
        assert!(parse(&["--what", "--startup-bench"]).startup_bench);
        assert!(parse(&["--page-bench"]).page_bench);
        assert!(parse(&["--selfcheck"]).self_check);
        let nonce = tasklumen_ipc::ids::Nonce([7; 16]);
        let test = parse(&["--replacement-test", &nonce.to_string()]);
        assert_eq!(test.replacement_test, Some(nonce));
        assert_eq!(parse(&["--replacement-test", "x"]).replacement_test, None);
        assert_eq!(
            parse(&["--demo", "cpu-hog"]).demo,
            Some(super::Story::CpuHog)
        );
        // Never this PC with the history of its user instead.
        for words in [&["--demo", "nothing"][..], &["--demo"]] {
            assert_eq!(parse(words).demo, Some(super::Story::Calm));
        }
        let pictured = parse(&["--demo", "--page", "processes"]);
        assert_eq!(pictured.demo, Some(super::Story::Calm));
        assert_eq!(pictured.page, Some(super::Page::Processes));
        assert_eq!(
            parse(&["--page", "processes"]).page,
            Some(super::Page::Processes)
        );
        assert_eq!(parse(&["--page", "nowhere"]).page, None);
        // As the launcher starts the app.
        let launched = parse(&["--ready", &nonce.to_string(), "--tray"]);
        assert_eq!(launched.ready, Some(nonce));
        assert!(launched.tray);
        assert_eq!(parse(&["--ready", "x"]), Args::default());
        // Keys are pressed only in a demo.
        assert_eq!(parse(&["--demo-keys", "down"]).demo_keys, None);
        let demo = parse(&["--demo", "calm", "--demo-keys", "down shift-f10"]);
        assert_eq!(demo.demo_keys, Some("down shift-f10"));
    }

    #[test]
    fn a_second_start_gets_the_same_arguments() {
        let same = |args: Args| {
            let words = args.words();
            let words = words.iter().map(std::ffi::OsString::from);
            assert_eq!(Args::parse(words), args);
        };
        same(Args::default());
        for (_, page) in PAGES {
            let ready = Some(tasklumen_ipc::ids::Nonce([7; 16]));
            same(Args {
                page: Some(page),
                ready,
                ..Args::default()
            });
        }
        let nonce = tasklumen_ipc::ids::Nonce([9; 16]);
        let words = [super::arg::TAKES_OVER.to_owned(), nonce.to_string()];
        let taking_over = Args::parse(words.iter().map(std::ffi::OsString::from));
        assert_eq!(taking_over.takes_over, Some(nonce));
        assert!(taking_over.words().is_empty());
        for story in Story::ALL.iter().copied() {
            same(Args {
                demo: Some(story),
                demo_keys: Some("down shift-f10"),
                tray: true,
                ..Args::default()
            });
        }
    }
}

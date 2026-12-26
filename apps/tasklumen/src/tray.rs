//! The icon in the tray, its menu and the shortcut Ctrl+Alt+Esc (`contracts.md` 12.6).
//!
//! They live on a thread of their own with a hidden window, so that "Open Windows Task Manager" and
//! "Quit" work also while the thread of the window hangs. The icon comes once the start is settled
//! and the settings are read. It stays while the window is open, and after that if the user wants
//! Tasklumen to stay.

mod picture;
mod shell;
mod spot;

use crate::{
    app::Args,
    autostart,
    instance::{self, Show},
    main_window::widget,
    settings,
    startup::{self, Ending},
};
use parking_lot::Mutex;
use picture::Chooser;
pub(crate) use shell::Click;
use shell::{Choice, Event, Look, Tray};
pub(crate) use spot::{Place, Screen, Spot, edges, known_to_windows, round};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
use tasklumen_core::model::{ProbeSource, Snapshot};
use tasklumen_ipc::{names::exit, win::shell::inbox};
use tasklumen_ui::{Shortcut, Start, Texts, TrayControl, TrayState, WidgetSize};

/// So often the icon looks at the last reading. It reads nothing itself.
const LOOK: Duration = Duration::from_secs(2);
/// How long the window may take to answer before the user gets Windows Task Manager.
const ANSWER: Duration = Duration::from_secs(5);
/// A program without a window and without an icon ends after this time: nobody could reach it.
const UNREACHABLE: Duration = Duration::from_secs(60);

/// The window of the thread, once it is there.
static TRAY: Mutex<Option<shell::Handle>> = Mutex::new(None);
/// The icon is in the tray now.
static THERE: AtomicBool = AtomicBool::new(false);
static SHORTCUT: Mutex<Shortcut> = Mutex::new(Shortcut::Off);
/// What the registry said the last time.
static START: Mutex<Start> = Mutex::new(Start::Off);
/// A new version of this copy proves itself, with an icon and a shortcut of its own.
static ASIDE: AtomicBool = AtomicBool::new(false);

/// Whether this start has an icon. A measurement and a demo have none, and a test only if it asks
/// for one.
pub(crate) fn wanted(args: &Args) -> bool {
    if args.demo.is_some() || args.startup_bench || args.page_bench {
        return false;
    }
    #[cfg(feature = "fault-switches")]
    if crate::faults::instance().is_some() {
        return crate::faults::tray();
    }
    true
}

/// The start is settled: the icon comes. Clicks on it go to `window`.
pub(crate) fn settled(
    source: Arc<dyn ProbeSource>,
    texts: Arc<Texts>,
    window: async_channel::Sender<Show>,
) {
    let work = move || {
        if let Err(error) = serve(&source, &texts, &window) {
            eprintln!("There is no icon in the tray: {error}");
            THERE.store(false, Ordering::Relaxed);
            if !instance::has_window() {
                startup::end(exit::OK, Ending::User);
            }
        }
    };
    if let Err(error) = thread::Builder::new().name("tray".into()).spawn(work) {
        eprintln!("There is no icon in the tray: {error}");
        if !instance::has_window() {
            startup::end(exit::OK, Ending::User);
        }
    }
}

/// Whether Tasklumen goes on without a window: the user wants it, and the icon is there.
pub(crate) fn stays() -> bool {
    let stay = settings::current().tray.stay;
    wants_to_stay(settings::are_read(), stay, *START.lock()) && THERE.load(Ordering::Relaxed)
}

/// While the settings are not read, nobody knows the answer of the user. Then the start with Windows
/// says the same: it only brings the icon, and who turns the icon off turns it off too.
fn wants_to_stay(are_read: bool, stay: Option<bool>, start: Start) -> bool {
    if are_read {
        stay == Some(true)
    } else {
        matches!(start, Start::On | Start::Refused(true))
    }
}

/// Whether the user has to be asked before the window closes. Not while the settings cannot be read:
/// perhaps they hold an answer, and a new one could not be kept.
pub(crate) fn has_to_ask() -> bool {
    settings::are_read() && settings::current().tray.stay.is_none() && THERE.load(Ordering::Relaxed)
}

/// The program ends: the icon goes with it. Otherwise it would stay until the pointer moves over it.
pub(crate) fn gone() {
    if let Some(tray) = TRAY.lock().as_ref() {
        tray.remove_icon();
    }
}

/// The icon goes, and the shortcut Ctrl+Alt+Esc is free, until [`come_back`].
pub(crate) fn step_aside() {
    ASIDE.store(true, Ordering::Relaxed);
    if let Some(tray) = TRAY.lock().as_ref() {
        tray.remove_icon();
        // Its thread lets go of the shortcut, and forgets that the icon was there.
        tray.look_again();
    }
}

/// The new version did not work: the icon comes again, as before.
pub(crate) fn come_back() {
    ASIDE.store(false, Ordering::Relaxed);
    if let Some(tray) = TRAY.lock().as_ref() {
        tray.look_again();
    }
}

/// A window could not be opened while there is an icon. The user hears it and gets Windows Task
/// Manager, from here unless somebody else opens it: `open_other`.
pub(crate) fn could_not_open(texts: &Texts, open_other: bool) {
    if let Some(tray) = TRAY.lock().as_ref() {
        tray.say(&word(texts, "tray-no-window"));
    }
    if open_other {
        in_background(open_inbox);
    }
}

/// What Settings and the question at the first close change.
pub(crate) struct Control;

impl TrayControl for Control {
    fn state(&self) -> TrayState {
        TrayState {
            stay: settings::current().tray.stay,
            shortcut: *SHORTCUT.lock(),
            start: *START.lock(),
            widget: widget::wanted(),
        }
    }

    fn set_stay(&self, stay: bool) {
        // Without an icon that start would show nothing.
        if !stay && autostart::is_on() {
            change_start(false);
        }
        // It would go with the window.
        if !stay {
            widget::choose(None);
        }
        if settings::change(|settings| settings.tray.stay = Some(stay))
            && let Some(tray) = TRAY.lock().as_ref()
        {
            tray.look_again();
        }
    }

    fn set_start(&self, start: bool) {
        // It only brings the icon.
        if change_start(start) && start {
            self.set_stay(true);
        }
    }

    fn set_widget(&self, size: Option<WidgetSize>) {
        if size.is_some() {
            self.set_stay(true);
        }
        widget::choose(size);
    }
}

/// The menu of the widget, at the pointer. It is here and not on the thread of the window, which
/// draws the widget meanwhile.
pub(crate) fn widget_menu() {
    if let Some(tray) = TRAY.lock().as_ref() {
        tray.widget_menu();
    }
}

/// Returns whether Windows allowed it.
fn change_start(on: bool) -> bool {
    let done = autostart::set(on);
    *START.lock() = match (done, on) {
        (false, _) => Start::Refused(autostart::is_on()),
        (true, true) => Start::On,
        (true, false) => Start::Off,
    };
    done
}

/// Somebody may have switched it in Task Manager or in Settings of Windows.
fn look_at_start() {
    let on = autostart::is_on();
    let mut start = START.lock();
    *start = match (*start, on) {
        // A refusal stays on the page until the next try.
        (Start::Refused(_), on) => Start::Refused(on),
        (_, true) => Start::On,
        (_, false) => Start::Off,
    };
}

fn word(texts: &Texts, id: &str) -> String {
    texts.text(id, &[]).unwrap_or_else(|| id.to_owned())
}

/// Runs until the program ends.
fn serve(
    source: &Arc<dyn ProbeSource>,
    texts: &Texts,
    window: &async_channel::Sender<Show>,
) -> windows::core::Result<()> {
    // It waits for the disk, which this thread may do.
    settings::load();
    let entry = |choice, name: &str| Some((choice, word(texts, name).into()));
    let menu = vec![
        entry(Choice::Open, "tray-open"),
        entry(Choice::WindowsTaskManager, "tray-windows"),
        None,
        entry(Choice::GiveUpAdmin, "tray-give-up-admin"),
        entry(Choice::Quit, "tray-quit"),
    ];
    let size = |size, name| entry(Choice::Widget(Some(size)), name);
    let widget_menu = vec![
        size(WidgetSize::Small, "widget-small"),
        size(WidgetSize::Medium, "widget-medium"),
        size(WidgetSize::Large, "widget-large"),
        None,
        entry(Choice::Open, "tray-open"),
        entry(Choice::Widget(None), "widget-hide"),
    ];
    let tray = Tray::open(menu, widget_menu, LOOK)?;
    *TRAY.lock() = Some(tray.handle());
    // The settings are read, so the widget can come.
    widget::changed();
    let mut chooser = Chooser::default();
    let mut alone: Option<Instant> = None;
    look_at_start();
    // Started only for the icon although the user does not want one: there is nothing to do.
    if !refresh(&tray, source, texts, &mut chooser) && !wants_icon() && !instance::has_window() {
        startup::end(exit::OK, Ending::User);
    }
    tray.serve(widget::wanted, |tray, event| match event {
        Event::ScreensChanged => widget::changed(),
        Event::Look => {
            widget::make_room();
            if instance::has_window() {
                look_at_start();
            }
            if refresh(tray, source, texts, &mut chooser) || instance::has_window() {
                alone = None;
            } else if alone.get_or_insert_with(Instant::now).elapsed() > UNREACHABLE {
                eprintln!("There is neither a window nor an icon, so Tasklumen ends.");
                startup::end(exit::OK, Ending::User);
            }
        }
        Event::Clicked(click) => open(window, Some(click)),
        Event::Chosen(Choice::Open) => open(window, None),
        Event::Chosen(Choice::WindowsTaskManager) => in_background(open_inbox),
        Event::Chosen(Choice::Quit) => startup::end(exit::OK, Ending::User),
        Event::Chosen(Choice::GiveUpAdmin) => crate::admin::give_up(),
        Event::Chosen(Choice::Widget(size)) => widget::choose(size),
    });
    Ok(())
}

/// The name and the finding, and whether Tasklumen may act as administrator (`service.md` 6.4).
fn tip(snapshot: Option<&Snapshot>, texts: &Texts) -> String {
    let tip = tasklumen_ui::in_short(snapshot, texts);
    if crate::admin::is_live() {
        format!("{tip}\n{}", tasklumen_ui::admin_in_tray(texts))
    } else {
        tip
    }
}

/// Only who said no has no icon.
fn wants_icon() -> bool {
    settings::current().tray.stay != Some(false)
}

/// Shows what the last reading says. Returns whether the icon is in the tray.
fn refresh(
    tray: &Tray,
    source: &Arc<dyn ProbeSource>,
    texts: &Texts,
    chooser: &mut Chooser,
) -> bool {
    let there = if wants_icon() && !ASIDE.load(Ordering::Relaxed) {
        let snapshot = source.latest();
        tray.show(Look {
            picture: chooser.next(snapshot.as_deref()),
            tip: tip(snapshot.as_deref(), texts),
        })
    } else {
        tray.hide();
        false
    };
    THERE.store(there, Ordering::Relaxed);
    let ours = tray.shortcut(there && may_take_the_shortcut());
    *SHORTCUT.lock() = match (there, ours) {
        (false, _) => Shortcut::Off,
        (true, true) => Shortcut::On,
        (true, false) => Shortcut::Taken,
    };
    there
}

/// A test never takes the shortcut away from the Tasklumen of the user.
#[cfg(feature = "fault-switches")]
fn may_take_the_shortcut() -> bool {
    crate::faults::instance().is_none()
}

#[cfg(not(feature = "fault-switches"))]
fn may_take_the_shortcut() -> bool {
    true
}

/// Asks for the window, or after a click on the icon for the small one. If its thread does not answer,
/// the user gets Windows Task Manager.
fn open(window: &async_channel::Sender<Show>, click: Option<Click>) {
    let (mut request, accepted) = Show::new(None, None);
    request.click = click;
    let sent = window.try_send(request).is_ok();
    in_background(move || {
        if !sent || accepted.recv_timeout(ANSWER).is_err() {
            eprintln!("The window does not answer.");
            open_inbox();
        }
    });
}

/// It can take some seconds.
fn open_inbox() {
    match inbox::open_inbox() {
        Ok(opened) => opened.wait(),
        Err(error) => eprintln!("Windows Task Manager could not be opened: {error}"),
    }
}

/// The icon must answer also while this waits.
fn in_background(work: impl FnOnce() + Send + 'static) {
    if let Err(error) = thread::Builder::new().name("tray-open".into()).spawn(work) {
        eprintln!("Nothing could be opened: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn while_the_settings_are_not_read_the_start_with_windows_answers() {
        for start in [Start::On, Start::Refused(true)] {
            assert!(wants_to_stay(false, None, start), "{start:?}");
            assert!(!wants_to_stay(true, None, start), "{start:?}");
            assert!(!wants_to_stay(true, Some(false), start), "{start:?}");
        }
        for start in [Start::Off, Start::Refused(false)] {
            assert!(!wants_to_stay(false, None, start), "{start:?}");
            assert!(wants_to_stay(true, Some(true), start), "{start:?}");
        }
    }
}

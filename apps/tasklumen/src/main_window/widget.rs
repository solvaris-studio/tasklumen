//! The window of the floating widget (`system-surfaces.md` 2.5). It comes and goes with the choice of
//! the user in Settings, or in its own menu, and stands where the user left it.

use super::{Shell, attach};
use crate::{
    settings,
    tray::{self, Screen, edges, known_to_windows, round},
};
use parking_lot::Mutex;
use std::{
    cell::{Cell, RefCell},
    ptr,
    rc::Rc,
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
    time::{Duration, Instant},
};
use tasklumen_core::model::Consumer;
use tasklumen_ui::{
    Goes, Widget, WidgetSize, WidgetStarted,
    gpui_kit::{
        self, AnyWindowHandle, App, AppContext as _, AsyncApp, Bounds, Entity, Window,
        WindowBounds, WindowId, WindowKind, WindowOptions, px, size,
    },
};
use windows::Win32::{
    Foundation::{HWND, LPARAM, RECT, WPARAM},
    System::Threading::{GetCurrentProcessId, GetCurrentThreadId},
    UI::{
        Input::KeyboardAndMouse::ReleaseCapture,
        WindowsAndMessaging::{
            GUI_INMOVESIZE, GUITHREADINFO, GWL_STYLE, GetClassNameW, GetForegroundWindow,
            GetGUIThreadInfo, GetWindowLongPtrW, GetWindowRect, GetWindowThreadProcessId,
            HTCAPTION, PostMessageW, SC_MOVE, SW_HIDE, SW_SHOWNA, ShowWindow, ShowWindowAsync,
            WM_SYSCOMMAND, WS_CAPTION,
        },
    },
};

/// So often it looks whether the user still drags the widget.
const DRAGS: Duration = Duration::from_millis(50);
/// If Windows has not begun to move it by then, it does not do it at all.
const BEGINS: Duration = Duration::from_secs(1);

/// Wakes the thread of the windows after a change. One waiting note is enough.
static CHANGES: Mutex<Option<async_channel::Sender<()>>> = Mutex::new(None);
/// The window, for the thread of the tray. 0: there is none.
static WINDOW: AtomicUsize = AtomicUsize::new(0);
/// It makes room for a program that fills the screen.
static MADE_ROOM: AtomicBool = AtomicBool::new(false);

/// The size that the user wants, or `None` without a widget.
pub(crate) fn wanted() -> Option<WidgetSize> {
    settings::current().widget.size()
}

pub(crate) fn choose(size: Option<WidgetSize>) {
    if wanted() != size && settings::change(|settings| settings.widget.set_size(size)) {
        changed();
    }
}

/// The settings or the screens changed.
pub(crate) fn changed() {
    if let Some(changes) = CHANGES.lock().as_ref() {
        // Full: the last note is still waiting, and what it finds then is the newest.
        let _ = changes.try_send(());
    }
}

/// What tells the thread of the windows about changes.
pub(super) fn changes() -> async_channel::Receiver<()> {
    let (sender, receiver) = async_channel::bounded(1);
    *CHANGES.lock() = Some(sender);
    receiver
}

/// A game, a film or a presentation that fills the screen of the widget is not covered by it. On a
/// locked PC the widget goes as well, and nothing is read for it.
pub(crate) fn make_room() {
    #[cfg(feature = "fault-switches")]
    if crate::faults::widget_stays() {
        return;
    }
    let window = HWND(ptr::with_exposed_provenance_mut(
        WINDOW.load(Ordering::Relaxed),
    ));
    if window.is_invalid() {
        return;
    }
    let is_in_the_way = fills_the_screen_of(window);
    if MADE_ROOM.swap(is_in_the_way, Ordering::Relaxed) != is_in_the_way {
        let how = if is_in_the_way { SW_HIDE } else { SW_SHOWNA };
        // SAFETY: Windows checks the window. It belongs to another thread, which may be busy.
        let _ = unsafe { ShowWindowAsync(window, how) };
    }
}

/// Whether the window in front, of another program, covers the screen on which this one is.
fn fills_the_screen_of(widget: HWND) -> bool {
    // SAFETY: the function only returns the window, or none.
    let front = unsafe { GetForegroundWindow() };
    let (mut process, mut at, mut class) = (0, RECT::default(), [0; 32]);
    // SAFETY: Windows checks the windows, and writes into what outlives the calls.
    let (length, style) = unsafe {
        GetWindowThreadProcessId(front, Some(&raw mut process));
        if process == 0
            || process == GetCurrentProcessId()
            || GetWindowRect(front, &raw mut at).is_err()
        {
            return false;
        }
        (
            GetClassNameW(front, &mut class),
            GetWindowLongPtrW(front, GWL_STYLE),
        )
    };
    let class = String::from_utf16_lossy(&class[..usize::try_from(length).unwrap_or(0)]);
    // A maximized window covers the screen too if the taskbar hides by itself.
    let has_caption = style as u32 & WS_CAPTION.0 == WS_CAPTION.0;
    !has_caption
        && !is_desktop(&class)
        && Screen::of(front) == Screen::of(widget)
        && Screen::of(widget).is_some_and(|screen| screen.is_covered_by(at))
}

/// The desktop is a window that fills the screen, with one of these two names.
fn is_desktop(class: &str) -> bool {
    matches!(class, "Progman" | "WorkerW")
}

/// The widget that is open now.
#[derive(Default)]
pub(super) struct Floating {
    window: Cell<Option<AnyWindowHandle>>,
    view: RefCell<Option<Entity<Widget>>>,
    known: Cell<Option<HWND>>,
    /// The width and the height that it needs.
    fits: Cell<(f32, f32)>,
    is_shown: Cell<bool>,
    /// The user drags it: only the pointer says where it is.
    is_dragged: Cell<bool>,
}

impl Floating {
    /// Returns whether it was this window that closed.
    pub(super) fn closed(&self, closed: WindowId) -> bool {
        let is_it = (self.window.get()).is_some_and(|window| window.window_id() == closed);
        if is_it {
            WINDOW.store(0, Ordering::Relaxed);
            MADE_ROOM.store(false, Ordering::Relaxed);
            self.window.set(None);
            self.view.take();
            self.known.set(None);
            self.fits.set((0., 0.));
            self.is_shown.set(false);
            self.is_dragged.set(false);
        }
        is_it
    }

    /// Puts it where the user left it, in the size that it needs, and shows it the first time. Not
    /// while the library is at work: Windows tells the window at once.
    fn place(&self) {
        let (Some(window), (wide, high)) = (self.known.get(), self.fits.get()) else {
            return;
        };
        if high == 0. || self.is_dragged.get() {
            return;
        }
        let settings = settings::current().widget;
        let Some(screen) = Screen::named(settings.screen()) else {
            return;
        };
        let spot = screen.spot(settings.place(&screen.name));
        if let Err(error) = spot.place(window, wide, high) {
            eprintln!("The widget is not in its place: {error}");
        }
        if !self.is_shown.replace(true) {
            // SAFETY: Windows checks the window. It does not become the active one.
            let _ = unsafe { ShowWindow(window, SW_SHOWNA) };
            WINDOW.store(window.0.expose_provenance(), Ordering::Relaxed);
        }
    }

    /// The user let it go: it stays there, also the next time.
    fn dropped(&self) {
        self.is_dragged.set(false);
        let Some(window) = self.known.get() else {
            return;
        };
        if let (Some(screen), Ok(at)) = (Screen::of(window), edges(window)) {
            let place = screen.place_of(at);
            settings::change(|settings| settings.widget.set_place(&screen.name, place));
        }
        // What it says may have changed meanwhile, or it was left beyond the edge.
        self.place();
    }
}

impl Shell {
    /// Follows the choice of the user until the program ends.
    pub(super) async fn follow_the_widget(
        self: Rc<Self>,
        changes: async_channel::Receiver<()>,
        cx: &mut AsyncApp,
    ) {
        while changes.recv().await.is_ok() {
            let view = self.widget.view.borrow().clone();
            match (wanted(), self.widget.window.get(), view) {
                (Some(size), Some(_), Some(view)) => {
                    cx.update(|cx| view.update(cx, |view, cx| view.set_size(size, cx)));
                    self.widget.place();
                }
                (Some(size), ..) => {
                    if let Err(error) = self.open_widget(size, cx).await {
                        eprintln!("The widget could not be opened: {error:#}");
                    }
                }
                (None, Some(window), _) => {
                    let _ = cx.update_window(window, |_, window, _| window.remove_window());
                }
                (None, None, _) => {}
            }
        }
    }

    async fn open_widget(
        self: &Rc<Self>,
        size: WidgetSize,
        cx: &mut AsyncApp,
    ) -> anyhow::Result<()> {
        attach(cx).await?;
        if let Some(live) = &self.live {
            live.before_window_opens(Consumer::Widget);
        }
        let shell = self.clone();
        let opening = cx.update(|cx| {
            gpui_kit::open_window(options(), cx, move |window, cx| {
                let view = shell.widget_view(size, window, cx);
                shell.widget.window.set(Some(window.window_handle()));
                shell.widget.known.set(known_to_windows(window));
                shell.widget.view.replace(Some(view.clone()));
                view
            })
        });
        opening.await?;
        Ok(())
    }

    fn widget_view(
        self: &Rc<Self>,
        size: WidgetSize,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<Widget> {
        // Windows 10 has no round corners.
        let is_round = self.source.statics().os_build >= 22_000;
        let (opens, drags, fits) = (self.clone(), self.clone(), self.clone());
        let started = WidgetStarted {
            size,
            is_round,
            open: Rc::new(move |_, cx| {
                let shell = opens.clone();
                cx.spawn(async move |cx| shell.go(Goes::Open, cx).await)
                    .detach();
            }),
            drag: Rc::new(move |_, cx| {
                let shell = drags.clone();
                cx.spawn(async move |cx| shell.drag_widget(cx).await)
                    .detach();
            }),
            menu: Rc::new(|_, _| tray::widget_menu()),
            fit: Rc::new(move |wide, high, _, cx| {
                let shell = fits.clone();
                cx.spawn(async move |_| {
                    let is_first = shell.widget.fits.replace((wide, high)).1 == 0.;
                    if let Some(window) = shell.widget.known.get().filter(|_| is_round && is_first)
                    {
                        let _ = round(window);
                    }
                    shell.widget.place();
                })
                .detach();
            }),
        };
        let (source, texts) = (self.source.clone(), self.texts.clone());
        cx.new(|cx| Widget::new(source, texts, started, window, cx))
    }

    /// Lets Windows move it with the pointer, and keeps its place once the button is up.
    async fn drag_widget(self: &Rc<Self>, cx: &mut AsyncApp) {
        let widget = &self.widget;
        let Some(window) = widget.known.get() else {
            return;
        };
        widget.is_dragged.set(true);
        // The same as a press on a title bar, which this window does not have.
        let how = WPARAM((SC_MOVE | HTCAPTION) as usize);
        // SAFETY: the message has no pointer in it, and Windows checks the window.
        let asked = unsafe {
            let _ = ReleaseCapture();
            PostMessageW(Some(window), WM_SYSCOMMAND, how, LPARAM(0))
        };
        let (since, mut has_begun) = (Instant::now(), false);
        while asked.is_ok() {
            cx.background_executor().timer(DRAGS).await;
            let moves = is_moving();
            if has_begun && !moves || !has_begun && !moves && since.elapsed() > BEGINS {
                break;
            }
            has_begun |= moves;
        }
        widget.dropped();
    }
}

/// Whether the user moves a window of this thread.
fn is_moving() -> bool {
    let mut info = GUITHREADINFO {
        cbSize: size_of::<GUITHREADINFO>() as u32,
        ..GUITHREADINFO::default()
    };
    // SAFETY: Windows writes into the structure, which says how long it is.
    unsafe { GetGUIThreadInfo(GetCurrentThreadId(), &raw mut info) }.is_ok()
        && info.flags.contains(GUI_INMOVESIZE)
}

/// It opens hidden, and is shown once it has its size and its place. It is on top of other windows, and
/// neither in the taskbar nor in Alt+Tab.
fn options() -> WindowOptions {
    let bounds = Bounds::new(Default::default(), size(px(304.), px(160.)));
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: None,
        show: false,
        focus: false,
        kind: WindowKind::PopUp,
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_desktop_is_no_program_that_fills_the_screen() {
        assert!(is_desktop("Progman") && is_desktop("WorkerW"));
        assert!(!is_desktop("Chrome_WidgetWin_1"));
    }
}

//! What Windows needs for the icon: a hidden window, the icon itself, its menu and the shortcut.

use super::{
    picture::{Ground, Picture, drawing},
    spot::{self, Spot},
};
use std::{
    cell::{Cell, RefCell},
    mem, ptr,
    sync::atomic::{AtomicU32, Ordering},
    time::{Duration, Instant},
};
use tasklumen_ipc::win::registry::{Hive, Registry as _};
use tasklumen_ui::WidgetSize;
use windows::{
    Win32::{
        Foundation::{ERROR_CLASS_ALREADY_EXISTS, HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM},
        Graphics::Gdi::{COLOR_WINDOWTEXT, GetSysColor},
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW},
            HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi},
            Input::KeyboardAndMouse::{
                GetDoubleClickTime, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, RegisterHotKey,
                UnregisterHotKey, VK_ESCAPE,
            },
            Shell::{
                NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIIF_WARNING, NIM_ADD,
                NIM_DELETE, NIM_MODIFY, NIM_SETVERSION, NIN_SELECT, NOTIFYICON_VERSION_4,
                NOTIFYICONDATAW, Shell_NotifyIconW,
            },
            WindowsAndMessaging::{
                AppendMenuW, CreateIconFromResourceEx, CreatePopupMenu, CreateWindowExW,
                DefWindowProcW, DestroyIcon, DestroyMenu, DispatchMessageW, GetCursorPos,
                GetMessageW, HICON, LR_DEFAULTCOLOR, MF_CHECKED, MF_SEPARATOR, MF_STRING, MSG,
                PostMessageW, RegisterClassW, RegisterWindowMessageW, SM_CXSMICON,
                SPI_GETHIGHCONTRAST, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SetCoalescableTimer,
                SetForegroundWindow, SetMenuDefaultItem, SystemParametersInfoW, TPM_NONOTIFY,
                TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenuEx, WINDOW_STYLE, WM_APP, WM_CLOSE,
                WM_CONTEXTMENU, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_ENDSESSION, WM_HOTKEY, WM_NULL,
                WM_QUERYENDSESSION, WM_SETTINGCHANGE, WM_SYSCOLORCHANGE, WM_THEMECHANGED, WM_TIMER,
                WNDCLASSW, WS_EX_TOOLWINDOW,
            },
        },
    },
    core::{Error, HSTRING, PCWSTR, Result, w},
};

/// The name of the class of the hidden window (`contracts.md` 4).
const CLASS: PCWSTR = w!("Tasklumen.Tray");
/// The number of the only icon, the only shortcut and the only timer of this window.
const ICON: u32 = 1;
const SHORTCUT: i32 = 1;
const TIMER: usize = 1;
/// Windows may ring the timer so much later, together with others, in milliseconds.
const LATER: u32 = 500;
/// Something happened to the icon.
const ICON_USED: u32 = WM_APP + 1;
/// The settings changed.
const LOOK_AGAIN: u32 = WM_APP + 2;
/// The taskbar may look different now.
const TASKBAR_CHANGED: u32 = WM_APP + 3;
/// The widget wants its menu.
const WIDGET_MENU: u32 = WM_APP + 4;
/// `NIN_SELECT | NINF_KEY`, which the crate does not name: Enter or the space bar.
const NIN_KEYSELECT: u32 = NIN_SELECT | 1;

const THEME: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";

/// The message with which Explorer says that it started again, and that the new taskbar knows no
/// icons yet. 0 until Windows gave its number.
static EXPLORER_STARTED: AtomicU32 = AtomicU32::new(0);

thread_local! {
    /// While the menu is open, Windows hands out the messages of this thread by itself.
    static MENU_IS_OPEN: Cell<bool> = const { Cell::new(false) };
    /// A [`TASKBAR_CHANGED`] that Windows handed out meanwhile, past [`Tray::serve`]: its `wParam`.
    static MISSED: Cell<Option<usize>> = const { Cell::new(None) };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Choice {
    Open,
    WindowsTaskManager,
    Quit,
    /// Ends the approval of an administrator. Only while there is one.
    GiveUpAdmin,
    /// The size of the widget, or none.
    Widget(Option<WidgetSize>),
}

/// The entries of a menu. `None` is a line between them.
pub(super) type Menu = Vec<Option<(Choice, HSTRING)>>;

pub(super) enum Event {
    /// Another screen, resolution, scaling or place of the taskbar.
    ScreensChanged,
    /// It is time to look at the last reading, or something about the taskbar changed.
    Look,
    Chosen(Choice),
    /// A click on the icon, or Enter.
    Clicked(Click),
}

/// A click on the icon.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Click {
    pub(crate) at: Instant,
    /// Enter or the space bar, with the focus on the icon.
    pub(crate) by_key: bool,
    /// Two clicks within this time are a double click.
    pub(crate) double: Duration,
    /// Where the small window belongs. Nothing if Windows does not know its screens.
    pub(crate) spot: Option<Spot>,
}

/// What the icon shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Look {
    pub(super) picture: Picture,
    pub(super) tip: String,
}

/// For the other threads: the window that the icon belongs to.
pub(super) struct Handle(usize);

impl Handle {
    fn window(&self) -> HWND {
        HWND(ptr::with_exposed_provenance_mut(self.0))
    }

    pub(super) fn remove_icon(&self) {
        let data = describe(self.window());
        // SAFETY: the description lives as long as the call. Windows checks the window.
        let _ = unsafe { Shell_NotifyIconW(NIM_DELETE, &raw const data) };
    }

    /// A message of Windows beside the icon.
    pub(super) fn say(&self, text: &str) {
        let mut data = describe(self.window());
        data.uFlags = NIF_INFO;
        data.dwInfoFlags = NIIF_WARNING;
        copy(text, &mut data.szInfo);
        copy("Tasklumen", &mut data.szInfoTitle);
        // SAFETY: as above.
        let _ = unsafe { Shell_NotifyIconW(NIM_MODIFY, &raw const data) };
    }

    pub(super) fn look_again(&self) {
        // SAFETY: the message has no pointer in it.
        let _ = unsafe { PostMessageW(Some(self.window()), LOOK_AGAIN, WPARAM(0), LPARAM(0)) };
    }

    pub(super) fn widget_menu(&self) {
        // SAFETY: as above.
        let _ = unsafe { PostMessageW(Some(self.window()), WIDGET_MENU, WPARAM(0), LPARAM(0)) };
    }
}

/// It belongs to the thread that opened it, and lives until the program ends.
pub(super) struct Tray {
    window: HWND,
    menu: Menu,
    widget_menu: Menu,
    /// What Windows shows now, on which taskbar, and how large in pixels.
    shown: RefCell<Option<(Look, Ground, u32)>>,
    icon: Cell<HICON>,
    has_shortcut: Cell<bool>,
    ground: Cell<Ground>,
    /// It was said once that the taskbar does not take the icon.
    has_complained: Cell<bool>,
}

impl Tray {
    /// `every`: how often [`Event::Look`] comes.
    pub(super) fn open(menu: Menu, widget_menu: Menu, every: Duration) -> Result<Self> {
        // SAFETY: the text is a constant that ends with a zero.
        let started = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) };
        EXPLORER_STARTED.store(started, Ordering::Relaxed);
        // SAFETY: without a name, it is the program itself, which is never unloaded.
        let program = HINSTANCE(unsafe { GetModuleHandleW(None) }?.0);
        let kind = WNDCLASSW {
            lpfnWndProc: Some(procedure),
            hInstance: program,
            lpszClassName: CLASS,
            ..WNDCLASSW::default()
        };
        // SAFETY: the name is a constant that ends with a zero. The function has the right type and
        // never goes away.
        if unsafe { RegisterClassW(&raw const kind) } == 0 {
            let error = Error::from_thread();
            if error.code() != ERROR_CLASS_ALREADY_EXISTS.to_hresult() {
                return Err(error);
            }
        }
        // An ordinary window that is never shown: one only for messages does not hear that Explorer
        // started again.
        // SAFETY: both texts are constants that end with a zero.
        let window = unsafe {
            CreateWindowExW(
                WS_EX_TOOLWINDOW,
                CLASS,
                w!("Tasklumen"),
                WINDOW_STYLE::default(),
                0,
                0,
                0,
                0,
                None,
                None,
                Some(program),
                None,
            )
        }?;
        let every = u32::try_from(every.as_millis()).unwrap_or(u32::MAX);
        // SAFETY: the window is ours, and there is no function to call.
        if unsafe { SetCoalescableTimer(Some(window), TIMER, every, None, LATER) } == 0 {
            return Err(Error::from_thread());
        }
        Ok(Self {
            window,
            menu,
            widget_menu,
            shown: RefCell::new(None),
            icon: Cell::new(HICON::default()),
            has_shortcut: Cell::new(false),
            ground: Cell::new(ground()),
            has_complained: Cell::new(false),
        })
    }

    pub(super) fn handle(&self) -> Handle {
        Handle(self.window.0.expose_provenance())
    }

    /// Puts the icon into the tray, or changes it if it looks different now. Returns whether it is
    /// there.
    pub(super) fn show(&self, look: Look) -> bool {
        let (ground, size) = (self.ground.get(), self.size());
        let mut shown = self.shown.borrow_mut();
        let there = shown.is_some();
        if shown
            .as_ref()
            .is_some_and(|(last, on, at)| (last, *on, *at) == (&look, ground, size))
        {
            return true;
        }
        let Some(icon) = load(look.picture, ground, size) else {
            return there;
        };
        let mut data = describe(self.window);
        data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP;
        data.uCallbackMessage = ICON_USED;
        data.hIcon = icon;
        copy(&look.tip, &mut data.szTip);
        #[cfg(feature = "fault-switches")]
        if crate::faults::no_icon() {
            free(icon);
            return false;
        }
        // First as if it were there: "TaskbarCreated" also comes when the scaling of the main screen
        // changes, and then the icon is still there, so that adding it could be refused.
        // SAFETY: the description and the icon live as long as the call.
        let mut done = unsafe { Shell_NotifyIconW(NIM_MODIFY, &raw const data) }.as_bool();
        if !done {
            // SAFETY: as above.
            done = unsafe { Shell_NotifyIconW(NIM_ADD, &raw const data) }.as_bool();
            if done {
                data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
                // SAFETY: as above.
                let _ = unsafe { Shell_NotifyIconW(NIM_SETVERSION, &raw const data) };
            }
        }
        if !done && !self.has_complained.replace(true) {
            eprintln!(
                "The taskbar does not take the icon: {}",
                Error::from_thread()
            );
        }
        // Windows shows the new one now, or none of ours at all.
        free(self.icon.replace(icon));
        *shown = done.then_some((look, ground, size));
        done
    }

    pub(super) fn hide(&self) {
        if self.shown.take().is_some() {
            self.handle().remove_icon();
        }
        free(self.icon.take());
    }

    /// Takes Ctrl+Alt+Esc, or gives it back. Returns whether it is ours now; if it is wanted and not
    /// ours, another program has it.
    pub(super) fn shortcut(&self, wanted: bool) -> bool {
        if wanted != self.has_shortcut.get() {
            let has = if wanted {
                let keys = MOD_CONTROL | MOD_ALT | MOD_NOREPEAT;
                let escape = u32::from(VK_ESCAPE.0);
                // SAFETY: the window belongs to this thread.
                unsafe { RegisterHotKey(Some(self.window), SHORTCUT, keys, escape) }.is_ok()
            } else {
                // SAFETY: as above.
                let _ = unsafe { UnregisterHotKey(Some(self.window), SHORTCUT) };
                false
            };
            self.has_shortcut.set(has);
        }
        self.has_shortcut.get()
    }

    /// Waits for what happens until the program ends. Everything is handled here and not in
    /// [`procedure`], so that nothing runs inside of something else.
    ///
    /// `size`: that of the widget, for its menu.
    pub(super) fn serve(
        &self,
        size: fn() -> Option<WidgetSize>,
        mut handle: impl FnMut(&Self, Event),
    ) {
        let mut message = MSG::default();
        // SAFETY: the message lives as long as the call.
        while unsafe { GetMessageW(&raw mut message, None, 0, 0) }.0 > 0 {
            match message.message {
                WM_TIMER | LOOK_AGAIN => handle(self, Event::Look),
                TASKBAR_CHANGED => {
                    if message.wParam.0 != 0 {
                        // A new taskbar has none of the icons of the old one.
                        self.shown.take();
                    }
                    self.ground.set(ground());
                    handle(self, Event::ScreensChanged);
                    handle(self, Event::Look);
                }
                WM_HOTKEY => handle(self, Event::Chosen(Choice::Open)),
                WIDGET_MENU => {
                    let mut at = POINT::default();
                    // SAFETY: Windows writes into the structure.
                    let known = unsafe { GetCursorPos(&raw mut at) }.is_ok();
                    let now = Choice::Widget(size());
                    if let Some(choice) = known
                        .then(|| self.ask(&self.widget_menu, Some(now), at))
                        .flatten()
                    {
                        handle(self, Event::Chosen(choice));
                    }
                }
                ICON_USED => {
                    if let Some(event) = self.used(message.wParam, message.lParam) {
                        handle(self, event);
                    }
                }
                // SAFETY: the message is passed on as it came.
                _ => _ = unsafe { DispatchMessageW(&raw const message) },
            }
        }
    }

    /// With version 4, the low word of `lparam` is what happened, and `wparam` is where.
    fn used(&self, wparam: WPARAM, lparam: LPARAM) -> Option<Event> {
        match (lparam.0 & 0xFFFF) as u32 {
            what @ (NIN_SELECT | NIN_KEYSELECT) => Some(Event::Clicked(Click {
                at: Instant::now(),
                by_key: what == NIN_KEYSELECT,
                // SAFETY: the call only returns a number.
                double: Duration::from_millis(unsafe { GetDoubleClickTime() }.into()),
                spot: spot::at_icon(self.window, ICON),
            })),
            WM_CONTEXTMENU => {
                let at = POINT {
                    x: i32::from(wparam.0 as u16 as i16),
                    y: i32::from((wparam.0 >> 16) as u16 as i16),
                };
                self.ask(&self.menu, None, at).map(Event::Chosen)
            }
            _ => None,
        }
    }

    /// Shows the menu and waits for the choice. `now` is what is chosen already.
    fn ask(&self, entries: &Menu, now: Option<Choice>, at: POINT) -> Option<Choice> {
        MENU_IS_OPEN.set(true);
        // SAFETY: the menu is ours and is destroyed below. The names live as long as `self`. The
        // window must be in front, or the menu would stay open after a click elsewhere, and the empty
        // message ends that again; both are what Windows asks for.
        let chosen = unsafe {
            let menu = CreatePopupMenu();
            if let Ok(menu) = menu {
                for (at, entry) in entries.iter().enumerate() {
                    let Some((choice, name)) = entry else {
                        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
                        continue;
                    };
                    if *choice == Choice::GiveUpAdmin && !crate::admin::is_live() {
                        continue;
                    }
                    let mut flags = MF_STRING;
                    if Some(*choice) == now {
                        flags |= MF_CHECKED;
                    }
                    let _ = AppendMenuW(menu, flags, at + 1, name);
                    if *choice == Choice::Open {
                        let _ = SetMenuDefaultItem(menu, at as u32 + 1, 0);
                    }
                }
                let _ = SetForegroundWindow(self.window);
                let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
                let chosen = TrackPopupMenuEx(menu, flags.0, at.x, at.y, self.window, None);
                let _ = PostMessageW(Some(self.window), WM_NULL, WPARAM(0), LPARAM(0));
                let _ = DestroyMenu(menu);
                chosen.0
            } else {
                0
            }
        };
        self.menu_closed();
        let chosen = usize::try_from(chosen).ok()?.checked_sub(1)?;
        let (choice, _) = entries.get(chosen)?.as_ref()?;
        Some(*choice)
    }

    /// What was reported while the menu was open went past [`Self::serve`], so it comes again.
    fn menu_closed(&self) {
        MENU_IS_OPEN.set(false);
        let Some(new) = MISSED.take() else {
            return self.handle().look_again();
        };
        // SAFETY: the message has no pointer in it.
        let _ = unsafe { PostMessageW(Some(self.window), TASKBAR_CHANGED, WPARAM(new), LPARAM(0)) };
    }

    /// The size of an icon in the tray of the main screen, in pixels.
    fn size(&self) -> u32 {
        // SAFETY: the window is open. It lies on the main screen, where the tray is.
        let size = unsafe { GetSystemMetricsForDpi(SM_CXSMICON, GetDpiForWindow(self.window)) };
        u32::try_from(size).unwrap_or(16).max(16)
    }
}

/// Windows calls it with every message that is sent to the window. What matters goes into the queue,
/// for [`Tray::serve`].
unsafe extern "system" fn procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let queue = |message: u32, wparam: WPARAM, lparam: LPARAM| {
        // SAFETY: none of these messages has a pointer in it.
        let _ = unsafe { PostMessageW(Some(window), message, wparam, lparam) };
    };
    match message {
        // Yes: nothing here stops the user from leaving. The window of the probe saves and ends.
        WM_QUERYENDSESSION => return LRESULT(1),
        // Any program may ask every window to close, and this one would really go.
        WM_ENDSESSION | WM_CLOSE => return LRESULT(0),
        ICON_USED => {
            // The menu is the answer to the last one. In the queue, Windows would hand it out again
            // and again until the menu closes.
            if !MENU_IS_OPEN.get() {
                queue(ICON_USED, wparam, lparam);
            }
            return LRESULT(0);
        }
        // `serve` takes it from the queue, unless a menu is open.
        TASKBAR_CHANGED => {
            // A new taskbar counts more than one that only looks different.
            MISSED.set(MISSED.get().max(Some(wparam.0)));
            return LRESULT(0);
        }
        WM_SETTINGCHANGE | WM_THEMECHANGED | WM_SYSCOLORCHANGE | WM_DPICHANGED
        | WM_DISPLAYCHANGE => {
            queue(TASKBAR_CHANGED, WPARAM(0), LPARAM(0));
        }
        0xC000.. if message == EXPLORER_STARTED.load(Ordering::Relaxed) => {
            queue(TASKBAR_CHANGED, WPARAM(1), LPARAM(0));
        }
        _ => {}
    }
    // SAFETY: the message is passed on as it came.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

fn describe(window: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: window,
        uID: ICON,
        ..NOTIFYICONDATAW::default()
    }
}

/// As much of the text as fits before the zero at the end, and never half a character.
fn copy(text: &str, to: &mut [u16]) {
    let room = to.len().saturating_sub(1);
    let mut at = 0;
    for letter in text.chars() {
        let mut units = [0; 2];
        let units = letter.encode_utf16(&mut units);
        if at + units.len() > room {
            break;
        }
        to[at..at + units.len()].copy_from_slice(units);
        at += units.len();
    }
    to[at..].fill(0);
}

fn load(picture: Picture, ground: Ground, size: u32) -> Option<HICON> {
    let (png, real) = drawing(picture, ground, size)?;
    let real = i32::try_from(real).ok()?;
    // SAFETY: Windows reads a PNG file of the length it is told.
    unsafe { CreateIconFromResourceEx(png, true, 0x0003_0000, real, real, LR_DEFAULTCOLOR) }
        .inspect_err(|error| eprintln!("The icon of the tray cannot be made: {error}"))
        .ok()
}

fn free(icon: HICON) {
    if !icon.is_invalid() {
        // SAFETY: we made it, and nobody uses it any more.
        let _ = unsafe { DestroyIcon(icon) };
    }
}

/// The taskbar as the user has it now.
fn ground() -> Ground {
    let mut contrast = HIGHCONTRASTW {
        cbSize: mem::size_of::<HIGHCONTRASTW>() as u32,
        ..HIGHCONTRASTW::default()
    };
    // SAFETY: Windows writes into the structure, which says how long it is.
    let asked = unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            contrast.cbSize,
            Some((&raw mut contrast).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS::default(),
        )
    };
    let has_contrast = asked.is_ok() && contrast.dwFlags.contains(HCF_HIGHCONTRASTON);
    // SAFETY: the call only returns a number.
    let text = has_contrast.then(|| unsafe { GetSysColor(COLOR_WINDOWTEXT) });
    let user = Hive::current_user();
    let setting = |name: &str| user.number(THEME, name).ok().flatten();
    ground_of(
        text,
        setting("SystemUsesLightTheme"),
        setting("ColorPrevalence"),
    )
}

/// `contrast`: the colour of text in a contrast theme, as `0x00BBGGRR`. Without a value the taskbar is
/// dark, as it was before Windows had a light one.
fn ground_of(contrast: Option<u32>, light: Option<u32>, accent: Option<u32>) -> Ground {
    if let Some(text) = contrast {
        let [red, green, blue, _] = text.to_le_bytes().map(u32::from);
        return if 299 * red + 587 * green + 114 * blue > 127_500 {
            Ground::White
        } else {
            Ground::Black
        };
    }
    match (light, accent) {
        (Some(1..), _) => Ground::Light,
        // Windows shows its accent colour only on a dark taskbar, as a dark shade.
        (_, Some(1..)) => Ground::Accent,
        _ => Ground::Dark,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::{
        DestroyWindow, PM_REMOVE, PeekMessageW, SendMessageW,
    };

    #[test]
    fn the_icon_fits_the_taskbar() {
        assert_eq!(ground_of(None, None, None), Ground::Dark);
        assert_eq!(ground_of(None, Some(0), Some(0)), Ground::Dark);
        assert_eq!(ground_of(None, Some(0), Some(1)), Ground::Accent);
        assert_eq!(ground_of(None, Some(1), Some(1)), Ground::Light);
        assert_eq!(ground_of(Some(0x00FF_FFFF), Some(1), None), Ground::White);
        assert_eq!(ground_of(Some(0), Some(0), None), Ground::Black);
        // Yellow text, as in an old contrast theme.
        assert_eq!(ground_of(Some(0x0000_FFFF), None, None), Ground::White);
    }

    /// Explorer starts again while the menu is open: the menu hands out the messages of the thread by
    /// itself, and `serve` must hear afterwards that the new taskbar has no icon yet.
    #[test]
    fn a_new_taskbar_is_not_forgotten_while_the_menu_is_open() {
        let tray = Tray::open(Vec::new(), Vec::new(), Duration::from_secs(60)).unwrap();
        let next = |message: u32| {
            let mut found = MSG::default();
            // SAFETY: the message lives as long as the call.
            let there = unsafe {
                PeekMessageW(
                    &raw mut found,
                    Some(tray.window),
                    message,
                    message,
                    PM_REMOVE,
                )
            };
            there.as_bool().then_some(found)
        };
        let send = |message: u32| {
            // SAFETY: the window is ours, and the message has no pointer in it.
            unsafe { SendMessageW(tray.window, message, None, None) };
        };
        MENU_IS_OPEN.set(true);
        // The new taskbar, and then new colours.
        send(EXPLORER_STARTED.load(Ordering::Relaxed));
        send(WM_THEMECHANGED);
        let mut handed_out = 0;
        while let Some(message) = next(TASKBAR_CHANGED) {
            // SAFETY: the message is passed on as it came.
            unsafe { DispatchMessageW(&raw const message) };
            handed_out += 1;
        }
        assert!(handed_out >= 2);
        tray.menu_closed();
        let again = next(TASKBAR_CHANGED).expect("`serve` hears of it");
        assert_eq!(again.wParam, WPARAM(1), "a new taskbar");
        assert!(next(TASKBAR_CHANGED).is_none(), "once");

        // Otherwise a look is enough.
        while next(LOOK_AGAIN).is_some() {}
        MENU_IS_OPEN.set(true);
        tray.menu_closed();
        assert!(next(TASKBAR_CHANGED).is_none() && next(LOOK_AGAIN).is_some());
        // SAFETY: the window is ours, and nobody uses it any more.
        unsafe { DestroyWindow(tray.window) }.unwrap();
    }

    #[test]
    fn a_long_text_is_cut_between_characters() {
        let mut to = [7; 6];
        copy("abc", &mut to);
        assert_eq!(to, [97, 98, 99, 0, 0, 0]);
        copy("abcd\u{1F600}", &mut to);
        assert_eq!(to, [97, 98, 99, 100, 0, 0]);
        copy("abc\u{1F600}", &mut to);
        assert_eq!(to, [97, 98, 99, 0xD83D, 0xDE00, 0]);
    }

    #[test]
    fn windows_makes_an_icon_of_every_picture() {
        let levels = (0..5).map(Picture::Level);
        for picture in levels.chain([Picture::NoReading, Picture::Attention]) {
            for size in [16, 24, 64] {
                let icon = load(picture, Ground::Dark, size);
                assert!(icon.is_some(), "{picture:?} {size}");
                icon.into_iter().for_each(free);
            }
        }
    }
}

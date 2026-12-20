//! Where the small windows stand. The one at the icon (`system-surfaces.md` 2.4): 12 from the edge of
//! the screen and from the taskbar, in the corner where the icon is. The widget (2.5): where the user
//! left it on this screen.
//!
//! Everything here is in the pixels of the screen. The library places windows in units that depend on
//! the scale of one screen, so a window on another screen would land beside its place.

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{mem, ptr};
use tasklumen_ui::gpui_kit::Window;
use windows::Win32::{
    Foundation::{HWND, LPARAM, POINT, RECT},
    Graphics::Dwm::{DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute},
    Graphics::Gdi::{
        ClientToScreen, EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR,
        MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MONITORINFOEXW,
        MonitorFromRect, MonitorFromWindow,
    },
    UI::{
        HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI},
        Shell::{NOTIFYICONIDENTIFIER, Shell_NotifyIconGetRect},
        WindowsAndMessaging::{
            FindWindowW, GetClientRect, GetWindowRect, IsWindowVisible, SWP_NOACTIVATE,
            SWP_NOZORDER, SetWindowPos,
        },
    },
};
use windows::core::{BOOL, Result, w};

/// To the edge of the screen and to the taskbar.
const EDGE: f32 = 12.;

/// The corner of a screen that a window keeps when it grows, and how far it is from there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Place {
    pub(crate) at_right: bool,
    pub(crate) at_bottom: bool,
    pub(crate) x: f32,
    pub(crate) y: f32,
}

impl Place {
    fn corner(at_right: bool, at_bottom: bool) -> Self {
        Self {
            at_right,
            at_bottom,
            x: EDGE,
            y: EDGE,
        }
    }
}

impl Default for Place {
    fn default() -> Self {
        Self::corner(true, true)
    }
}

/// One of the screens.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Screen {
    /// As Windows calls it, such as `\\.\DISPLAY1`.
    pub(crate) name: String,
    /// All of it, and the part that no taskbar covers.
    whole: RECT,
    free: RECT,
    scale: f32,
}

impl Screen {
    fn new(screen: HMONITOR) -> Option<Self> {
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = mem::size_of::<MONITORINFOEXW>() as u32;
        // SAFETY: Windows writes into the structure, which says how long it is.
        unsafe { GetMonitorInfoW(screen, (&raw mut info).cast::<MONITORINFO>()) }
            .as_bool()
            .then_some(())?;
        let (mut dpi, mut same) = (96, 96);
        // SAFETY: Windows writes the two numbers.
        let _ = unsafe { GetDpiForMonitor(screen, MDT_EFFECTIVE_DPI, &raw mut dpi, &raw mut same) };
        let end = info.szDevice.iter().position(|unit| *unit == 0);
        let name = &info.szDevice[..end.unwrap_or(info.szDevice.len())];
        Some(Self {
            name: String::from_utf16_lossy(name),
            whole: info.monitorInfo.rcMonitor,
            free: without(info.monitorInfo.rcWork, taskbar()),
            scale: dpi as f32 / 96.,
        })
    }

    /// The screen with this name, or the main one if it is not there now.
    pub(crate) fn named(name: Option<&str>) -> Option<Self> {
        unsafe extern "system" fn add(
            screen: HMONITOR,
            _: HDC,
            _: *mut RECT,
            list: LPARAM,
        ) -> BOOL {
            let list = ptr::with_exposed_provenance_mut::<Vec<HMONITOR>>(list.0.cast_unsigned());
            // SAFETY: it is the list below, which outlives the call and which nobody else uses.
            unsafe { (*list).push(screen) };
            true.into()
        }
        let mut screens: Vec<HMONITOR> = Vec::new();
        let list = (&raw mut screens).expose_provenance().cast_signed();
        // SAFETY: the function has the right type, and Windows calls it only before this returns.
        let _ = unsafe { EnumDisplayMonitors(None, None, Some(add), LPARAM(list)) };
        let mut screens = screens.into_iter().filter_map(Self::new);
        screens
            .find(|screen| Some(screen.name.as_str()) == name)
            .or_else(|| {
                let nowhere = RECT::default();
                // SAFETY: the structure lives as long as the call. There is always a main screen.
                let main = unsafe { MonitorFromRect(&raw const nowhere, MONITOR_DEFAULTTOPRIMARY) };
                Self::new(main)
            })
    }

    /// The screen on which most of this window is.
    pub(crate) fn of(window: HWND) -> Option<Self> {
        // SAFETY: Windows checks the window.
        Self::new(unsafe { MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST) })
    }

    /// Whether this covers the screen from edge to edge, also where the taskbar is.
    pub(crate) fn is_covered_by(&self, window: RECT) -> bool {
        window.left <= self.whole.left
            && window.top <= self.whole.top
            && window.right >= self.whole.right
            && window.bottom >= self.whole.bottom
    }

    pub(crate) fn spot(&self, place: Place) -> Spot {
        Spot {
            free: self.free,
            place,
            scale: self.scale,
        }
    }

    /// Where a window with these edges stands: at the corner that is nearest to it.
    pub(crate) fn place_of(&self, window: RECT) -> Place {
        let Self { free, scale, .. } = self;
        let at_right = window.left + window.right >= free.left + free.right;
        let at_bottom = window.top + window.bottom >= free.top + free.bottom;
        let units = |pixels: i32| pixels.max(0) as f32 / scale;
        Place {
            at_right,
            at_bottom,
            x: units(if at_right {
                free.right - window.right
            } else {
                window.left - free.left
            }),
            y: units(if at_bottom {
                free.bottom - window.bottom
            } else {
                window.top - free.top
            }),
        }
    }
}

/// The part of the screen that the window may use, and where it stands there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Spot {
    free: RECT,
    place: Place,
    scale: f32,
}

impl Spot {
    /// The corner of `free` that is nearest to the icon.
    fn near(icon: RECT, free: RECT, scale: f32) -> Self {
        Self {
            free,
            place: Place::corner(
                icon.left + icon.right >= free.left + free.right,
                icon.top + icon.bottom >= free.top + free.bottom,
            ),
            scale,
        }
    }

    /// Left, top, width and height of a window of this size, at most as high as there is room, and
    /// always whole on the screen.
    fn bounds(&self, width: f32, height: f32) -> [i32; 4] {
        let pixels = |units: f32| (units * self.scale).round() as i32;
        let edge = pixels(EDGE);
        let Self { free, place, .. } = self;
        let (x, y) = (pixels(place.x), pixels(place.y));
        let width = pixels(width).min(free.right - free.left - 2 * edge);
        let height = pixels(height).min(free.bottom - free.top - 2 * edge);
        let left = if place.at_right {
            free.right - x - width
        } else {
            free.left + x
        };
        let top = if place.at_bottom {
            free.bottom - y - height
        } else {
            free.top + y
        };
        let left = left.min(free.right - width).max(free.left);
        let top = top.min(free.bottom - height).max(free.top);
        [left, top, width, height]
    }

    /// Gives the window its size and its place. Not while the library is at work: Windows tells the
    /// window at once.
    pub(crate) fn place(&self, window: HWND, width: f32, height: f32) -> Result<()> {
        let [left, top, width, height] = self.bounds(width, height);
        // The first call can bring it to a screen with another scale, for which the library gives it
        // another size. The second one has the last word.
        for _ in 0..2 {
            let (mut whole, mut inner) = (RECT::default(), RECT::default());
            let mut corner = POINT::default();
            // SAFETY: Windows checks the window, and writes into the structures.
            unsafe {
                GetWindowRect(window, &raw mut whole)?;
                GetClientRect(window, &raw mut inner)?;
                ClientToScreen(window, &raw mut corner).ok()?;
            }
            // What Windows adds around what we draw.
            let wider = (whole.right - whole.left) - inner.right;
            let higher = (whole.bottom - whole.top) - inner.bottom;
            let flags = SWP_NOACTIVATE | SWP_NOZORDER;
            // SAFETY: as above.
            unsafe {
                SetWindowPos(
                    window,
                    None,
                    left - (corner.x - whole.left),
                    top - (corner.y - whole.top),
                    width + wider,
                    height + higher,
                    flags,
                )?;
            }
        }
        Ok(())
    }
}

/// The edges of what the window draws, on the screen.
pub(crate) fn edges(window: HWND) -> Result<RECT> {
    let (mut inner, mut corner) = (RECT::default(), POINT::default());
    // SAFETY: Windows checks the window, and writes into the structures.
    unsafe {
        GetClientRect(window, &raw mut inner)?;
        ClientToScreen(window, &raw mut corner).ok()?;
    }
    Ok(RECT {
        left: corner.x,
        top: corner.y,
        right: corner.x + inner.right,
        bottom: corner.y + inner.bottom,
    })
}

/// The window of the library as Windows knows it.
pub(crate) fn known_to_windows(window: &Window) -> Option<HWND> {
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(HWND(ptr::with_exposed_provenance_mut(
            handle.hwnd.get().cast_unsigned(),
        ))),
        _ => None,
    }
}

/// Windows 11 rounds the corners of ordinary windows by itself, and of others if they ask for it.
pub(crate) fn round(window: HWND) -> Result<()> {
    let corners = DWMWCP_ROUND;
    let size = mem::size_of_val(&corners) as u32;
    // SAFETY: Windows reads the value, which is as long as it is told, and checks the window.
    unsafe {
        DwmSetWindowAttribute(
            window,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&raw const corners).cast(),
            size,
        )
    }
}

/// The spot at the icon with this number of this window. If Windows does not say where the icon is, it
/// is the end of the taskbar of the main screen.
pub(super) fn at_icon(window: HWND, icon: u32) -> Option<Spot> {
    let which = NOTIFYICONIDENTIFIER {
        cbSize: mem::size_of::<NOTIFYICONIDENTIFIER>() as u32,
        hWnd: window,
        uID: icon,
        ..NOTIFYICONIDENTIFIER::default()
    };
    // SAFETY: the description lives as long as the call.
    let at = unsafe { Shell_NotifyIconGetRect(&raw const which) }.ok();
    let near = at.unwrap_or_default();
    // SAFETY: the structure lives as long as the call. There is always a main screen.
    let screen = unsafe { MonitorFromRect(&raw const near, MONITOR_DEFAULTTOPRIMARY) };
    let Screen { free, scale, .. } = Screen::new(screen)?;
    let end = RECT {
        left: free.right,
        top: free.bottom,
        right: free.right,
        bottom: free.bottom,
    };
    Some(Spot::near(at.unwrap_or(end), free, scale))
}

/// The taskbar of the main screen, if it is on the screen. One that hides by itself lies over the part
/// that Windows calls free.
fn taskbar() -> Option<RECT> {
    // SAFETY: the name is a constant that ends with a zero. Windows checks the window, and writes
    // into the structure.
    unsafe {
        let bar = FindWindowW(w!("Shell_TrayWnd"), None).ok()?;
        let mut at = RECT::default();
        GetWindowRect(bar, &raw mut at).ok()?;
        IsWindowVisible(bar).as_bool().then_some(at)
    }
}

/// `free` without the side that the taskbar covers.
fn without(free: RECT, bar: Option<RECT>) -> RECT {
    let Some(bar) = bar else { return free };
    let mut left = free;
    let covers_width = bar.left <= free.left && bar.right >= free.right;
    let covers_height = bar.top <= free.top && bar.bottom >= free.bottom;
    let inside = bar.left < free.right
        && bar.right > free.left
        && bar.top < free.bottom
        && bar.bottom > free.top;
    match (inside, covers_width, covers_height) {
        (true, true, false) if bar.top > free.top => left.bottom = bar.top,
        (true, true, false) => left.top = bar.bottom,
        (true, false, true) if bar.left > free.left => left.right = bar.left,
        (true, false, true) => left.left = bar.right,
        _ => {}
    }
    left
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn it_stands_in_the_corner_of_the_icon() {
        // A taskbar below, at a scale of 150%.
        let free = rect(0, 0, 2560, 1368);
        let below = Spot::near(rect(2200, 1380, 2236, 1428), free, 1.5);
        assert_eq!(
            below.bounds(360., 400.),
            [2560 - 18 - 540, 1368 - 18 - 600, 540, 600]
        );
        // Above, and on a second screen to the left of the main one.
        let free = rect(-1920, 48, 0, 1080);
        let above = Spot::near(rect(-200, 0, -168, 48), free, 1.);
        assert_eq!(above.bounds(360., 400.), [-372, 60, 360, 400]);
        // At the left side: the tray is below.
        let free = rect(62, 0, 1920, 1080);
        let left = Spot::near(rect(10, 900, 42, 932), free, 1.);
        assert_eq!(left.bounds(360., 400.), [74, 1080 - 12 - 400, 360, 400]);
        // From right to left Windows has its tray at the left end.
        let free = rect(0, 0, 1920, 1032);
        let hebrew = Spot::near(rect(100, 1040, 132, 1072), free, 1.);
        assert_eq!(hebrew.bounds(360., 400.), [12, 1032 - 12 - 400, 360, 400]);
    }

    #[test]
    fn the_widget_keeps_its_corner_when_it_grows() {
        let screen = Screen {
            name: "one".into(),
            whole: rect(0, 0, 2560, 1440),
            free: rect(0, 0, 2560, 1368),
            scale: 1.5,
        };
        // Dragged to the lower right: it grows to the left and up.
        let stood = rect(1900, 1000, 2356, 1150);
        let place = screen.place_of(stood);
        assert!(place.at_right && place.at_bottom);
        let spot = screen.spot(place);
        assert_eq!(spot.bounds(304., 100.), [1900, 1000, 456, 150]);
        assert_eq!(spot.bounds(400., 180.), [2356 - 600, 1150 - 270, 600, 270]);
        // At the upper left it grows to the right and down.
        let place = screen.place_of(rect(30, 45, 486, 195));
        assert!(!place.at_right && !place.at_bottom);
        assert_eq!(screen.spot(place).bounds(400., 180.), [30, 45, 600, 270]);
    }

    #[test]
    fn the_widget_is_always_whole_on_its_screen() {
        let screen = |free: RECT| Screen {
            name: "one".into(),
            whole: free,
            free,
            scale: 1.,
        };
        let large = screen(rect(0, 0, 3840, 2160));
        // Half of it was dragged beyond the edge.
        let place = large.place_of(rect(3700, -20, 4004, 120));
        assert_eq!((place.x, place.y), (0., 0.));
        assert_eq!(large.spot(place).bounds(304., 140.), [3536, 0, 304, 140]);
        // The same screen with fewer pixels.
        let place = large.place_of(rect(1500, 900, 1804, 1040));
        let small = screen(rect(0, 0, 1280, 720));
        assert_eq!(small.spot(place).bounds(304., 140.), [976, 580, 304, 140]);
        assert!(small.is_covered_by(rect(0, 0, 1280, 720)));
        assert!(!small.is_covered_by(rect(0, 0, 1280, 680)));
    }

    #[test]
    fn it_is_never_higher_than_the_screen() {
        let low = Spot::near(rect(1200, 700, 1230, 730), rect(0, 0, 1280, 672), 1.);
        assert_eq!(low.bounds(360., 900.), [1280 - 372, 12, 360, 648]);
    }

    #[test]
    fn a_taskbar_that_hides_by_itself_is_not_covered() {
        let screen = rect(0, 0, 1920, 1080);
        let bar = rect(0, 1032, 1920, 1080);
        assert_eq!(without(screen, Some(bar)), rect(0, 0, 1920, 1032));
        // Hidden, two pixels of it stay on the screen.
        let hidden = rect(0, 1078, 1920, 1126);
        assert_eq!(without(screen, Some(hidden)), rect(0, 0, 1920, 1078));
        assert_eq!(
            without(screen, Some(rect(0, 0, 1920, 48))),
            rect(0, 48, 1920, 1080)
        );
        assert_eq!(
            without(screen, Some(rect(1858, 0, 1920, 1080))),
            rect(0, 0, 1858, 1080)
        );
        // An ordinary one is not in the free part any more, and one on another screen never was.
        let free = rect(0, 0, 1920, 1032);
        assert_eq!(without(free, Some(bar)), free);
        assert_eq!(without(free, Some(rect(-1920, 1032, 0, 1080))), free);
        assert_eq!(without(free, None), free);
    }
}

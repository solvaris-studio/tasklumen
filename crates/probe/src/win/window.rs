//! The hidden window that gets what Windows tells all programs.

use super::{
    Event,
    handle::wait_for_first,
    own_process,
    owned::{DeviceReports, PowerSettingReports, SessionReports, SleepReports},
    session_of, wide,
};
use std::{
    cell::RefCell,
    ffi::c_void,
    panic::{AssertUnwindSafe, catch_unwind},
    ptr,
    rc::Rc,
};
use windows::{
    Win32::{
        Foundation::{
            ERROR_CLASS_ALREADY_EXISTS, HANDLE, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM,
        },
        System::{
            Ioctl::{GUID_DEVINTERFACE_DISK, GUID_DEVINTERFACE_VOLUME},
            LibraryLoader::GetModuleHandleW,
            Power::{
                POWERBROADCAST_SETTING, RegisterPowerSettingNotification,
                RegisterSuspendResumeNotification,
            },
            RemoteDesktop::{NOTIFY_FOR_ALL_SESSIONS, WTSRegisterSessionNotification},
            SystemServices::GUID_SESSION_DISPLAY_STATUS,
        },
        UI::WindowsAndMessaging::{
            CreateWindowExW, DBT_DEVICEARRIVAL, DBT_DEVICEREMOVECOMPLETE,
            DBT_DEVTYP_DEVICEINTERFACE, DBT_DEVTYP_VOLUME, DEV_BROADCAST_DEVICEINTERFACE_W,
            DEV_BROADCAST_HDR, DEVICE_NOTIFY_WINDOW_HANDLE, DefWindowProcW, DestroyWindow,
            PBT_APMPOWERSTATUSCHANGE, PBT_APMSUSPEND, PBT_POWERSETTINGCHANGE, RegisterClassW,
            RegisterDeviceNotificationW, WINDOW_STYLE, WM_CLOSE, WM_DEVICECHANGE, WM_ENDSESSION,
            WM_POWERBROADCAST, WM_QUERYENDSESSION, WM_WTSSESSION_CHANGE, WNDCLASSW,
            WS_EX_TOOLWINDOW, WTS_SESSION_LOCK, WTS_SESSION_UNLOCK,
        },
    },
    core::{Error, GUID, PCWSTR, Result, w},
};

/// What Windows reports to the window. Every program of this desktop with the same rights can send
/// the same messages, so a report is a reason to look and no proof. That the PC woke up comes from
/// [`super::WakeReports`], because then everything that was measured before is forgotten.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Report {
    /// The user signs out, the PC shuts down, or setup replaces the program. It is certain, and
    /// there are only a few seconds left.
    SessionEnds,
    /// A disk arrived or left.
    Disks,
    /// A drive arrived or left.
    Volumes,
    /// Mains or battery, or how full it is.
    PowerSource,
    /// Somebody signed in or out.
    Sessions,
    /// Of the own session.
    Locked(bool),
    /// The display is off, or on again.
    Dark(bool),
    /// The PC goes to sleep. Windows waits about 2 seconds for the answer.
    Sleeps,
}

/// It belongs to the thread that opened it.
#[derive(Debug)]
pub(crate) struct HiddenWindow {
    // They go first, because they need the window.
    _devices: Vec<DeviceReports>,
    _display: Option<PowerSettingReports>,
    _sleep: Option<SleepReports>,
    _sessions: Option<SessionReports>,
    _window: Window,
}

impl HiddenWindow {
    /// An ordinary window that is never shown, because one only for messages would not get what
    /// Windows tells all windows. `receiver` runs in [`Self::serve`].
    pub(crate) fn open(class: &str, receiver: impl Fn(Report) + 'static) -> Result<Self> {
        let window = Window::open(class, receiver)?;
        Ok(Self {
            _devices: [GUID_DEVINTERFACE_DISK, GUID_DEVINTERFACE_VOLUME]
                .into_iter()
                .filter_map(|kind| attempt("devices", window.report_devices(kind)))
                .collect(),
            _display: attempt("the display", window.report_display()),
            _sleep: attempt("sleep", window.report_sleep()),
            _sessions: attempt("sessions", window.report_sessions()),
            _window: window,
        })
    }

    /// For the tests of other modules.
    #[cfg(test)]
    pub(crate) fn number(&self) -> isize {
        self._window.0.0.expose_provenance().cast_signed()
    }

    /// Takes the reports of Windows until the bell rings.
    pub(crate) fn serve(&self, bell: &Event) {
        wait_for_first(&[bell.raw()], true);
    }
}

/// Whether the thread of this window answers messages. It gets 10 seconds.
#[cfg(test)]
pub(crate) fn is_answered(window: isize) -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{SMTO_NORMAL, SendMessageTimeoutW};
    let window = HWND(ptr::with_exposed_provenance_mut(window.cast_unsigned()));
    let (none, wait) = ((WPARAM(0), LPARAM(0)), SMTO_NORMAL);
    // SAFETY: there is no pointer in the message, and a window that is gone gives an error.
    let answer = unsafe {
        SendMessageTimeoutW(
            window,
            WM_QUERYENDSESSION,
            none.0,
            none.1,
            wait,
            10_000,
            None,
        )
    };
    answer.0 != 0
}

/// Without one of the reports, the others still work.
fn attempt<T>(what: &str, registered: Result<T>) -> Option<T> {
    registered
        .inspect_err(|error| log::warn!("Windows will not report {what}: {error}"))
        .ok()
}

/// Its receiver is in [`RECEIVERS`].
#[derive(Debug)]
struct Window(HWND);

thread_local! {
    /// The receiver of each window that this thread has open. It is not in the window itself,
    /// because other programs can change the value that a window keeps for its program.
    static RECEIVERS: RefCell<Vec<(HWND, Rc<Receiver>)>> = const { RefCell::new(Vec::new()) };
}

/// The list is free again when this returns, so the receiver can get the next message while it is
/// still busy with this one.
fn receiver_of(window: HWND) -> Option<Rc<Receiver>> {
    let find = |all: &RefCell<Vec<(HWND, Rc<Receiver>)>>| {
        let all = all.try_borrow().ok()?;
        let (_, receiver) = all.iter().find(|(own, _)| *own == window)?;
        Some(receiver.clone())
    };
    // It fails when the thread is about to end.
    RECEIVERS.try_with(find).ok()?
}

struct Receiver {
    /// The session of this program, if it is known.
    session: Option<u32>,
    receive: Box<dyn Fn(Report)>,
}

impl Window {
    fn open(class: &str, receiver: impl Fn(Report) + 'static) -> Result<Self> {
        let class = wide(class);
        let class = PCWSTR(class.as_ptr());
        // SAFETY: without a name, it is the program itself, which is never unloaded.
        let program = HINSTANCE(unsafe { GetModuleHandleW(None) }?.0);
        let kind = WNDCLASSW {
            lpfnWndProc: Some(procedure),
            hInstance: program,
            lpszClassName: class,
            ..WNDCLASSW::default()
        };
        // SAFETY: the name ends with a zero, and Windows copies it during the call. The function
        // has the right type and never goes away.
        if unsafe { RegisterClassW(&kind) } == 0 {
            let error = Error::from_thread();
            // A class stays until the program ends, so a second window finds the one of the first.
            if error.code() != ERROR_CLASS_ALREADY_EXISTS.to_hresult() {
                return Err(error);
            }
        }
        // SAFETY: both texts end with a zero and live as long as the call.
        let window = unsafe {
            CreateWindowExW(
                WS_EX_TOOLWINDOW,
                class,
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
        let receiver = Rc::new(Receiver {
            session: own_process().and_then(|own| session_of(own.pid)).ok(),
            receive: Box::new(receiver),
        });
        RECEIVERS.with_borrow_mut(|all| all.push((window, receiver)));
        Ok(Self(window))
    }

    /// The window, for functions that also take other things.
    fn recipient(&self) -> HANDLE {
        HANDLE(self.0.0)
    }

    fn report_devices(&self, kind: GUID) -> Result<DeviceReports> {
        let filter = DEV_BROADCAST_DEVICEINTERFACE_W {
            dbcc_size: size_of::<DEV_BROADCAST_DEVICEINTERFACE_W>() as u32,
            dbcc_devicetype: DBT_DEVTYP_DEVICEINTERFACE.0,
            dbcc_classguid: kind,
            ..DEV_BROADCAST_DEVICEINTERFACE_W::default()
        };
        let flags = DEVICE_NOTIFY_WINDOW_HANDLE;
        // SAFETY: the window is open. Windows reads `filter` during the call; it says how long it
        // is. The registration belongs to nobody yet.
        unsafe {
            RegisterDeviceNotificationW(self.recipient(), (&raw const filter).cast(), flags)
                .map(|registration| DeviceReports::own(registration))
        }
    }

    fn report_display(&self) -> Result<PowerSettingReports> {
        let setting = GUID_SESSION_DISPLAY_STATUS;
        let flags = DEVICE_NOTIFY_WINDOW_HANDLE;
        // SAFETY: the window is open, Windows reads `setting` during the call, and the registration
        // belongs to nobody yet.
        unsafe {
            RegisterPowerSettingNotification(self.recipient(), &setting, flags)
                .map(|registration| PowerSettingReports::own(registration))
        }
    }

    /// A PC that never really sleeps tells an ordinary window nothing, so it has to ask.
    fn report_sleep(&self) -> Result<SleepReports> {
        // SAFETY: the window is open, and the registration belongs to nobody yet.
        unsafe {
            RegisterSuspendResumeNotification(self.recipient(), DEVICE_NOTIFY_WINDOW_HANDLE)
                .map(|registration| SleepReports::own(registration))
        }
    }

    fn report_sessions(&self) -> Result<SessionReports> {
        // SAFETY: the window is open and not registered yet.
        unsafe {
            WTSRegisterSessionNotification(self.0, NOTIFY_FOR_ALL_SESSIONS)
                .map(|()| SessionReports::own(self.0))
        }
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        // SAFETY: the window belongs to this thread, because the type cannot go to another one.
        let destroyed = unsafe { DestroyWindow(self.0) };
        debug_assert!(destroyed.is_ok(), "{destroyed:?}");
        let take = |all: &RefCell<Vec<(HWND, Rc<Receiver>)>>| {
            let mut all = all.try_borrow_mut().ok()?;
            let place = all.iter().position(|(window, _)| *window == self.0)?;
            Some(all.swap_remove(place))
        };
        // What the receiver holds goes only after the list is free again.
        drop(RECEIVERS.try_with(take));
    }
}

/// Windows calls it with every message to the window.
unsafe extern "system" fn procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if let Some(receiver) = receiver_of(window) {
        // SAFETY: Windows calls this. The message can come from any program of this desktop that
        // has at least the same rights. But if a message of this kind leads to something, Windows
        // makes a copy of that in this process, and this is the address of the copy.
        let report = unsafe { report_of(message, wparam.0, lparam.0, receiver.session) };
        if let Some(report) = report {
            // A panic must not go on into Windows.
            let received = catch_unwind(AssertUnwindSafe(|| (receiver.receive)(report)));
            if received.is_err() {
                log::error!("{report:?} was lost because of a mistake");
            }
        }
    }
    match message {
        // Yes: nothing here stops the user from leaving. It has to be said at once.
        WM_QUERYENDSESSION | WM_DEVICECHANGE | WM_POWERBROADCAST => LRESULT(1),
        // Any program may ask every window to close, and this one would really go. Then nobody would
        // hear any more that the session ends.
        WM_ENDSESSION | WM_WTSSESSION_CHANGE | WM_CLOSE => LRESULT(0),
        // SAFETY: the message is passed on as it came.
        _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
}

/// What a message means, if it means something here.
///
/// # Safety
///
/// If `lparam` of this kind of message is an address, it is 0 or can be read: the whole description
/// of the device or the setting is there, as long as it says that it is. What it says can be wrong.
unsafe fn report_of(
    message: u32,
    wparam: usize,
    lparam: isize,
    own_session: Option<u32>,
) -> Option<Report> {
    let event = u32::try_from(wparam).ok()?;
    let address = ptr::with_exposed_provenance::<c_void>(lparam.cast_unsigned());
    match (message, event) {
        (WM_ENDSESSION, 1..) => Some(Report::SessionEnds),
        (WM_DEVICECHANGE, DBT_DEVICEARRIVAL | DBT_DEVICEREMOVECOMPLETE) => {
            // SAFETY: with these events it is the address of the description of a device, and the
            // caller promises that it can be read.
            unsafe { device(address.cast()) }
        }
        (WM_POWERBROADCAST, PBT_APMPOWERSTATUSCHANGE) => Some(Report::PowerSource),
        (WM_POWERBROADCAST, PBT_APMSUSPEND) => Some(Report::Sleeps),
        (WM_POWERBROADCAST, PBT_POWERSETTINGCHANGE) => {
            // SAFETY: with this event it is the address of a setting, and the caller promises that
            // it can be read.
            unsafe { setting(address.cast()) }
        }
        (WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK | WTS_SESSION_UNLOCK) => {
            let own =
                own_session.is_some_and(|own| usize::try_from(own) == usize::try_from(lparam));
            own.then_some(Report::Locked(event == WTS_SESSION_LOCK))
        }
        (WM_WTSSESSION_CHANGE, _) => Some(Report::Sessions),
        _ => None,
    }
}

/// # Safety
///
/// `device` is null, or points to the description of a device, which begins with its own length and
/// is as long as that.
unsafe fn device(device: *const DEV_BROADCAST_HDR) -> Option<Report> {
    if device.is_null() {
        return None;
    }
    // SAFETY: every description begins with this part.
    let DEV_BROADCAST_HDR {
        dbch_size: size,
        dbch_devicetype: kind,
        ..
    } = unsafe { device.read_unaligned() };
    match kind {
        DBT_DEVTYP_VOLUME => Some(Report::Volumes),
        DBT_DEVTYP_DEVICEINTERFACE
            if size as usize >= size_of::<DEV_BROADCAST_DEVICEINTERFACE_W>() =>
        {
            // SAFETY: the kind and the length say that it is this one.
            let interface = unsafe {
                device
                    .cast::<DEV_BROADCAST_DEVICEINTERFACE_W>()
                    .read_unaligned()
            };
            match interface.dbcc_classguid {
                GUID_DEVINTERFACE_DISK => Some(Report::Disks),
                GUID_DEVINTERFACE_VOLUME => Some(Report::Volumes),
                _ => None,
            }
        }
        _ => None,
    }
}

/// # Safety
///
/// `setting` is null, or points to a setting of the power management. It says how long its value is,
/// and the value is there.
unsafe fn setting(setting: *const POWERBROADCAST_SETTING) -> Option<Report> {
    if setting.is_null() {
        return None;
    }
    // SAFETY: every setting begins with this part.
    let (kind, length) = unsafe {
        (
            (&raw const (*setting).PowerSetting).read_unaligned(),
            (&raw const (*setting).DataLength).read_unaligned(),
        )
    };
    if kind != GUID_SESSION_DISPLAY_STATUS || length as usize != size_of::<u32>() {
        return None;
    }
    // SAFETY: the value has this length.
    let state = unsafe { (&raw const (*setting).Data).cast::<u32>().read_unaligned() };
    // 1 is on and 2 is dimmed.
    Some(Report::Dark(state == 0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use windows::Win32::UI::WindowsAndMessaging::{
        DEV_BROADCAST_VOLUME, GWLP_USERDATA, GetClassNameW, IsWindow, IsWindowVisible,
        PBT_APMRESUMEAUTOMATIC, PostMessageW, SendMessageW, SetWindowLongPtrW, WTS_SESSION_LOGON,
    };

    /// Messages with nothing but numbers.
    fn report(message: u32, wparam: u32, lparam: isize) -> Option<Report> {
        // SAFETY: there is no pointer in it.
        unsafe { report_of(message, wparam as usize, lparam, Some(7)) }
    }

    #[test]
    fn only_what_is_certain_ends_the_session() {
        assert_eq!(report(WM_ENDSESSION, 1, 0), Some(Report::SessionEnds));
        // Another program said no.
        assert_eq!(report(WM_ENDSESSION, 0, 0), None);
        assert_eq!(report(WM_QUERYENDSESSION, 0, 0), None);
    }

    #[test]
    fn only_the_own_session_is_locked_for_us() {
        let change = |event, session| report(WM_WTSSESSION_CHANGE, event, session);
        assert_eq!(change(WTS_SESSION_LOCK, 7), Some(Report::Locked(true)));
        assert_eq!(change(WTS_SESSION_UNLOCK, 7), Some(Report::Locked(false)));
        assert_eq!(change(WTS_SESSION_LOCK, 8), None);
        assert_eq!(change(WTS_SESSION_LOGON, 8), Some(Report::Sessions));
    }

    #[test]
    fn power_messages_are_told_apart() {
        let power = |event| report(WM_POWERBROADCAST, event, 0);
        assert_eq!(power(PBT_APMPOWERSTATUSCHANGE), Some(Report::PowerSource));
        assert_eq!(power(PBT_APMSUSPEND), Some(Report::Sleeps));
        // Any program can say this here, and it would make the probe forget all that it measured.
        assert_eq!(power(PBT_APMRESUMEAUTOMATIC), None);

        for (state, dark) in [(0_u8, true), (1, false), (2, false)] {
            let mut value = [0_u32; 6];
            // SAFETY: a setting with a value of four bytes takes up 24 bytes.
            let report = unsafe {
                let setting = value.as_mut_ptr().cast::<POWERBROADCAST_SETTING>();
                (*setting).PowerSetting = GUID_SESSION_DISPLAY_STATUS;
                (*setting).DataLength = 4;
                (*setting).Data = [state];
                super::setting(setting)
            };
            assert_eq!(report, Some(Report::Dark(dark)));
        }
    }

    #[test]
    fn disks_and_drives_are_told_apart() {
        let of_class = |class| {
            let device = DEV_BROADCAST_DEVICEINTERFACE_W {
                dbcc_size: size_of::<DEV_BROADCAST_DEVICEINTERFACE_W>() as u32,
                dbcc_devicetype: DBT_DEVTYP_DEVICEINTERFACE.0,
                dbcc_classguid: class,
                ..DEV_BROADCAST_DEVICEINTERFACE_W::default()
            };
            // SAFETY: it is a complete description.
            unsafe { super::device((&raw const device).cast()) }
        };
        assert_eq!(of_class(GUID_DEVINTERFACE_DISK), Some(Report::Disks));
        assert_eq!(of_class(GUID_DEVINTERFACE_VOLUME), Some(Report::Volumes));
        assert_eq!(of_class(GUID::zeroed()), None);

        let mut drive = DEV_BROADCAST_VOLUME {
            dbcv_size: size_of::<DEV_BROADCAST_VOLUME>() as u32,
            dbcv_devicetype: DBT_DEVTYP_VOLUME.0,
            ..DEV_BROADCAST_VOLUME::default()
        };
        // SAFETY: it is a complete description.
        let report = unsafe { super::device((&raw const drive).cast()) };
        assert_eq!(report, Some(Report::Volumes));
        // It says that it is a device, but it is too short for one.
        drive.dbcv_devicetype = DBT_DEVTYP_DEVICEINTERFACE.0;
        // SAFETY: as above.
        assert_eq!(unsafe { super::device((&raw const drive).cast()) }, None);
    }

    #[test]
    fn the_window_is_hidden_and_takes_messages_until_the_bell_rings() {
        let reports = Rc::new(RefCell::new(Vec::new()));
        let bell = Rc::new(Event::new().unwrap());
        let open = |class: &str| {
            let (list, bell) = (reports.clone(), bell.clone());
            HiddenWindow::open(class, move |report| {
                list.borrow_mut().push(report);
                if report == Report::PowerSource {
                    bell.ring();
                }
                assert_ne!(report, Report::Sleeps, "a test");
            })
        };
        let class = "Tasklumen.Notify.Test";
        drop(open(class).unwrap());
        let window = open(class).unwrap();
        let raw = window._window.0;
        let mut name = [0; 64];
        // SAFETY: the window is open, and Windows writes no more than fits.
        unsafe {
            assert!(!IsWindowVisible(raw).as_bool());
            GetClassNameW(raw, &mut name);
        }
        assert_eq!(crate::win::text(&name), class);
        assert!(window._sleep.is_some() && window._display.is_some());
        assert_eq!(window._devices.len(), 2);

        // Only to this window. To all windows it would really mean that the session ends.
        let send = |message, wparam| {
            let wparam = Some(WPARAM(wparam as usize));
            // SAFETY: the window is open, and there is no pointer in the message.
            unsafe { SendMessageW(raw, message, wparam, None).0 }
        };
        reports.borrow_mut().clear();
        assert_eq!(send(WM_QUERYENDSESSION, 0), 1);
        assert_eq!(send(WM_ENDSESSION, 0), 0);
        send(WM_CLOSE, 0);
        // SAFETY: it only asks whether there is such a window.
        assert!(unsafe { IsWindow(Some(raw)) }.as_bool());
        // The receiver fails with this one, and the window goes on.
        send(WM_POWERBROADCAST, PBT_APMSUSPEND);
        assert_eq!(reports.take(), [Report::Sleeps]);

        let wparam = WPARAM(PBT_APMPOWERSTATUSCHANGE as usize);
        // SAFETY: the window is open, and there is no pointer in the message.
        unsafe { PostMessageW(Some(raw), WM_POWERBROADCAST, wparam, LPARAM(0)) }.unwrap();
        window.serve(&bell);
        assert!(reports.take().contains(&Report::PowerSource));
    }

    /// The value that a window keeps for its program can be set by other programs.
    #[test]
    fn the_receiver_does_not_depend_on_what_the_window_keeps() {
        let count = Rc::new(Cell::new(0));
        let own = count.clone();
        let receive = move |report| own.set(own.get() + u32::from(report == Report::PowerSource));
        let window = HiddenWindow::open("Tasklumen.Notify.Kept", receive).unwrap();
        let raw = window._window.0;
        let wparam = Some(WPARAM(PBT_APMPOWERSTATUSCHANGE as usize));
        // SAFETY: the window is open, and there is no pointer in the message. Nothing reads the
        // value, and 0 is no address.
        unsafe {
            SetWindowLongPtrW(raw, GWLP_USERDATA, 0);
            SendMessageW(raw, WM_POWERBROADCAST, wparam, None);
        }
        assert_eq!(count.get(), 1);
        // Nothing is left of a window that was closed.
        assert_eq!(Rc::strong_count(&count), 2);
        drop(window);
        assert_eq!(Rc::strong_count(&count), 1);
        assert!(receiver_of(raw).is_none());
    }

    #[test]
    fn a_receiver_can_get_a_message_while_it_is_busy_with_another_one() {
        let reports = Rc::new(RefCell::new(Vec::new()));
        let (list, raw) = (reports.clone(), Rc::new(Cell::new(HWND::default())));
        let own = raw.clone();
        let receive = move |report| {
            if report == Report::PowerSource {
                // SAFETY: the window is open, and there is no pointer in the message.
                unsafe { SendMessageW(own.get(), WM_ENDSESSION, Some(WPARAM(1)), None) };
            }
            list.borrow_mut().push(report);
        };
        let window = HiddenWindow::open("Tasklumen.Notify.Nested", receive).unwrap();
        raw.set(window._window.0);
        reports.borrow_mut().clear();
        let wparam = Some(WPARAM(PBT_APMPOWERSTATUSCHANGE as usize));
        // SAFETY: as above.
        unsafe { SendMessageW(raw.get(), WM_POWERBROADCAST, wparam, None) };
        assert_eq!(reports.take(), [Report::SessionEnds, Report::PowerSource]);
    }

    /// The window sends itself the next message before the one before is done, so that there is
    /// always one more.
    #[test]
    fn a_flood_of_messages_does_not_drown_the_bell() {
        const FLOOD: u32 = 100_000;
        let bell = Rc::new(Event::new().unwrap());
        let (count, raw) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(HWND::default())));
        let post = |window| {
            let wparam = WPARAM(PBT_APMPOWERSTATUSCHANGE as usize);
            // SAFETY: the window is open, and there is no pointer in the message.
            unsafe { PostMessageW(Some(window), WM_POWERBROADCAST, wparam, LPARAM(0)) }.unwrap();
        };
        let own = (bell.clone(), count.clone(), raw.clone());
        let receive = move |report| {
            let (bell, count, raw) = &own;
            if report == Report::PowerSource && !raw.get().is_invalid() && count.get() < FLOOD {
                count.set(count.get() + 1);
                bell.ring();
                post(raw.get());
            }
        };
        let window = HiddenWindow::open("Tasklumen.Notify.Flood", receive).unwrap();
        raw.set(window._window.0);
        post(raw.get());
        window.serve(&bell);
        assert!((1..1000).contains(&count.get()), "{}", count.get());
    }
}

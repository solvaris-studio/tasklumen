//! The record of a crash: one small file, written while the program ends (`contracts.md` 9).
//!
//! It holds a [`Report`] and nothing else. The text of a panic is never in it, because it can say
//! anything. A panic counts when it ends the program: on the thread of the windows, or where the
//! standard library cannot go on. The readers catch their own.
//!
//! Three kinds of an end leave no record: a call of `abort`, a stop by Windows because the memory is
//! damaged, and a crash without a panic before the start is settled.

use crate::{files, startup};
use std::{
    cell::Cell,
    ffi::c_void,
    fmt::{self, Write as _},
    fs,
    io::{self, Read as _},
    os::windows::io::AsHandle as _,
    panic::{self, PanicHookInfo},
    path::{Path, PathBuf},
    sync::{
        OnceLock,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
    time::Duration,
};
use tasklumen_ipc::{
    names::{exit, file},
    win::{event::Event, wait::wait_any, wide::Wide},
};
use tasklumen_update::report::{MAX_REPORT, Module, Place, Program, Report, SourceFile};
use windows::{
    Win32::{
        Foundation::CloseHandle,
        Storage::FileSystem::{
            CREATE_ALWAYS, CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_GENERIC_WRITE, FILE_SHARE_NONE,
            WriteFile,
        },
        System::{
            Diagnostics::Debug::{
                EXCEPTION_CONTINUE_SEARCH, EXCEPTION_POINTERS, IsDebuggerPresent,
                LPTOP_LEVEL_EXCEPTION_FILTER, SetUnhandledExceptionFilter,
            },
            LibraryLoader::GetModuleHandleW,
            Memory::{MEMORY_BASIC_INFORMATION, VirtualQuery},
        },
    },
    core::{HSTRING, PCWSTR},
};

/// Set by [`watch`]. Without it nothing is written.
static PROGRAM: OnceLock<Program> = OnceLock::new();
/// Until the settings are read nobody knows the choice of the user. A record that was written too
/// much is deleted at the next start.
static WANTED: AtomicBool = AtomicBool::new(true);
/// The first one counts: what follows is only the way to the end.
static WRITTEN: AtomicBool = AtomicBool::new(false);
/// The path of the record, for a moment in which no memory can be asked for.
static FILE: OnceLock<Option<Wide>> = OnceLock::new();
/// Where each of [`Module::ALL`] lies in memory. 0: it is not there.
static BASES: [AtomicUsize; Module::ALL.len()] = [const { AtomicUsize::new(0) }; Module::ALL.len()];
/// Set when the program crashes, see [`end_in_time`].
static CRASHED: OnceLock<Event> = OnceLock::new();
/// How long a crash may take. Windows makes its own report in this time, and a panic looks up the
/// names of the functions, which took 2 seconds on a machine of GitHub.
const ENDS_WITHIN: Duration = Duration::from_secs(15);
/// Who hears of a crash after us.
static NEXT: OnceLock<LPTOP_LEVEL_EXCEPTION_FILTER> = OnceLock::new();

/// What the standard library says when a panic cannot go on. The program ends then, on any thread.
const NO_WAY_ON: [&str; 2] = [
    "panic in a function that cannot unwind",
    "panic in a destructor during cleanup",
];

/// From now on a panic or a crash that ends the program leaves a record. Call it on the thread of the
/// windows. It reads and writes nothing.
pub(super) fn watch(program: Program) {
    if PROGRAM.set(program).is_err() {
        return;
    }
    let ui_thread = thread::current().id();
    let report = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        // Before the others: one of them may end the program.
        panicked(info, thread::current().id() == ui_thread);
        report(info);
    }));
    hear_of_crashes();
}

/// Without [`watch`], a crash writes nothing.
fn hear_of_crashes() {
    NEXT.get_or_init(|| {
        // SAFETY: `crashed` is a function of this program, which is there until its end.
        unsafe { SetUnhandledExceptionFilter(Some(crashed)) }
    });
}

/// Whether the next crash leaves a record.
pub(super) fn want(wanted: bool) {
    WANTED.store(wanted, Ordering::Release);
}

/// Finds out what a crash without a panic needs. Not before the start is settled.
pub(super) fn prepare() {
    FILE.get_or_init(|| {
        let folder = files::folder()?;
        fs::create_dir_all(&folder).ok()?;
        Wide::new(folder.join(file::CRASH)).ok()
    });
    look();
}

/// From now on a crash ends the program after [`ENDS_WITHIN`], whatever holds it. A program that hangs
/// is worse than one that has ended: it stays the one Tasklumen, so no new one opens.
///
/// Windows can ask first what to do about the crash. Seen on a PC where a debugger is installed for
/// this: the program stays until somebody answers. Whoever does take a debugger can use it: the
/// program ends only once the debugger has let it go.
///
/// The thread is there before the crash, because Windows cannot start one while another thread loads
/// a library, and that one may be the one that crashes.
pub(super) fn end_in_time() {
    let Ok(event) = Event::unnamed() else {
        return;
    };
    if CRASHED.set(event).is_err() {
        return;
    }
    let wait = || {
        if let Some(crashed) = CRASHED.get()
            && wait_any(&[crashed.as_handle()], None).is_ok()
        {
            thread::sleep(ENDS_WITHIN);
            // SAFETY: the call has no conditions.
            while unsafe { IsDebuggerPresent() }.as_bool() {
                thread::sleep(Duration::from_secs(1));
            }
            startup::end_process(exit::CRASH_HELD);
        }
    };
    if let Err(error) = thread::Builder::new()
        .name("crash-limit".into())
        .spawn(wait)
    {
        eprintln!("Nothing limits the time of a crash: {error}");
    }
    hear_of_crashes();
}

/// Only a call of Windows, without a lock and without the heap.
fn ends_now() {
    if let Some(crashed) = CRASHED.get() {
        let _ = crashed.set();
    }
}

/// Looks where the known files lie in memory. Windows loads more of them with the first window.
pub(super) fn look() {
    for ((module, name), base) in Module::ALL.iter().zip(&BASES) {
        let name = HSTRING::from(*name);
        let name = if *module == Module::Tasklumen {
            // This program, whatever its file is called.
            PCWSTR::null()
        } else {
            PCWSTR(name.as_ptr())
        };
        // SAFETY: null, or a text that ends with a 0 and lives until the call returns.
        let found = unsafe { GetModuleHandleW(name) };
        base.store(found.map_or(0, |found| found.0 as usize), Ordering::Release);
    }
}

/// The record of an earlier start. One that cannot be read is deleted.
pub(super) fn read(folder: &Path) -> Option<Report> {
    let mut text = String::new();
    let read = fs::File::open(path(folder)).and_then(|file| {
        // One more, so that a file that is too long does not count.
        file.take(MAX_REPORT as u64 + 1).read_to_string(&mut text)
    });
    if read.is_err_and(|error| error.kind() == io::ErrorKind::NotFound) {
        return None;
    }
    let report = Report::parse(&text);
    if report.is_none() {
        eprintln!("The record of the last crash is damaged.");
        delete(folder);
    }
    report
}

pub(super) fn delete(folder: &Path) {
    if let Err(error) = fs::remove_file(path(folder))
        && error.kind() != io::ErrorKind::NotFound
    {
        eprintln!("The record of the last crash could not be deleted: {error}");
    }
}

fn path(folder: &Path) -> PathBuf {
    folder.join(file::CRASH)
}

thread_local! {
    /// Where this thread panicked last.
    static LAST: Cell<Option<Place>> = const { Cell::new(None) };
}

fn panicked(info: &PanicHookInfo, on_ui_thread: bool) {
    let place = info.location().and_then(|location| {
        Some(Place::Code {
            file: SourceFile::of(location.file())?,
            line: location.line(),
        })
    });
    let place = place.unwrap_or(Place::Elsewhere);
    let no_way_on = info
        .payload_as_str()
        .is_some_and(|text| NO_WAY_ON.contains(&text));
    if no_way_on {
        ends_now();
    }
    let before = LAST.try_with(|last| last.replace(Some(place.clone())));
    if !on_ui_thread && !no_way_on {
        return;
    }
    // The panic before this one is the reason, not the place where it could not go on.
    let reason = before.ok().flatten().filter(|_| no_way_on);
    if let Some(program) = PROGRAM.get() {
        prepare();
        write(&Report {
            program: *program,
            place: reason.unwrap_or(place),
        });
    }
}

/// Windows calls it for a crash that nobody handles, on the thread that crashed. The heap can be
/// damaged, a lock can be taken and the stack can be at its end, so our own code uses none of the
/// first two and little of the third. Windows may use them when it opens the file. If that fails,
/// there is no record.
///
/// # Safety
///
/// Null, or a pointer to what Windows knows of the crash, valid until the function returns.
unsafe extern "system" fn crashed(info: *const EXCEPTION_POINTERS) -> i32 {
    ends_now();
    // SAFETY: the caller promises it, and Windows never leaves out the record of the exception. Null
    // is looked at in both.
    let record = unsafe { info.as_ref().and_then(|info| info.ExceptionRecord.as_ref()) };
    if let (Some(program), Some(record)) = (PROGRAM.get(), record) {
        write(&Report {
            program: *program,
            place: place_at(record.ExceptionAddress),
        });
    }
    #[cfg(feature = "fault-switches")]
    if crate::faults::ends_the_crash() {
        return windows::Win32::System::Diagnostics::Debug::EXCEPTION_EXECUTE_HANDLER;
    }
    match NEXT.get() {
        // SAFETY: the function that was there before gets what Windows gave us.
        Some(Some(next)) => unsafe { next(info) },
        // Windows goes on as if nobody had looked.
        _ => EXCEPTION_CONTINUE_SEARCH,
    }
}

/// Which of the known files lies there, and how far from its start.
fn place_at(address: *const c_void) -> Place {
    let mut memory = MEMORY_BASIC_INFORMATION::default();
    // SAFETY: Windows writes at most as many bytes as the record has, and only looks the address up.
    let written = unsafe {
        VirtualQuery(
            Some(address),
            &raw mut memory,
            size_of::<MEMORY_BASIC_INFORMATION>(),
        )
    };
    let start = memory.AllocationBase as usize;
    if written == 0 || start == 0 {
        return Place::Elsewhere;
    }
    let known = Module::ALL
        .iter()
        .zip(&BASES)
        .find(|(_, base)| base.load(Ordering::Acquire) == start);
    let offset = u32::try_from((address as usize).saturating_sub(start));
    match (known, offset) {
        (Some(((module, _), _)), Ok(offset)) => Place::Module {
            module: *module,
            offset,
        },
        _ => Place::Elsewhere,
    }
}

/// Our own code takes nothing from the heap here; Windows may, see [`crashed`].
fn write(report: &Report) {
    let Some(Some(file)) = FILE.get() else {
        return;
    };
    if !WANTED.load(Ordering::Acquire) || WRITTEN.swap(true, Ordering::AcqRel) {
        return;
    }
    let mut line = Line::default();
    if write!(line, "{report}").is_ok() {
        save(file, line.bytes());
    }
}

/// Whoever crashes cannot do anything about an error here.
fn save(file: &Wide, bytes: &[u8]) {
    // SAFETY: the path ends with a 0 and lives until the call returns.
    let opened = unsafe {
        CreateFileW(
            file.pcwstr(),
            FILE_GENERIC_WRITE.0,
            FILE_SHARE_NONE,
            None,
            CREATE_ALWAYS,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )
    };
    if let Ok(opened) = opened {
        let mut written = 0;
        // SAFETY: the handle is open and ours alone, and the number outlives the call.
        let _ = unsafe { WriteFile(opened, Some(bytes), Some(&raw mut written), None) };
        // SAFETY: nobody uses the handle after this.
        let _ = unsafe { CloseHandle(opened) };
    }
}

/// The text of a report on the stack.
struct Line {
    bytes: [u8; MAX_REPORT],
    length: usize,
}

impl Default for Line {
    fn default() -> Self {
        Self {
            bytes: [0; MAX_REPORT],
            length: 0,
        }
    }
}

impl Line {
    fn bytes(&self) -> &[u8] {
        self.bytes.get(..self.length).unwrap_or_default()
    }
}

impl fmt::Write for Line {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let end = self.length.saturating_add(text.len());
        let room = self.bytes.get_mut(self.length..end).ok_or(fmt::Error)?;
        room.copy_from_slice(text.as_bytes());
        self.length = end;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tasklumen_update::report::{Arch, Version, Windows};
    use windows::{Win32::System::LibraryLoader::GetProcAddress, core::s};

    fn report(place: Place) -> Report {
        Report {
            program: Program {
                version: Version::this().unwrap(),
                arch: Arch::X64,
                windows: Windows {
                    build: 26_100,
                    revision: 4652,
                },
            },
            place,
        }
    }

    #[test]
    fn a_crash_is_found_in_its_file() {
        look();
        let own = a_crash_is_found_in_its_file as fn() as *const c_void;
        let Place::Module { module, offset } = place_at(own) else {
            panic!("the program does not find itself");
        };
        assert_eq!(module, Module::Tasklumen);
        assert!(offset > 0);

        // SAFETY: the name is a constant, and kernel32 is in every process.
        let kernel = unsafe { GetModuleHandleW(windows::core::w!("kernel32.dll")) }.unwrap();
        // SAFETY: the handle is that of a loaded file, and the name is a constant.
        let there = unsafe { GetProcAddress(kernel, s!("CreateProcessW")) }.unwrap();
        let expected = there as usize - kernel.0 as usize;
        assert_eq!(
            place_at(there as *const c_void),
            Place::Module {
                module: Module::Kernel32,
                offset: expected as u32,
            }
        );
    }

    #[test]
    fn an_address_outside_the_known_files_says_no_name() {
        look();
        let heap = Box::new(5_u64);
        for address in [
            (&raw const *heap).cast(),
            std::ptr::null(),
            std::ptr::without_provenance(usize::MAX),
        ] {
            assert_eq!(place_at(address), Place::Elsewhere);
        }
    }

    #[test]
    fn a_record_is_read_as_it_was_written_and_then_deleted() {
        let folder = tempfile::tempdir().unwrap();
        let folder = folder.path();
        assert_eq!(read(folder), None);
        delete(folder);

        let report = report(Place::Module {
            module: Module::Ntdll,
            offset: u32::MAX,
        });
        let mut line = Line::default();
        write!(line, "{report}").unwrap();
        assert_eq!(line.bytes(), report.to_string().as_bytes());
        let file = Wide::new(path(folder)).unwrap();
        // A shorter one after a longer one leaves nothing of it.
        save(&file, &[b'x'; MAX_REPORT]);
        save(&file, line.bytes());
        assert_eq!(read(folder), Some(report));
        delete(folder);
        assert_eq!(fs::read_dir(folder).unwrap().count(), 0);
    }

    #[test]
    fn a_damaged_record_goes() {
        let folder = tempfile::tempdir().unwrap();
        let folder = folder.path();
        let good = report(Place::Elsewhere).to_string();
        for text in [
            String::new(),
            "{".to_owned(),
            good[..good.len() - 1].to_owned(),
            format!("{good}\n"),
            format!("{good}{}", " ".repeat(1 << 20)),
        ] {
            fs::write(path(folder), text).unwrap();
            assert_eq!(read(folder), None);
            assert_eq!(fs::read_dir(folder).unwrap().count(), 0);
        }
        fs::write(path(folder), [0xff; 40]).unwrap();
        assert_eq!(read(folder), None);
        assert_eq!(fs::read_dir(folder).unwrap().count(), 0);
    }

    #[test]
    fn a_text_that_is_too_long_is_not_cut() {
        let mut line = Line::default();
        line.write_str(&"a".repeat(MAX_REPORT)).unwrap();
        assert!(line.write_str("b").is_err());
        assert_eq!(line.bytes().len(), MAX_REPORT);
    }
}

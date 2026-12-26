//! For tests only: a registry that is none, a key that goes by itself, a second process, a place
//! that notices who opens it, a program with the rights of a normal user, and the gate before everything that changes a PC.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use super::error::{Context, Result, WinError};
use super::folders::system32;
use super::handle::{own, raw};
use super::place::leads_to;
use super::process::Process;
use super::random;
use super::registry::{Hive, Lasting, MAX_VALUE, Registry, Value};
use super::sd::{LocalSd, instance_pipe};
use super::server::{Listener, Waiting};
use super::shell::named;
use super::sid;
use super::token::{Integrity, Token};
use super::wait::wait_any;
use super::wide::Wide;
use crate::hex;
use std::collections::BTreeMap;
use std::ops::Deref;
use std::os::windows::io::{AsHandle, OwnedHandle};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use windows::Win32::Foundation::{
    ERROR_FILE_NOT_FOUND, ERROR_MORE_DATA, ERROR_PROCESS_ABORTED, HANDLE,
};
use windows::Win32::Security::{
    CreateRestrictedToken, DACL_SECURITY_INFORMATION, GetSecurityDescriptorDacl, LUA_TOKEN,
    SID_AND_ATTRIBUTES, SetFileSecurityW, SetTokenInformation, TOKEN_ADJUST_DEFAULT,
    TOKEN_ASSIGN_PRIMARY, TOKEN_DEFAULT_DACL, TOKEN_DUPLICATE, TOKEN_INFORMATION_CLASS,
    TOKEN_MANDATORY_LABEL, TOKEN_OWNER, TOKEN_QUERY, TokenDefaultDacl, TokenIntegrityLevel,
    TokenOwner,
};
use windows::Win32::System::Diagnostics::Debug::{
    SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SetErrorMode,
};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RegDeleteTreeW};
use windows::Win32::System::RemoteDesktop::WTSGetActiveConsoleSessionId;
use windows::Win32::System::Threading::{
    CREATE_NO_WINDOW, CREATE_SUSPENDED, CreateProcessAsUserW, GetCurrentProcess, OpenProcessToken,
    PROCESS_INFORMATION, PROCESS_TERMINATE, STARTUPINFOW,
};
use windows::core::{BOOL, PCWSTR};

/// The first line of every test that changes something outside a folder of its own: a service, the
/// registry of the PC, a scheduled task, Program Files. Such a test is also marked
/// `#[ignore = "changes the PC"]`, and its name begins with `machine_`: so
/// `.github/scripts/machine-tests.ps1` runs it, and notices if it did not. It runs on a disposable
/// machine and nowhere else, and it fails instead of passing without having tested anything.
pub fn only_on_a_disposable_machine() {
    for (name, value) in [("GITHUB_ACTIONS", "true"), ("TASKLUMEN_MACHINE_TESTS", "1")] {
        let is_set = std::env::var_os(name).is_some_and(|found| found == value);
        assert!(
            is_set,
            "this test changes the PC, and {name} is not {value}"
        );
    }
    let facts = Token::of_this_process().and_then(|token| token.facts());
    assert!(
        facts.unwrap().elevated,
        "this test needs administrator rights"
    );
}

/// A path that does not lead to a disk of this PC. Whoever opens it is noticed there, as on another
/// PC.
pub struct Elsewhere {
    path: PathBuf,
    waiting: Waiting,
}

impl Elsewhere {
    /// The path ends with `names`.
    pub fn new(names: &str) -> Self {
        let user = Token::of_this_process().and_then(|token| token.facts());
        let nonce = random::nonce().unwrap();
        let path = format!(r"\\.\pipe\Tasklumen.Test.{nonce}\{names}");
        let mut listener = Listener::new(&path, &instance_pipe(&user.unwrap().user)).unwrap();
        Self {
            path: path.into(),
            waiting: listener.listen().unwrap(),
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn was_opened(&self) -> bool {
        let came = wait_any(&[self.waiting.as_handle()], Some(Duration::ZERO));
        came.unwrap().is_some()
    }
}

/// Whether this program runs in the Windows session of whoever sits in front of this PC. There an
/// approval must work at once, and must not wait until somebody is there.
pub fn is_in_front() -> bool {
    let session = Process::current().and_then(|this| this.session());
    // SAFETY: the call has no conditions.
    session.unwrap() == unsafe { WTSGetActiveConsoleSessionId() }
}

/// A program of Windows with the rights of a normal user, also where the test and everybody else
/// is an administrator, as on the machines of GitHub. It never runs, but it can be the parent of
/// another program. It goes with this value.
pub struct NormalUser(Process);

impl NormalUser {
    /// `program`: the name of one in System32. With `taskhostw.exe`, [`super::shell::find`] finds it
    /// if there is no other one, so a test does that only on a disposable machine.
    pub fn new(program: &str) -> Self {
        let token = token_of_a_normal_user();
        let program = Wide::new(system32().unwrap().join(program)).unwrap();
        let startup = STARTUPINFOW {
            cb: size_of::<STARTUPINFOW>() as u32,
            ..Default::default()
        };
        let mut created = PROCESS_INFORMATION::default();
        // SAFETY: the token is open, the path ends with a 0, and the structures outlive the call.
        unsafe {
            CreateProcessAsUserW(
                Some(raw(&token)),
                program.pcwstr(),
                None,
                None,
                None,
                false,
                CREATE_SUSPENDED | CREATE_NO_WINDOW,
                None,
                PCWSTR::null(),
                &raw const startup,
                &raw mut created,
            )
        }
        .unwrap();
        // SAFETY: the call succeeded, so these are two new handles that only we have.
        let [process, _thread] =
            [created.hProcess, created.hThread].map(|handle| unsafe { own(handle, "a program") });
        Self(Process::from_handle(process.unwrap()))
    }

    pub fn process(&self) -> &Process {
        &self.0
    }
}

impl Drop for NormalUser {
    fn drop(&mut self) {
        let _ = self.0.terminate(1);
    }
}

/// All processes that run this program and not only one of the same name. The caller may end them.
pub fn running(program: &Path) -> Vec<Process> {
    let name = program.file_name().unwrap().to_str().unwrap();
    let open = |pid| Process::open(pid, PROCESS_TERMINATE).ok();
    let is_it = |process: &Process| process.image().is_ok_and(|image| leads_to(&image, program));
    let found = named(name).unwrap().into_iter().filter_map(open);
    found.filter(is_it).collect()
}

/// From now on nobody but an administrator can read or change this file. What it had before, inherited
/// or its own, is gone.
pub fn only_for_administrators(file: &Path) -> Result<()> {
    let access = LocalSd::new("D:P(A;;FA;;;BA)")?;
    let file = Wide::new(file)?;
    // SAFETY: the path ends with a 0, and the security descriptor outlives the call.
    unsafe { SetFileSecurityW(file.pcwstr(), DACL_SECURITY_INFORMATION, access.psd()) }
        .ok()
        .context("protect a file")
}

/// Our own without the rights of an administrator.
fn token_of_a_normal_user() -> OwnedHandle {
    let access = TOKEN_DUPLICATE | TOKEN_QUERY | TOKEN_ASSIGN_PRIMARY | TOKEN_ADJUST_DEFAULT;
    let mut ours = HANDLE::default();
    // SAFETY: the first argument stands for this process, and the token outlives the call.
    unsafe { OpenProcessToken(GetCurrentProcess(), access, &raw mut ours) }.unwrap();
    // SAFETY: the call succeeded, so this is a new handle that only we have.
    let ours = unsafe { own(ours, "a token") }.unwrap();
    let mut token = HANDLE::default();
    // SAFETY: the token is open, and the new one outlives the call.
    unsafe { CreateRestrictedToken(raw(&ours), LUA_TOKEN, None, None, None, &raw mut token) }
        .unwrap();
    // SAFETY: the call succeeded, so this is a new handle that only we have.
    let token = unsafe { own(token, "a token") }.unwrap();

    let level = sid::integrity(Integrity::MEDIUM.0);
    let label = TOKEN_MANDATORY_LABEL {
        Label: SID_AND_ATTRIBUTES {
            Sid: level.psid(),
            Attributes: 0x20,
        },
    };
    // SAFETY: the structure belongs to the class, and the identifier in it is still there.
    unsafe { set(&token, TokenIntegrityLevel, &label) };
    // What an administrator creates belongs to all of them, and then this user could not open it.
    let user = Token::of_this_process().unwrap().facts().unwrap().user;
    let owner = TOKEN_OWNER { Owner: user.psid() };
    // SAFETY: as above.
    unsafe { set(&token, TokenOwner, &owner) };
    let access = LocalSd::new(&format!("D:(A;;GA;;;SY)(A;;GA;;;{user})")).unwrap();
    let mut list = TOKEN_DEFAULT_DACL::default();
    let (mut is_there, mut is_default) = (BOOL(0), BOOL(0));
    // SAFETY: the security descriptor lives until the end of this function, and the three results
    // outlive the call.
    unsafe {
        GetSecurityDescriptorDacl(
            access.psd(),
            &raw mut is_there,
            &raw mut list.DefaultDacl,
            &raw mut is_default,
        )
    }
    .unwrap();
    // SAFETY: the structure belongs to the class, and the list that it leads to is still there.
    unsafe { set(&token, TokenDefaultDacl, &list) };
    token
}

/// # Safety
///
/// `T` must be what Windows reads for this class, and what it points to must be there.
unsafe fn set<T>(token: &OwnedHandle, class: TOKEN_INFORMATION_CLASS, value: &T) {
    // SAFETY: the token is open, the value has this size, and the caller promises the rest.
    unsafe {
        SetTokenInformation(
            raw(token),
            class,
            std::ptr::from_ref(value).cast(),
            size_of::<T>() as u32,
        )
    }
    .unwrap();
}

const CHILD: &str = "TASKLUMEN_TEST_CHILD";

/// For a test that ends its process or changes it for good. It calls this first, with its own full
/// name, and gets the end of a second process in which only this test runs. There the result is
/// `None`, and the test does what it wants to try.
pub fn child(test: &str) -> Option<ExitStatus> {
    if std::env::var_os(CHILD).is_some_and(|name| name == test) {
        // Windows shall not report the end that the test is about.
        // SAFETY: the call has no conditions.
        unsafe { SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX) };
        return None;
    }
    let end = Command::new(std::env::current_exe().unwrap())
        .args([test, "--exact", "--include-ignored", "--test-threads=1"])
        .env(CHILD, test)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    // Shown only if the test fails.
    print!("{}", String::from_utf8_lossy(&end.stdout));
    Some(end.status)
}

/// Whoever goes to `link` comes to the folder `target`.
pub fn junction(link: &Path, target: &Path) {
    let made = Command::new("cmd.exe")
        .args(["/d", "/c", "mklink", "/J"])
        .args([link, target])
        .output()
        .unwrap();
    assert!(made.status.success());
}

/// `HKEY_CURRENT_USER\Software\TasklumenTest-<random>`, real and empty. It goes with this value.
pub struct TestHive {
    hive: Hive,
    path: String,
}

impl TestHive {
    #[allow(clippy::new_without_default, reason = "it creates something")]
    pub fn new() -> Self {
        let name = hex::encode(&random::bytes::<8>().unwrap());
        let path = format!(r"Software\TasklumenTest-{name}\");
        let hive = Hive::current_user().below(&path);
        hive.create_key("", Lasting::Always).unwrap();
        Self { hive, path }
    }

    /// Below the settings of the user, with a backslash at the end.
    pub fn path(&self) -> &str {
        &self.path
    }
}

impl Deref for TestHive {
    type Target = Hive;

    fn deref(&self) -> &Hive {
        &self.hive
    }
}

impl Drop for TestHive {
    fn drop(&mut self) {
        let path = Wide::new(self.path.trim_end_matches('\\')).unwrap();
        // SAFETY: the path ends with a 0. It leads to the key that `new` has created.
        let _ = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, path.pcwstr()) };
    }
}

/// A registry in memory. It can also stop in the middle, as a PC does when the power goes.
pub struct FakeRegistry(Mutex<State>);

#[derive(Clone, Default)]
struct State {
    keys: Keys,
    /// Every state since the last `flush`, the present one included.
    unsaved: Vec<Keys>,
    /// How many changes are still possible.
    left: Option<usize>,
}

/// By path and name in lower case.
type Keys = BTreeMap<String, FakeKey>;

#[derive(Clone, PartialEq)]
struct FakeKey {
    /// The last part of the path, as it was written.
    name: String,
    lasting: Lasting,
    values: BTreeMap<String, (String, Value)>,
}

impl Default for FakeRegistry {
    fn default() -> Self {
        Self::of(Keys::new())
    }
}

impl FakeRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    fn of(keys: Keys) -> Self {
        Self(Mutex::new(State {
            unsaved: vec![keys.clone()],
            keys,
            left: None,
        }))
    }

    /// After this many more changes every call is an error, as if the program had ended there. A
    /// `flush` counts as a change.
    pub fn stop_after(&self, changes: usize) {
        self.state().left = Some(changes);
    }

    /// Everything that can be there after the power went at this moment: what was saved with
    /// `flush`, and each later state, because Windows also saves by itself. Keys that last until
    /// the restart are gone.
    pub fn after_power_cut(&self) -> Vec<Self> {
        let mut possible = self.state().unsaved.clone();
        for keys in &mut possible {
            keys.retain(|_, key| key.lasting == Lasting::Always);
        }
        possible.dedup();
        possible.into_iter().map(Self::of).collect()
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn look<T>(&self, look: impl FnOnce(&Keys) -> T) -> Result<T> {
        let state = self.state();
        if state.left == Some(0) {
            return Err(WinError::new("the end of the test", ERROR_PROCESS_ABORTED));
        }
        Ok(look(&state.keys))
    }

    fn change<T>(&self, change: impl FnOnce(&mut Keys) -> Result<T>) -> Result<T> {
        self.look(|_| ())?;
        let mut state = self.state();
        let result = change(&mut state.keys)?;
        let keys = state.keys.clone();
        state.unsaved.push(keys);
        state.left = state.left.map(|left| left.saturating_sub(1));
        Ok(result)
    }
}

fn lower(text: &str) -> String {
    text.trim_end_matches('\\').to_lowercase()
}

fn missing(what: &'static str) -> WinError {
    WinError::new(what, ERROR_FILE_NOT_FOUND)
}

impl Registry for FakeRegistry {
    fn read(&self, key: &str, name: &str) -> Result<Option<Value>> {
        let found = self.look(|keys| {
            let (_, value) = keys.get(&lower(key))?.values.get(&name.to_lowercase())?;
            Some(value.clone())
        })?;
        match found {
            Some(value) if value.data.len() > MAX_VALUE => {
                Err(WinError::new("read from the registry", ERROR_MORE_DATA))
            }
            found => Ok(found),
        }
    }

    fn write(&self, key: &str, name: &str, value: &Value) -> Result<()> {
        self.change(|keys| {
            let key = keys.get_mut(&lower(key));
            let values = &mut key.ok_or_else(|| missing("write to the registry"))?.values;
            let entry = values.entry(name.to_lowercase());
            entry.or_insert((name.to_owned(), value.clone())).1 = value.clone();
            Ok(())
        })
    }

    fn delete(&self, key: &str, name: &str) -> Result<()> {
        self.change(|keys| {
            if let Some(key) = keys.get_mut(&lower(key)) {
                key.values.remove(&name.to_lowercase());
            }
            Ok(())
        })
    }

    fn create_key(&self, key: &str, lasting: Lasting) -> Result<bool> {
        self.change(|keys| {
            let mut path = String::new();
            let mut is_new = false;
            for name in key.split('\\').filter(|name| !name.is_empty()) {
                path = lower(&format!("{path}\\{name}"));
                let path = path.trim_start_matches('\\').to_owned();
                is_new = !keys.contains_key(&path);
                keys.entry(path).or_insert_with(|| FakeKey {
                    name: name.to_owned(),
                    lasting,
                    values: BTreeMap::new(),
                });
            }
            Ok(is_new)
        })
    }

    fn delete_empty_key(&self, key: &str) -> Result<bool> {
        if !self.keys(key)?.is_empty() || !self.values(key)?.is_empty() {
            return Ok(false);
        }
        self.change(|keys| {
            keys.remove(&lower(key));
            Ok(true)
        })
    }

    fn keys(&self, key: &str) -> Result<Vec<String>> {
        self.look(|keys| {
            let above = format!("{}\\", lower(key));
            keys.iter()
                .filter_map(|(path, key)| {
                    let name = path.strip_prefix(&above)?;
                    (!name.contains('\\')).then(|| key.name.clone())
                })
                .collect()
        })
    }

    fn values(&self, key: &str) -> Result<Vec<String>> {
        self.look(|keys| {
            let values = keys
                .get(&lower(key))
                .into_iter()
                .flat_map(|key| &key.values);
            values.map(|(_, (name, _))| name.clone()).collect()
        })
    }

    fn flush(&self, key: &str) -> Result<()> {
        self.change(|keys| {
            let exists = keys.contains_key(&lower(key));
            exists
                .then_some(())
                .ok_or_else(|| missing("save the registry"))
        })?;
        let mut state = self.state();
        state.unsaved = vec![state.keys.clone()];
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_power_cut_keeps_the_order() {
        let fake = FakeRegistry::new();
        fake.create_key("k", Lasting::Always).unwrap();
        fake.write("k", "a", &Value::from_number(1)).unwrap();
        fake.flush("k").unwrap();
        fake.write("k", "a", &Value::from_number(2)).unwrap();
        fake.create_key("gone", Lasting::UntilRestart).unwrap();
        fake.write("k", "b", &Value::from_number(3)).unwrap();

        let found: Vec<_> = fake
            .after_power_cut()
            .iter()
            .map(|one| {
                assert_eq!(one.create_key("gone", Lasting::Always), Ok(true));
                (one.number("k", "a").unwrap(), one.number("k", "b").unwrap())
            })
            .collect();
        // Never the last change without the one before it.
        assert_eq!(
            found,
            [(Some(1), None), (Some(2), None), (Some(2), Some(3))]
        );
    }

    #[test]
    fn a_program_that_has_ended_changes_nothing_more() {
        let fake = FakeRegistry::new();
        fake.create_key("k", Lasting::Always).unwrap();
        fake.stop_after(1);
        fake.write("k", "a", &Value::from_number(1)).unwrap();
        assert!(fake.write("k", "b", &Value::from_number(1)).is_err());
        assert!(fake.read("k", "a").is_err());
        let after = fake.after_power_cut().pop().unwrap();
        assert_eq!(after.number("k", "a"), Ok(Some(1)));
        assert_eq!(after.number("k", "b"), Ok(None));
    }

    #[test]
    fn a_test_that_changes_the_pc_does_not_run_here() {
        // On a machine where it may run, this test has nothing to say.
        if std::env::var_os("TASKLUMEN_MACHINE_TESTS").is_none() {
            assert!(std::panic::catch_unwind(only_on_a_disposable_machine).is_err());
        }
    }
}

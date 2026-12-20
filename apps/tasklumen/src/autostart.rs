//! Whether Windows starts the icon in the tray when the user signs in (`contracts.md` 12.6): one value
//! in the Run key of the user, which is there only if the user turned it on in Settings.

use std::{path::Path, sync::OnceLock};
use tasklumen_ipc::{
    names::{PRODUCT, arg, file, registry},
    win::{
        error::Result,
        install::Install,
        registry::{Hive, Lasting, Registry, Value},
    },
};

/// The command in the value, and the registry of the user. `None` in a test that has a Tasklumen of
/// its own: it never touches what starts on this PC.
fn real() -> Option<(&'static str, Hive)> {
    #[cfg(feature = "fault-switches")]
    if crate::faults::instance().is_some() {
        return None;
    }
    // The path stays the same as long as the program runs, and the switch is looked at often.
    static COMMAND: OnceLock<Option<String>> = OnceLock::new();
    let ours = COMMAND.get_or_init(|| {
        let program = std::env::current_exe().ok()?;
        let install = Install::of_this_pc().ok();
        Some(command(&program, install.as_ref()))
    });
    Some((ours.as_deref()?, Hive::current_user()))
}

pub(crate) fn is_on() -> bool {
    real().is_some_and(|(command, user)| is_on_in(&user, command).unwrap_or(false))
}

/// Returns whether Windows allowed it.
pub(crate) fn set(on: bool) -> bool {
    let Some((command, user)) = real() else {
        return false;
    };
    let done = if on {
        turn_on(&user, command)
    } else {
        turn_off(&user, command)
    };
    if let Err(error) = &done {
        eprintln!("The start with Windows was not changed: {error}");
    }
    done.is_ok()
}

/// The installed copy starts through the launcher, whose path stays the same after an update.
fn command(program: &Path, install: Option<&Install>) -> String {
    let launcher = install
        .filter(|install| install.version_of(program, &[file::APP]).is_some())
        .map(Install::launcher);
    let program = launcher.as_deref().unwrap_or(program);
    format!("\"{}\" {}", program.display(), arg::TRAY)
}

/// The value may belong to another copy of Tasklumen, for example a portable one.
fn is_ours(user: &impl Registry, command: &str) -> Result<bool> {
    let value = user.text(registry::RUN, PRODUCT)?;
    Ok(value.is_some_and(|value| value.eq_ignore_ascii_case(command)))
}

fn is_on_in(user: &impl Registry, command: &str) -> Result<bool> {
    // Task Manager and Settings of Windows leave the value alone and switch it off here: an odd first
    // byte. Without a value here it is on.
    let switch = user.read(registry::RUN_SWITCHES, PRODUCT)?;
    let first = switch.and_then(|value| value.as_bytes()?.first().copied());
    Ok(is_ours(user, command)? && first.is_none_or(|first| first % 2 == 0))
}

fn turn_on(user: &impl Registry, command: &str) -> Result<()> {
    user.create_key(registry::RUN, Lasting::Always)?;
    user.write(registry::RUN, PRODUCT, &Value::from_text(command))?;
    user.delete(registry::RUN_SWITCHES, PRODUCT)
}

fn turn_off(user: &impl Registry, command: &str) -> Result<()> {
    if is_ours(user, command)? {
        user.delete(registry::RUN, PRODUCT)?;
        user.delete(registry::RUN_SWITCHES, PRODUCT)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tasklumen_ipc::{version::AppVersion, win::testing::FakeRegistry};

    const OURS: &str = r#""D:\Tools\tasklumen.exe" --tray"#;

    #[test]
    fn it_is_turned_on_and_off_and_leaves_nothing() {
        let user = FakeRegistry::default();
        assert!(!is_on_in(&user, OURS).unwrap());
        turn_on(&user, OURS).unwrap();
        assert!(is_on_in(&user, OURS).unwrap());
        // As Task Manager switches it off and on.
        user.create_key(registry::RUN_SWITCHES, Lasting::Always)
            .unwrap();
        for (first, on) in [(3, false), (2, true), (1, false)] {
            let switch = Value::from_bytes(&[first, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8]);
            user.write(registry::RUN_SWITCHES, PRODUCT, &switch)
                .unwrap();
            assert_eq!(is_on_in(&user, OURS).unwrap(), on, "{first}");
        }
        // Who turns it on here means it.
        turn_on(&user, OURS).unwrap();
        assert!(is_on_in(&user, OURS).unwrap());
        turn_off(&user, OURS).unwrap();
        for key in [registry::RUN, registry::RUN_SWITCHES] {
            assert!(user.values(key).unwrap().is_empty(), "{key}");
        }
    }

    #[test]
    fn the_entry_of_another_copy_stays_until_this_one_is_turned_on() {
        let user = FakeRegistry::default();
        let other = r#""C:\Other\tasklumen.exe" --tray"#;
        turn_on(&user, other).unwrap();
        assert!(!is_on_in(&user, OURS).unwrap());
        turn_off(&user, OURS).unwrap();
        assert!(is_on_in(&user, other).unwrap());
        turn_on(&user, OURS).unwrap();
        assert!(is_on_in(&user, OURS).unwrap());
    }

    #[test]
    fn the_installed_copy_starts_through_the_launcher() {
        let folder = tempfile::tempdir().unwrap();
        let install = Install::at(folder.path().into());
        let version = install.version_folder(&AppVersion::new("0.1.0").unwrap());
        fs::create_dir(&version).unwrap();
        let app = version.join(file::APP);
        fs::write(&app, "").unwrap();
        let expected = format!("\"{}\" --tray", install.launcher().display());
        assert_eq!(command(&app, Some(&install)), expected);
        let portable = Path::new(r"D:\Tools\tasklumen.exe");
        assert_eq!(command(portable, Some(&install)), OURS);
        assert_eq!(command(portable, None), OURS);
    }
}

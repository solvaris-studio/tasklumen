//! Whether a path that somebody else has chosen leads to a place of ours.
//!
//! As soon as anybody opens a path to another PC, Windows signs in there with the account of this
//! program. So the text of the path decides first, and nothing is opened that is not our own place.

use super::file::FileId;
use super::wide::{Wide, from_units};
use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf, Prefix};
use windows::Win32::Storage::FileSystem::GetShortPathNameW;

/// Whether `path` is another spelling of `ours`, and the file or folder is there. `false` also if
/// that cannot be found out.
///
/// Upper and lower case, the short names of old programs, `..` and `\\?\` make no difference. A
/// link of somebody else does, and so does a second name of the same file: Windows names the real
/// place of a running program.
pub fn leads_to(path: &Path, ours: &Path) -> bool {
    let same = || Some(FileId::of_path(path).ok()? == FileId::of_path(ours).ok()?);
    names(path, ours) && same() == Some(true)
}

/// Compares only the text. Of the two, only `ours` is ever opened.
fn names(path: &Path, ours: &Path) -> bool {
    let Some(path) = Way::of(path) else {
        return false;
    };
    // The folder for programs may have been moved away, and a junction leads there. Then Windows
    // names the real place.
    path.is(ours) || std::fs::canonicalize(ours).is_ok_and(|real| path.is(&real))
}

/// A drive with a letter, and the names on the way from there.
struct Way<'a> {
    drive: u8,
    names: Vec<&'a OsStr>,
}

impl<'a> Way<'a> {
    /// `None`: the path leads to another PC or to a device, or it depends on the current folder.
    fn of(path: &'a Path) -> Option<Self> {
        let mut parts = path.components();
        let Component::Prefix(prefix) = parts.next()? else {
            return None;
        };
        let (Prefix::Disk(drive) | Prefix::VerbatimDisk(drive)) = prefix.kind() else {
            return None;
        };
        if parts.next()? != Component::RootDir {
            return None;
        }
        let mut names = Vec::new();
        for part in parts {
            match part {
                // As it is. Windows drops a dot at the end of a name, but anybody may create the
                // folder `Program Files.` beside the real one.
                Component::Normal(name) => names.push(name),
                Component::ParentDir => _ = names.pop(),
                Component::CurDir => {}
                Component::Prefix(_) | Component::RootDir => return None,
            }
        }
        Some(Self { drive, names })
    }

    fn is(&self, ours: &Path) -> bool {
        let short = short(ours);
        let short = short.as_deref().and_then(Way::of);
        let Some(ours) = Way::of(ours) else {
            return false;
        };
        let is_short = |index: usize, name: &OsStr| {
            let short = short.as_ref().and_then(|short| short.names.get(index));
            short.is_some_and(|short| name.eq_ignore_ascii_case(short))
        };
        self.drive.eq_ignore_ascii_case(&ours.drive)
            && self.names.len() == ours.names.len()
            && (self.names.iter().zip(&ours.names).enumerate()).all(|(index, (name, long))| {
                name.eq_ignore_ascii_case(long) || is_short(index, name)
            })
    }
}

/// The same path with the short name of every part that has one, such as `C:\PROGRA~1`.
fn short(path: &Path) -> Option<PathBuf> {
    let path = Wide::new(path).ok()?;
    let mut found = [0; 1024];
    // SAFETY: the path ends with a 0, and the function gets the length of the buffer.
    let length = unsafe { GetShortPathNameW(path.pcwstr(), Some(&mut found)) };
    // Without room for all of it, the length is the one that it would need.
    let is_whole = (1..found.len()).contains(&(length as usize));
    is_whole.then(|| from_units(&found).into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::win::testing::Elsewhere;
    use std::fs;
    use std::process::Command;

    /// `C:\...` and not a short name in it, as Windows names the place of a program.
    fn real(folder: &Path) -> PathBuf {
        let real = fs::canonicalize(folder).unwrap();
        real.to_str().unwrap().strip_prefix(r"\\?\").unwrap().into()
    }

    fn junction(link: &Path, target: &Path) {
        let made = Command::new("cmd.exe")
            .args(["/d", "/c", "mklink", "/J"])
            .args([link, target])
            .output()
            .unwrap();
        assert!(made.status.success());
    }

    #[test]
    fn a_path_to_another_place_is_not_opened() {
        let folder = tempfile::tempdir().unwrap();
        let ours = folder.path().join("a.exe");
        fs::write(&ours, "a").unwrap();
        let elsewhere = Elsewhere::new("a.exe");
        assert!(!leads_to(elsewhere.path(), &ours));
        assert!(!elsewhere.was_opened());
        // Otherwise this test would show nothing.
        let _ = FileId::of_path(elsewhere.path());
        assert!(elsewhere.was_opened());
    }

    #[test]
    fn only_a_spelling_of_our_own_place_counts() {
        let ours = Path::new(r"C:\Program Files\Tasklumen\tl.exe");
        for path in [
            r"C:\Program Files\Tasklumen\tl.exe",
            r"c:\program files\TASKLUMEN\TL.EXE",
            r"C:/Program Files/Tasklumen/tl.exe",
            r"C:\Program Files\.\other\..\Tasklumen\tl.exe",
            r"\\?\C:\Program Files\Tasklumen\tl.exe",
        ] {
            assert!(names(Path::new(path), ours), "{path}");
        }
        for path in [
            r"D:\Program Files\Tasklumen\tl.exe",
            r"C:\Program Files\Tasklumen",
            r"C:\Program Files\Tasklumen\tl.exe\tl.exe",
            r"C:\Program Files.\Tasklumen\tl.exe",
            r"C:\Program Files \Tasklumen\tl.exe",
            r"C:\Program Files\Tasklumen\tl.exe::$DATA",
            r"C:Program Files\Tasklumen\tl.exe",
            r"\Program Files\Tasklumen\tl.exe",
            r"\\tasklumen.invalid\C$\Program Files\Tasklumen\tl.exe",
            r"\\?\UNC\tasklumen.invalid\C$\Program Files\Tasklumen\tl.exe",
            r"\\.\C:\Program Files\Tasklumen\tl.exe",
            r"\\?\GLOBALROOT\Device\Mup\tasklumen.invalid\C$\Program Files\Tasklumen\tl.exe",
            r"\??\C:\Program Files\Tasklumen\tl.exe",
            "tl.exe",
            "",
        ] {
            assert!(!names(Path::new(path), ours), "{path}");
        }
    }

    #[test]
    fn other_ways_to_our_place_lead_there() {
        let folder = tempfile::tempdir().unwrap();
        let root = real(folder.path());
        let place = |path: &str| root.join(path);
        fs::create_dir_all(place("the real folder")).unwrap();
        let ours = place(r"the real folder\a program.exe");
        fs::write(&ours, "a").unwrap();
        junction(&place("moved"), &place("the real folder"));

        assert!(leads_to(&ours, &ours));
        let verbatim = format!(r"\\?\{}", ours.display());
        assert!(leads_to(Path::new(&verbatim), &ours));
        // Our folder has been moved away, and Windows names the real place.
        assert!(leads_to(&ours, &place(r"moved\a program.exe")));
        // Not every drive has short names.
        let short = short(&ours).unwrap();
        if short.file_name() == ours.file_name() {
            eprintln!("not tried with short names: this drive has none");
        } else {
            assert!(leads_to(&short, &ours), "{}", short.display());
            assert!(leads_to(&ours, &short), "{}", short.display());
            let mixed = short.with_file_name("A Program.exe");
            assert!(leads_to(&mixed, &ours), "{}", mixed.display());
        }

        // The same file under another name, and a link that is not ours.
        fs::hard_link(&ours, place("b.exe")).unwrap();
        assert!(!leads_to(&place("b.exe"), &ours));
        assert!(!leads_to(&place(r"moved\a program.exe"), &ours));
        assert!(!leads_to(&place("missing.exe"), &place("missing.exe")));
    }
}

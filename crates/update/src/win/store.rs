//! The folder `update` in the data of the user: what this copy has seen, and the package that it has
//! downloaded.
//!
//! Every program of the user can change both. So whoever installs the package checks it again, and
//! without the other file a copy just knows as little as a new one.

use super::disk::{is_held, open, remove, save};
use crate::order::{Installed, Order, Seen};
use crate::release::{Kind, PRODUCT, Target};
use crate::verify::Verified;
use semver::Version;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use tasklumen_ipc::win::error::{Context, Result};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND};

const SEEN: &str = "seen";

/// More than [`Seen`] has, so a file that is too long is noticed.
const MAX_SEEN: u64 = 64;

/// The newest manifest that this copy has seen. `None`: there was none yet, or the file is damaged.
pub fn seen(folder: &Path) -> Result<Option<Seen>> {
    let file = match open(&folder.join(SEEN)) {
        Err(error) if error.is(ERROR_FILE_NOT_FOUND) || error.is(ERROR_PATH_NOT_FOUND) => {
            return Ok(None);
        }
        file => file?,
    };
    let mut bytes = Vec::new();
    file.take(MAX_SEEN)
        .read_to_end(&mut bytes)
        .context("read what was seen")?;
    Ok(Seen::from_bytes(&bytes))
}

/// Keeps what [`check`](super::check) has returned, also if there is nothing to install. What it
/// has refused is never kept, or a thief could use up all numbers with one release.
pub fn keep(folder: &Path, release: &Verified) -> Result<()> {
    fs::create_dir_all(folder).context("create a folder")?;
    save(&folder.join(SEEN), &Seen::of(release).to_bytes())
}

/// Where [`download`](super::download) puts the package of a release.
pub fn package(folder: &Path, release: &Verified, kind: Kind) -> PathBuf {
    folder.join(release.release().package_name(Target::THIS, kind))
}

/// Deletes the packages that are not newer than this copy, and what is left of a download that did
/// not end. For a copy whose start has settled. A package that setup is just reading goes later.
pub fn tidy(folder: &Path, installed: &Installed) -> Result<()> {
    let what = "look for old packages";
    let entries = match fs::read_dir(folder).context(what) {
        Err(error) if error.is(ERROR_PATH_NOT_FOUND) => return Ok(()),
        entries => entries?,
    };
    for entry in entries {
        let path = entry.context(what)?.path();
        let name = path.file_name().and_then(|name| name.to_str());
        let goes = name.is_some_and(|name| {
            let is_newer =
                |(version, order)| version > installed.version && order > installed.order;
            name.ends_with(".part") || parse(name).is_some_and(|package| !is_newer(package))
        });
        match if goes { remove(&path) } else { Ok(()) } {
            Err(error) if is_held(&error) => {}
            result => result?,
        }
    }
    Ok(())
}

/// Whether something is in the folder that [`remove_all`] deletes.
pub fn has_files(folder: &Path) -> Result<bool> {
    ours(folder).map(|files| !files.is_empty())
}

/// Deletes everything that this copy has put into the folder, and the folder if it is empty then.
/// For a user who removes the copy with all of their data. It tries every file, also after one that
/// stays. A file that it does not know belongs to somebody else.
pub fn remove_all(folder: &Path) -> Result<()> {
    let mut result = Ok(());
    for file in ours(folder)? {
        if let Err(error) = remove(&file) {
            result = Err(error);
        }
    }
    if is_folder(folder)? {
        // Only if it is empty.
        let _ = fs::remove_dir(folder);
    }
    result
}

/// The files that [`keep`] and [`download`](super::download) make, also the unfinished ones.
fn ours(folder: &Path) -> Result<Vec<PathBuf>> {
    let what = "look for the files of the update check";
    let mut found = Vec::new();
    if !is_folder(folder)? {
        return Ok(found);
    }
    for entry in fs::read_dir(folder).context(what)? {
        let entry = entry.context(what)?;
        let name = entry.file_name();
        let is_ours = name.to_str().is_some_and(|name| {
            let name = name.strip_suffix(".part").unwrap_or(name);
            name == SEEN || parse(name).is_some()
        });
        // Not a link: what it leads to belongs to somebody else.
        if is_ours && entry.file_type().context(what)?.is_file() {
            found.push(entry.path());
        }
    }
    Ok(found)
}

/// Not a link to a folder.
fn is_folder(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path).context("look for a folder") {
        Err(error) if error.is(ERROR_FILE_NOT_FOUND) || error.is(ERROR_PATH_NOT_FOUND) => Ok(false),
        data => Ok(data?.is_dir()),
    }
}

/// What the name of a package says: see
/// [`Release::package_name`](crate::release::Release::package_name).
fn parse(name: &str) -> Option<(Version, Order)> {
    let name = name.strip_prefix(PRODUCT)?.strip_prefix('-')?;
    let name = name.strip_suffix(".pkg")?;
    // The version can have a hyphen too, so this begins at the end.
    let mut parts = name.rsplitn(4, '-');
    let (epoch, seq) = parts.next()?.split_once('.')?;
    let order = Order {
        epoch: epoch.parse().ok()?,
        seq: seq.parse().ok()?,
    };
    let (_kind, _target) = (parts.next()?, parts.next()?);
    Some((parts.next()?.parse().ok()?, order))
}

#[cfg(test)]
mod tests {
    use super::super::disk::unfinished;
    use super::*;
    use crate::order::is_fresh;
    use crate::testing::example::{release, release_key, verified};

    #[test]
    fn what_was_seen_is_still_known_after_a_restart() {
        let place = tempfile::tempdir().unwrap();
        let folder = place.path().join("data").join("update");
        assert_eq!(seen(&folder), Ok(None));
        let older = release("1.5.0", 1, 6);
        // The same version, signed again.
        let mut newer = release("1.5.0", 1, 7);
        newer.expires += 60 * 24 * 60 * 60;
        let [older, newer] = [older, newer].map(|release| verified(&release, &release_key()));
        for release in [&older, &newer] {
            keep(&folder, release).unwrap();
            let seen = seen(&folder).unwrap().unwrap();
            assert_eq!(seen, Seen::of(release));
            assert_eq!(seen.expires, release.release().expires);
        }
        // An update that the user has put off is offered again.
        let last = seen(&folder).unwrap();
        assert!(is_fresh(&newer, last.as_ref()));
        assert!(!is_fresh(&older, last.as_ref()));

        // Nobody is stuck with a damaged file.
        let bytes = fs::read(folder.join(SEEN)).unwrap();
        for damaged in [&bytes[1..], b"", &[&bytes[..], b"x"].concat()] {
            fs::write(folder.join(SEEN), damaged).unwrap();
            assert_eq!(seen(&folder), Ok(None));
        }
        keep(&folder, &newer).unwrap();
        assert_eq!(seen(&folder), Ok(last));
    }

    /// For a user who removes the program with all of their data.
    #[test]
    fn everything_of_ours_goes_and_nothing_else() {
        let place = tempfile::tempdir().unwrap();
        let folder = place.path().join("update");
        assert_eq!(has_files(&folder), Ok(false));
        remove_all(&folder).unwrap();

        let release = verified(&release("1.6.0", 2, 7), &release_key());
        let ours = || {
            keep(&folder, &release).unwrap();
            let package = package(&folder, &release, Kind::Portable);
            fs::write(&package, "").unwrap();
            // What a power cut leaves.
            fs::write(unfinished(&package), "").unwrap();
            fs::write(unfinished(&folder.join(SEEN)), "").unwrap();
        };
        ours();
        assert_eq!(has_files(&folder), Ok(true));
        remove_all(&folder).unwrap();
        assert!(!folder.exists());

        ours();
        let others = ["a.pkg.part", "notes.txt", "seen.txt", "tasklumen.pkg"];
        for name in others {
            fs::write(folder.join(name), "").unwrap();
        }
        // A folder with a name of ours is not of ours.
        let copies = unfinished(&package(&folder, &release, Kind::Installed));
        fs::create_dir(&copies).unwrap();
        remove_all(&folder).unwrap();
        assert_eq!(has_files(&folder), Ok(false));
        assert!(others.iter().all(|name| folder.join(name).exists()) && copies.exists());
        assert_eq!(fs::read_dir(&folder).unwrap().count(), others.len() + 1);
    }

    #[test]
    fn what_a_link_leads_to_stays() {
        let place = tempfile::tempdir().unwrap();
        let (real, link) = (place.path().join("real"), place.path().join("update"));
        fs::create_dir(&real).unwrap();
        fs::write(real.join(SEEN), "of somebody else").unwrap();
        let made = std::process::Command::new("cmd.exe")
            .args(["/d", "/c", "mklink", "/J"])
            .args([&link, &real])
            .output()
            .unwrap();
        assert!(made.status.success());
        assert!(link.join(SEEN).exists());
        assert_eq!(has_files(&link), Ok(false));
        remove_all(&link).unwrap();
        assert!(real.join(SEEN).exists() && link.exists());
    }

    #[test]
    fn only_a_newer_package_stays() {
        let folder = tempfile::tempdir().unwrap();
        let folder = folder.path();
        let installed = Installed {
            version: "1.5.0".parse().unwrap(),
            order: Order { epoch: 2, seq: 6 },
        };
        tidy(&folder.join("missing"), &installed).unwrap();

        let name = |version, epoch, seq| {
            let release = verified(&release(version, epoch, seq), &release_key());
            package(folder, &release, Kind::Portable)
        };
        let newer = [
            name("1.6.0", 2, 7),
            name("1.6.0-beta.1", 3, 1),
            // Of somebody else.
            folder.join("tasklumen.pkg"),
            folder.join("notes.txt"),
        ];
        let older = [
            name("1.4.0", 2, 5),
            name("1.5.0", 2, 6),
            // This version, signed again. The program does not know that number.
            name("1.5.0", 2, 7),
            name("1.5.0-beta.9", 2, 4),
            // From before a change of the keys.
            name("1.6.0", 1, 9),
            folder.join("a.pkg.part"),
        ];
        for path in newer.iter().chain(&older) {
            fs::write(path, "").unwrap();
        }
        let in_use = open(&older[0]).unwrap();
        tidy(folder, &installed).unwrap();
        assert!(newer.iter().all(|path| path.exists()));
        let left = |paths: &[PathBuf]| paths.iter().filter(|path| path.exists()).count();
        assert_eq!((left(&older), older[0].exists()), (1, true));
        drop(in_use);
        tidy(folder, &installed).unwrap();
        assert_eq!(left(&older), 0);
    }
}

//! What the build scripts of the programs that can run with administrator rights share, and a test
//! that it has arrived in the finished program.

use std::path::Path;

mod version;

pub use version::COMPANY;

/// The product name in a build that trusts the keys of a test (`crates/update`). It must differ.
const TEST_PRODUCT: &str = "Tasklumen (test)";

/// Call this from `build.rs` for each program file of the package: it gets the icon, the product, the
/// version, the company and this description, which names the part (contracts C55).
pub fn version(file: &str, description: &str) {
    println!("cargo::rerun-if-env-changed=TASKLUMEN_TEST_KEYS");
    let variable = |name| std::env::var(name).expect("cargo sets it");
    if variable("CARGO_CFG_TARGET_ENV") != "msvc" {
        return;
    }
    let product = if std::env::var_os("TASKLUMEN_TEST_KEYS").is_some() {
        TEST_PRODUCT
    } else {
        "Tasklumen"
    };
    let details = version::Details {
        product,
        version: &variable("CARGO_PKG_VERSION"),
        description,
        file,
    };
    let path = Path::new(&variable("OUT_DIR")).join(format!("{file}.res"));
    std::fs::write(&path, version::resource(&details, version::ICON)).expect("the folder is ours");
    println!("cargo::rustc-link-arg-bin={file}={}", path.display());
}

/// Libraries that the program or a library of Windows asks for come from System32 only.
/// `LOAD_LIBRARY_SEARCH_SYSTEM32`.
const SYSTEM32_ONLY: u16 = 0x800;

/// Call this from `build.rs` with the application manifest of the program, a file beside it.
pub fn program(manifest: &str) {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed={manifest}");
    let variable = |name| std::env::var(name).expect("cargo sets it");
    if variable("CARGO_CFG_TARGET_ENV") != "msvc" {
        return;
    }
    // Only a program of this profile goes to a user, and the script itself cannot set the flag.
    let for_users = Path::new(&variable("OUT_DIR"))
        .iter()
        .any(|folder| folder == "release-privileged");
    if for_users && !variable("CARGO_ENCODED_RUSTFLAGS").contains("control-flow-guard") {
        println!("cargo::error=this profile needs the settings in .cargo/privileged.toml");
    }
    let manifest = Path::new(&variable("CARGO_MANIFEST_DIR")).join(manifest);
    assert!(manifest.is_file(), "{} is missing", manifest.display());
    for option in [
        "/MANIFEST:EMBED".to_owned(),
        // The linker would add a level of its own. The file names it.
        "/MANIFESTUAC:NO".to_owned(),
        format!("/MANIFESTINPUT:{}", manifest.display()),
        format!("/DEPENDENTLOADFLAG:{SYSTEM32_ONLY:#x}"),
        // Anything that is wrong here must not be just a line in a log.
        "/WX".to_owned(),
    ] {
        println!("cargo::rustc-link-arg-bins={option}");
    }
}

/// What a manifest says about the rights of the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    AsInvoker,
    RequireAdministrator,
}

/// For a test of each program: panics if the file is not built as [`program`] wants it.
pub fn check(program: &str, level: Level) {
    let image = Image(std::fs::read(program).expect("the program has been built"));

    let wanted = match level {
        Level::AsInvoker => "asInvoker",
        Level::RequireAdministrator => "requireAdministrator",
    };
    let text = image.manifest();
    for word in [
        format!(r#"level="{wanted}""#),
        r#"uiAccess="false""#.to_owned(),
        "PerMonitorV2".to_owned(),
        "longPathAware".to_owned(),
        "{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}".to_owned(),
    ] {
        assert!(
            text.contains(&word),
            "{word} is not in the manifest: {text}"
        );
    }

    assert_eq!(image.dependent_load_flags(), SYSTEM32_ONLY);
    check_version(program);

    let system32 = Path::new(&std::env::var("SystemRoot").unwrap()).join("System32");
    let libraries = image.libraries();
    assert!(libraries.iter().any(|name| name == "kernel32.dll"));
    for name in libraries {
        assert!(
            name.starts_with("api-ms-win-") || system32.join(&name).is_file(),
            "{name} is not a part of Windows"
        );
        assert!(
            !name.starts_with("vcruntime") && !name.starts_with("msvcp"),
            "{name} is missing on a new PC, see .cargo/config.toml"
        );
    }
}

/// For a finished program, before it goes to a user: an error if a protection is missing in the file
/// itself. The settings of a build only say what was asked for. Without `release` the program need
/// not have Control Flow Guard, because only the profile `release-privileged` asks for it.
pub fn protected(program: &Path, release: bool) -> Result<(), String> {
    let name = program.display();
    let image = std::fs::read(program).map_err(|error| format!("{name}: {error}"))?;
    match Image(image).unprotected(release)[..] {
        [] => Ok(()),
        ref missing => Err(format!("{name} is without {}", missing.join(" and "))),
    }
}

/// For a test of each program: panics if the file does not carry the icon and the details of
/// [`version`].
pub fn check_version(program: &str) {
    let image = std::fs::read(program).expect("the program has been built");
    let strings = version::strings_in(&image);
    let value = |key: &str| {
        let found = strings.iter().find(|(name, _)| name == key);
        found.map(|(_, value)| value.clone()).unwrap_or_default()
    };
    assert_eq!(value("CompanyName"), COMPANY);
    assert!(["Tasklumen", TEST_PRODUCT].contains(&value("ProductName").as_str()));
    assert_eq!(value("ProductVersion"), env!("CARGO_PKG_VERSION"));
    assert_eq!(value("FileVersion"), env!("CARGO_PKG_VERSION"));
    assert!(value("FileDescription").starts_with("Tasklumen"));
    let file = Path::new(program).file_name().unwrap().to_string_lossy();
    assert!(value("OriginalFilename").eq_ignore_ascii_case(&file));
    assert!(version::has_icon(&image), "{file} has no icon");
}

/// The place in the headers of the bits that say what the program can do.
const CHARACTERISTICS: usize = 24 + 70;
/// `IMAGE_DLLCHARACTERISTICS_GUARD_CF`.
const GUARD_CF: u16 = 0x4000;
/// The place in the load configuration of the bits about Control Flow Guard.
const GUARD_FLAGS: usize = 0x90;
/// `IMAGE_GUARD_CF_INSTRUMENTED` and `IMAGE_GUARD_CF_FUNCTION_TABLE_PRESENT`: the program checks its
/// calls, and has the list of its functions.
const CHECKS_WITH_TABLE: usize = 0x100 | 0x400;

/// A 64-bit program file. Only for files that our own linker has written, so a wrong number may
/// panic.
struct Image(Vec<u8>);

impl Image {
    fn u16(&self, at: usize) -> u16 {
        u16::from_le_bytes(self.0[at..at + 2].try_into().unwrap())
    }

    fn u32(&self, at: usize) -> usize {
        u32::from_le_bytes(self.0[at..at + 4].try_into().unwrap()) as usize
    }

    fn headers(&self) -> usize {
        let headers = self.u32(0x3c);
        assert_eq!(&self.0[headers..headers + 4], b"PE\0\0");
        assert_eq!(self.u16(headers + 24), 0x20b, "not a 64-bit program");
        headers
    }

    /// The place in the file of an address in memory.
    fn offset(&self, address: usize) -> usize {
        let headers = self.headers();
        let sections = headers + 24 + usize::from(self.u16(headers + 20));
        (0..usize::from(self.u16(headers + 6)))
            .map(|index| sections + index * 40)
            .find_map(|section| {
                let start = self.u32(section + 12);
                let size = self.u32(section + 16);
                (start..start + size)
                    .contains(&address)
                    .then(|| address - start + self.u32(section + 20))
            })
            .expect("an address outside the file")
    }

    /// The place in the file of one of the tables that the headers name.
    fn table(&self, index: usize) -> usize {
        self.offset(self.u32(self.headers() + 24 + 112 + index * 8))
    }

    /// The place in the file of what Windows reads before it starts the program, if that is there
    /// and at least so long.
    fn load_config(&self, length: usize) -> Option<usize> {
        const LOAD_CONFIG: usize = 10;
        let is_there = self.u32(self.headers() + 24 + 112 + LOAD_CONFIG * 8) != 0;
        let place = is_there.then(|| self.table(LOAD_CONFIG))?;
        (self.u32(place) >= length).then_some(place)
    }

    fn dependent_load_flags(&self) -> u16 {
        self.load_config(80).map_or(0, |place| self.u16(place + 78))
    }

    /// Control Flow Guard: Windows ends the program when it calls a place where no function begins.
    fn has_flow_guard(&self) -> bool {
        let flags = self.load_config(0x94);
        let flags = flags.map_or(0, |place| self.u32(place + GUARD_FLAGS));
        self.u16(self.headers() + CHARACTERISTICS) & GUARD_CF != 0
            && flags & CHECKS_WITH_TABLE == CHECKS_WITH_TABLE
    }

    /// What a program that can run with administrator rights should have, and this one has not.
    fn unprotected(&self, release: bool) -> Vec<&'static str> {
        let mut missing = Vec::new();
        if self.dependent_load_flags() != SYSTEM32_ONLY {
            missing.push("the rule that libraries come from System32 only");
        }
        if release && !self.has_flow_guard() {
            missing.push("Control Flow Guard");
        }
        missing
    }

    fn libraries(&self) -> Vec<String> {
        const IMPORTS: usize = 1;
        (0..)
            .map(|index| self.u32(self.table(IMPORTS) + index * 20 + 12))
            .take_while(|name| *name != 0)
            .map(|name| {
                let text = self.0[self.offset(name)..].iter();
                text.take_while(|byte| **byte != 0)
                    .map(|byte| char::from(byte.to_ascii_lowercase()))
                    .collect()
            })
            .collect()
    }

    fn manifest(&self) -> String {
        let find = |word: &[u8]| self.0.windows(word.len()).position(|part| part == word);
        let start = find(b"<assembly").expect("no manifest");
        let end = find(b"</assembly>").expect("no end of the manifest");
        String::from_utf8(self.0[start..end].to_vec()).unwrap()
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn a_program_without_a_protection_is_refused() {
        let this = std::env::current_exe().unwrap();
        let without = |release| protected(&this, release).unwrap_err();
        assert!(without(true).ends_with("System32 only and Control Flow Guard"));
        assert!(without(false).ends_with("System32 only"));

        // The same program with everything, and then without one bit after the other.
        let mut image = Image(std::fs::read(&this).unwrap());
        let config = image.load_config(0x94).unwrap();
        let characteristics = image.headers() + CHARACTERISTICS;
        let bits = [
            (config + 78, SYSTEM32_ONLY),
            (characteristics, GUARD_CF),
            (config + GUARD_FLAGS, 0x100),
            (config + GUARD_FLAGS, 0x400),
        ];
        let mut set = |at: usize, bit: u16, on: bool| {
            let old = image.u16(at);
            let new = if on { old | bit } else { old & !bit };
            image.0[at..at + 2].copy_from_slice(&new.to_le_bytes());
            image.unprotected(true).len()
        };
        let all = bits.map(|(at, bit)| set(at, bit, true));
        assert_eq!(all.last(), Some(&0));
        for (at, bit) in bits {
            assert_eq!(set(at, bit, false), 1, "{bit:#x}");
            assert_eq!(set(at, bit, true), 0, "{bit:#x}");
        }
    }

    #[test]
    fn the_guard_of_windows_itself_is_seen() {
        let windows = std::env::var("SystemRoot").unwrap();
        let program = Path::new(&windows).join("System32").join("cmd.exe");
        assert!(Image(std::fs::read(program).unwrap()).has_flow_guard());
    }
}

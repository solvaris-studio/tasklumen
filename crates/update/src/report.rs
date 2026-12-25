//! What a report about a crash holds, and nothing else (`PRIVACY.md`, "Crash reports").
//!
//! No field has room for the name of a process, a file or a person. Each one is a number, a word of
//! a short list, or the path of a source file, which the compiler wrote into the program when it
//! was built. The text of a panic can hold anything, so nothing here takes it.
//!
//! The server in `worker/` checks the same rules again. `worker/test/reports.json` has the examples
//! that both of them are tested with.

use serde::Deserialize;
use std::fmt;

/// Where the reports go: the whole address, as `https://example.org/v1/crashes`. This is the only
/// place for it.
///
/// There is none yet. Until then Tasklumen writes nothing about a crash, asks nothing and sends
/// nothing, and Settings says so. `worker/README.md` says how the server gets its address.
pub const SERVER: Option<&str> = None;

/// The most bytes of a report.
pub const MAX_REPORT: usize = 512;

/// It changes when a field does.
const FORMAT: u32 = 1;

/// Its text ([`fmt::Display`]) is what lies on the disk, what the question shows and what is sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub program: Program,
    pub place: Place,
}

/// Which Tasklumen it was, and on which Windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Program {
    pub version: Version,
    pub arch: Arch,
    pub windows: Windows,
}

/// Where it happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// A line of the source, for a panic.
    Code { file: SourceFile, line: u32 },
    /// The distance from the start of a program file in memory, for every other crash.
    Module { module: Module, offset: u32 },
    /// In a file that is none of [`Module`]. The report does not say which one.
    Elsewhere,
}

impl Report {
    /// Reads the text of a report. Only the one spelling that [`fmt::Display`] writes counts, so
    /// what was read is also what will be sent, to the byte.
    pub fn parse(text: &str) -> Option<Self> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fields {
            format: u32,
            version: String,
            arch: String,
            windows: String,
            file: Option<String>,
            line: Option<u32>,
            module: Option<String>,
            offset: Option<u32>,
        }
        if text.len() > MAX_REPORT {
            return None;
        }
        let fields: Fields = serde_json::from_str(text).ok()?;
        let place = match (fields.file, fields.line, fields.module, fields.offset) {
            (Some(file), Some(line), None, None) => Place::Code {
                file: SourceFile::new(&file)?,
                line,
            },
            (None, None, Some(module), Some(offset)) => Place::Module {
                module: Module::of(&module)?,
                offset,
            },
            (None, None, Some(module), None) if module == ELSEWHERE => Place::Elsewhere,
            _ => return None,
        };
        let report = Self {
            program: Program {
                version: Version::parse(&fields.version)?,
                arch: Arch::of(&fields.arch)?,
                windows: Windows::parse(&fields.windows)?,
            },
            place,
        };
        (fields.format == FORMAT && report.to_string() == text).then_some(report)
    }
}

/// JSON in one line. No field has a character that JSON writes in another way. It needs no memory
/// from the heap, which can be damaged when a program has crashed.
impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_report(f, &self.program, &self.place)
    }
}

fn write_report(f: &mut fmt::Formatter<'_>, program: &Program, place: &Place) -> fmt::Result {
    let Program {
        version,
        arch,
        windows,
    } = program;
    let arch = arch.name();
    write!(
        f,
        r#"{{"format":{FORMAT},"version":"{version}","arch":"{arch}","windows":"{windows}","#
    )?;
    match place {
        Place::Code { file, line } => write!(f, r#""file":"{}","line":{line}}}"#, file.0),
        Place::Module { module, offset } => {
            write!(f, r#""module":"{}","offset":{offset}}}"#, module.name())
        }
        Place::Elsewhere => write!(f, r#""module":"{ELSEWHERE}"}}"#),
    }
}

/// A version of Tasklumen, as `0.2.0` or `0.2.0-beta.3`: only numbers and one of three words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Version {
    numbers: [u16; 3],
    stage: Option<(Stage, u16)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Alpha,
    Beta,
    Rc,
}

impl Stage {
    const ALL: [(Self, &str); 3] = [
        (Self::Alpha, "alpha"),
        (Self::Beta, "beta"),
        (Self::Rc, "rc"),
    ];
}

impl Version {
    /// The version of this program.
    pub fn this() -> Option<Self> {
        Self::parse(env!("CARGO_PKG_VERSION"))
    }

    fn parse(text: &str) -> Option<Self> {
        let (numbers, stage) = match text.split_once('-') {
            Some((numbers, stage)) => {
                let (word, number) = stage.split_once('.')?;
                (numbers, Some((word_of(&Stage::ALL, word)?, number)))
            }
            None => (text, None),
        };
        let mut numbers = numbers.split('.').map(number);
        let version = Self {
            numbers: [numbers.next()??, numbers.next()??, numbers.next()??],
            stage: match stage {
                Some((stage, text)) => Some((stage, number(text)?)),
                None => None,
            },
        };
        numbers.next().is_none().then_some(version)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [major, minor, patch] = self.numbers;
        write!(f, "{major}.{minor}.{patch}")?;
        match self.stage {
            Some((stage, number)) => write!(f, "-{}.{number}", name_of(&Stage::ALL, stage)),
            None => Ok(()),
        }
    }
}

/// The version of Windows, as `26100.4652`: the build and the monthly update.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Windows {
    pub build: u32,
    pub revision: u32,
}

impl Windows {
    fn parse(text: &str) -> Option<Self> {
        let (build, revision) = text.split_once('.')?;
        Some(Self {
            build: number(build)?,
            revision: number(revision)?,
        })
    }
}

impl fmt::Display for Windows {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.build, self.revision)
    }
}

/// What the program was built for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arch {
    X64,
    Arm64,
}

impl Arch {
    const ALL: [(Self, &str); 2] = [(Self::X64, "x64"), (Self::Arm64, "arm64")];

    /// `None`: Tasklumen is not published for such a PC.
    pub fn this() -> Option<Self> {
        match std::env::consts::ARCH {
            "x86_64" => Some(Self::X64),
            "aarch64" => Some(Self::Arm64),
            _ => None,
        }
    }

    fn of(name: &str) -> Option<Self> {
        word_of(&Self::ALL, name)
    }

    fn name(self) -> &'static str {
        name_of(&Self::ALL, self)
    }
}

/// What stands in the report for a file that is none of [`Module`].
const ELSEWHERE: &str = "other";

/// The files whose names a report may say: Tasklumen itself, and parts of Windows that every PC has.
/// Any other name would tell what somebody has installed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Module {
    Tasklumen,
    Combase,
    CoreMessaging,
    D3d11,
    D3d10Warp,
    DComp,
    DWrite,
    Dxgi,
    Gdi32Full,
    Kernel32,
    KernelBase,
    Ntdll,
    Ucrtbase,
    User32,
    UxTheme,
    Win32u,
    WinHttp,
}

impl Module {
    /// Each with its name, in lower case.
    pub const ALL: [(Self, &str); 17] = [
        (Self::Tasklumen, "tasklumen.exe"),
        (Self::Combase, "combase.dll"),
        (Self::CoreMessaging, "coremessaging.dll"),
        (Self::D3d11, "d3d11.dll"),
        (Self::D3d10Warp, "d3d10warp.dll"),
        (Self::DComp, "dcomp.dll"),
        (Self::DWrite, "dwrite.dll"),
        (Self::Dxgi, "dxgi.dll"),
        (Self::Gdi32Full, "gdi32full.dll"),
        (Self::Kernel32, "kernel32.dll"),
        (Self::KernelBase, "kernelbase.dll"),
        (Self::Ntdll, "ntdll.dll"),
        (Self::Ucrtbase, "ucrtbase.dll"),
        (Self::User32, "user32.dll"),
        (Self::UxTheme, "uxtheme.dll"),
        (Self::Win32u, "win32u.dll"),
        (Self::WinHttp, "winhttp.dll"),
    ];

    fn of(name: &str) -> Option<Self> {
        word_of(&Self::ALL, name)
    }

    pub fn name(self) -> &'static str {
        name_of(&Self::ALL, self)
    }
}

/// The path of a source file from the folder of its project, as `crates/ui/src/updates.rs`,
/// `library/core/src/option.rs` or `semver-1.0.28/src/lib.rs`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceFile(String);

/// The folders of the source of Tasklumen and of Rust.
const ROOTS: [&str; 5] = ["apps", "crates", "library", "tools", "vendor"];

/// The most characters of a path.
const LONGEST: usize = 160;

impl SourceFile {
    /// `place`: the file of a [`std::panic::Location`]. The compiler wrote it into the program, so
    /// it never says anything about the PC on which the program runs. The folder in which somebody
    /// built the program goes too. `None`: a file of an unknown project.
    pub fn of(place: &str) -> Option<Self> {
        let place = place.replace('\\', "/");
        let after_folder = |rest: &str| rest.split_once('/').map(|(_, path)| path.to_owned());
        let path = if let Some((_, rest)) = place.split_once("/registry/src/") {
            // The crate lies in a folder with the name of the registry.
            after_folder(rest)?
        } else if let Some(rest) = place.strip_prefix("/rustc/") {
            // The hash of the compiler.
            after_folder(rest)?
        } else if let Some((_, rest)) = place.split_once("/lib/rustlib/src/rust/") {
            rest.to_owned()
        } else {
            place
        };
        Self::new(&path)
    }

    fn new(path: &str) -> Option<Self> {
        let (root, _) = path.split_once('/')?;
        let known = ROOTS.contains(&root) || is_crate(root);
        let good = path.len() <= LONGEST && path.ends_with(".rs") && path.split('/').all(is_part);
        (known && good).then(|| Self(path.to_owned()))
    }
}

/// The name of a crate and its version, as `semver-1.0.28`.
fn is_crate(folder: &str) -> bool {
    folder.match_indices('-').any(|(at, _)| {
        let version = folder.get(at.saturating_add(1)..).unwrap_or_default();
        at > 0 && semver::Version::parse(version).is_ok()
    })
}

/// One folder or file of a path. It never begins with a dot, so no path leads upwards.
fn is_part(part: &str) -> bool {
    let known = |byte: u8| byte.is_ascii_alphanumeric() || b"_-.+".contains(&byte);
    !part.is_empty() && !part.starts_with('.') && part.bytes().all(known)
}

/// Digits only: without this, a sign before them would count too.
fn number<T: std::str::FromStr>(text: &str) -> Option<T> {
    let digits = text.bytes().all(|byte| byte.is_ascii_digit());
    text.parse().ok().filter(|_| digits)
}

fn word_of<T: Copy>(words: &[(T, &'static str)], name: &str) -> Option<T> {
    let known = words.iter().find(|(_, known)| *known == name);
    known.map(|(word, _)| *word)
}

/// Every word is in its list; the tests look at each of them.
fn name_of<T: Copy + PartialEq>(words: &[(T, &'static str)], word: T) -> &'static str {
    let known = words.iter().find(|(known, _)| *known == word);
    known.map_or(ELSEWHERE, |(_, name)| *name)
}

#[cfg(test)]
mod tests;

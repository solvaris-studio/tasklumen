//! Builds the demo for browsers: a folder of static files that a website can serve as they are.
//!
//! What is made, in a new folder (`web-demo` in the folder of cargo's results, `target` or
//! `CARGO_TARGET_DIR`, unless another is named):
//!
//! | File | What it is |
//! |---|---|
//! | `tasklumen-demo.js` | what a website loads: `canRun` and `start` |
//! | `frame.html`, `frame.css`, `frame.js` | the page in which the demo runs |
//! | `demo.js`, `demo_bg.wasm` | the demo, as wasm-bindgen writes it |
//! | `license-*.txt`, `third-party-licenses.html` | our licenses, those of the fonts and, unless quick, those of the crates |
//!
//! It needs the target `wasm32-unknown-unknown` and the tool `wasm-bindgen` in exactly the version
//! of the crate in `Cargo.lock`, because the two talk to each other in a format without promises.

use crate::package::{LICENSES, NOTICES, notices, results_folder, workspace};
use anyhow::{Context, Result, bail, ensure};
use clap::{Arg, ArgAction, ArgMatches, Command as Cli, value_parser};
use flate2::{Compression, write::GzEncoder};
use std::ffi::OsString;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::{fs, process::Command};

const TARGET: &str = "wasm32-unknown-unknown";
const PROGRAM: &str = "tasklumen-web-demo";
/// What is served as it is, from `apps/web-demo/web`.
const PAGE: [&str; 4] = ["tasklumen-demo.js", "frame.html", "frame.css", "frame.js"];
/// The licenses of the fonts inside, from `apps/web-demo/fonts`. Names in a package are lowercase.
const FONTS: [(&str, &str); 3] = [
    ("LICENSE-OpenSans.txt", "license-open-sans.txt"),
    ("LICENSE-NotoSansHebrew.txt", "license-noto-sans-hebrew.txt"),
    ("LICENSE-Hack.txt", "license-hack.txt"),
];

pub(crate) struct Options {
    quick: bool,
    out: Option<PathBuf>,
    tool: OsString,
}

pub(crate) fn command() -> Cli {
    Cli::new("web-demo")
        .about("Builds the demo for browsers into a folder of static files and says how large it is")
        .arg(
            Arg::new("quick")
                .long("quick")
                .action(ArgAction::SetTrue)
                .help("Built much faster, but larger and without the licenses of the crates. Never for a website"),
        )
        .arg(
            Arg::new("out")
                .long("out")
                .value_parser(value_parser!(PathBuf))
                .help("A folder that does not exist yet. Without it: web-demo in target or CARGO_TARGET_DIR"),
        )
        .arg(
            Arg::new("wasm-bindgen")
                .long("wasm-bindgen")
                .value_parser(value_parser!(OsString))
                .default_value("wasm-bindgen")
                .help("The tool wasm-bindgen, if it is not in PATH"),
        )
}

impl Options {
    pub(crate) fn from(matches: &ArgMatches) -> Self {
        Self {
            quick: matches.get_flag("quick"),
            out: matches.get_one::<PathBuf>("out").cloned(),
            tool: matches
                .get_one::<OsString>("wasm-bindgen")
                .cloned()
                .unwrap_or_else(|| "wasm-bindgen".into()),
        }
    }
}

pub(crate) fn run(options: &Options) -> Result<()> {
    let root = workspace()?;
    let results = results_folder(&root)?;
    let out = match &options.out {
        Some(out) => std::path::absolute(out)?,
        None => results.join("web-demo"),
    };
    ensure!(
        !out.exists(),
        "{} exists already. Nothing is written over an earlier result",
        out.display()
    );
    // Before the build, which takes minutes.
    let wanted = locked_version(&fs::read_to_string(root.join("Cargo.lock"))?)?;
    check_tool(&options.tool, &wanted)?;

    let profile = if options.quick { "quick" } else { "web-demo" };
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let status = Command::new(cargo)
        .current_dir(&root)
        .args(["build", "--locked", "--package", PROGRAM])
        .args(["--target", TARGET, "--profile", profile])
        .status()
        .context("start cargo")?;
    ensure!(
        status.success(),
        "cargo build: {status}. It needs `rustup target add {TARGET}`"
    );

    fs::create_dir_all(&out)?;
    let built = results.join(TARGET).join(profile);
    let status = Command::new(&options.tool)
        .args(["--target", "web", "--no-typescript", "--out-name", "demo"])
        .arg("--out-dir")
        .arg(&out)
        .arg(built.join(format!("{PROGRAM}.wasm")))
        .status()
        .context("start wasm-bindgen")?;
    ensure!(status.success(), "wasm-bindgen: {status}");

    let demo = root.join("apps").join("web-demo");
    let copy = |from: PathBuf, name: &str| {
        fs::copy(&from, out.join(name)).with_context(|| format!("copy {}", from.display()))
    };
    for name in PAGE {
        copy(demo.join("web").join(name), name)?;
    }
    for (from, name) in FONTS {
        copy(demo.join("fonts").join(from), name)?;
    }
    for (from, name) in LICENSES {
        copy(root.join(from), name)?;
    }
    if !options.quick {
        notices(&root, Some(&demo), &demo, &out.join(NOTICES))?;
    }
    report(&out)
}

/// The version of the crate wasm-bindgen in this `Cargo.lock`.
fn locked_version(lock: &str) -> Result<String> {
    #[derive(serde::Deserialize)]
    struct Lock {
        package: Vec<Package>,
    }
    #[derive(serde::Deserialize)]
    struct Package {
        name: String,
        version: String,
    }
    let lock: Lock = toml::from_str(lock).context("read Cargo.lock")?;
    let mut found = lock
        .package
        .into_iter()
        .filter(|package| package.name == "wasm-bindgen");
    match (found.next(), found.next()) {
        (Some(package), None) => Ok(package.version),
        _ => bail!("Cargo.lock names wasm-bindgen not exactly once"),
    }
}

fn check_tool(tool: &OsString, wanted: &str) -> Result<()> {
    let install = format!("cargo install wasm-bindgen-cli --version {wanted} --locked");
    let said = Command::new(tool)
        .arg("--version")
        .output()
        .with_context(|| format!("start wasm-bindgen. It is needed: {install}"))?;
    let said = String::from_utf8_lossy(&said.stdout);
    // "wasm-bindgen 0.2.130"
    let version = said.split_whitespace().nth(1).unwrap_or("unknown");
    ensure!(
        version == wanted,
        "wasm-bindgen is {version}, and Cargo.lock wants {wanted}: {install}"
    );
    Ok(())
}

/// Says how large each file is, and how much of it goes over the network.
fn report(out: &Path) -> Result<()> {
    let mut files = Vec::new();
    for entry in fs::read_dir(out)? {
        let entry = entry?;
        let bytes = fs::read(entry.path())?;
        let mut packed = GzEncoder::new(Vec::new(), Compression::best());
        packed.write_all(&bytes)?;
        let name = entry.file_name().to_string_lossy().into_owned();
        files.push((bytes.len(), packed.finish()?.len(), name));
    }
    files.sort_unstable_by(|a, b| b.cmp(a));
    println!("{:>12} {:>12}  file", "bytes", "with gzip");
    for (bytes, packed, name) in &files {
        println!("{bytes:>12} {packed:>12}  {name}");
    }
    // Nobody loads the licenses to see the demo.
    let loaded = files.iter().filter(|(.., name)| !name.contains("license"));
    let (bytes, packed) = loaded.fold((0, 0), |sum, file| (sum.0 + file.0, sum.1 + file.1));
    println!("{bytes:>12} {packed:>12}  what a visitor loads");
    eprintln!("made {}", out.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{locked_version, workspace};

    #[test]
    fn the_tool_has_the_version_of_the_lock_file() -> anyhow::Result<()> {
        let lock = "[[package]]\nname = \"wasm-bindgen\"\nversion = \"1.2.3\"\n\n\
                    [[package]]\nname = \"wasm-bindgen-shared\"\nversion = \"9.9.9\"\n";
        assert_eq!(locked_version(lock)?, "1.2.3");
        assert!(locked_version(&lock.repeat(2)).is_err());
        assert!(locked_version("package = []").is_err());
        let ours = std::fs::read_to_string(workspace()?.join("Cargo.lock"))?;
        assert!(locked_version(&ours)?.starts_with("0.2."));
        Ok(())
    }
}

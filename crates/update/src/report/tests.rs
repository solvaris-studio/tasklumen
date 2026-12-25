use super::*;
use proptest::prelude::*;

/// The examples of the server too.
#[derive(Deserialize)]
struct Examples {
    modules: Vec<String>,
    accepted: Vec<String>,
    refused: Vec<String>,
}

fn examples() -> Examples {
    serde_json::from_str(include_str!("../../../../worker/test/reports.json")).unwrap()
}

fn program() -> Program {
    Program {
        version: Version::this().unwrap(),
        arch: Arch::X64,
        windows: Windows {
            build: 26100,
            revision: 4652,
        },
    }
}

#[test]
fn a_good_report_is_read_and_written_again_to_the_byte() {
    for text in examples().accepted {
        let report = Report::parse(&text).unwrap_or_else(|| panic!("{text}"));
        assert_eq!(report.to_string(), text);
    }
}

#[test]
fn everything_else_is_refused() {
    for text in examples().refused {
        assert_eq!(Report::parse(&text), None, "{text}");
    }
    let good = examples().accepted.remove(0);
    let long = good.replace("26100.4652", &"1".repeat(MAX_REPORT));
    assert_eq!(Report::parse(&long), None);
}

/// Otherwise the server would refuse a crash in a part of Windows that the app may name.
#[test]
fn the_app_and_the_server_know_the_same_files_of_windows() {
    let names: Vec<_> = Module::ALL.iter().map(|(_, name)| *name).collect();
    assert_eq!(names, examples().modules);
    for (module, name) in Module::ALL {
        assert_eq!(module.name(), name);
        assert_eq!(Module::of(name), Some(module));
    }
    assert_eq!(Module::of(ELSEWHERE), None);
}

#[test]
fn this_version_can_be_reported() {
    assert_eq!(program().version.to_string(), env!("CARGO_PKG_VERSION"));
    assert!(Arch::this().is_some());
}

/// The address is only good if a report can go there: over HTTPS, and to a page of the server.
#[test]
fn the_address_of_the_server_is_one_of_https() {
    if let Some(server) = SERVER {
        let rest = server.strip_prefix("https://").unwrap();
        assert!(
            rest.split_once('/')
                .is_some_and(|(host, _)| !host.is_empty())
        );
    }
}

/// What the compiler writes for our code, for a crate and for Rust, on Windows and on Linux.
#[test]
fn a_place_in_the_code_loses_the_folder_of_the_build() {
    for (place, file) in [
        (r"crates\ui\src\now.rs", "crates/ui/src/now.rs"),
        ("crates/ui/src/now.rs", "crates/ui/src/now.rs"),
        (
            r"D:\Home\Somebody\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\semver-1.0.28\src\lib.rs",
            "semver-1.0.28/src/lib.rs",
        ),
        (
            "/home/somebody/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/a-b-0.2.0/c.rs",
            "a-b-0.2.0/c.rs",
        ),
        (
            "/rustc/f8297e351a40c1439a467bbbb6879088047f50b3/library/core/src/option.rs",
            "library/core/src/option.rs",
        ),
        (
            r"/rustc/f8297e351a40c1439a467bbbb6879088047f50b3\library\core\src\option.rs",
            "library/core/src/option.rs",
        ),
        (
            r"D:\Home\Somebody\.rustup\toolchains\stable\lib\rustlib\src\rust\library\std\src\fs.rs",
            "library/std/src/fs.rs",
        ),
    ] {
        assert_eq!(SourceFile::of(place).unwrap().0, file, "{place}");
    }
    let here = std::panic::Location::caller().file();
    assert_eq!(
        SourceFile::of(here).unwrap().0,
        "crates/update/src/report/tests.rs"
    );
}

#[test]
fn a_place_outside_the_known_projects_is_no_place() {
    for place in [
        "",
        "now.rs",
        r"D:\Home\Somebody\project\src\now.rs",
        "/home/somebody/project/src/now.rs",
        r"\\server\share\crates\ui\src\now.rs",
        r"D:\Home\Somebody\.cargo\registry\src\now.rs",
        "/rustc/now.rs",
        "crates/ui/src/somebody's file.rs",
    ] {
        assert_eq!(SourceFile::of(place), None, "{place}");
    }
}

/// Every character that a report can have. None of them starts a path of Windows, separates the
/// words of a name or belongs to an e-mail address.
fn is_harmless(report: &str) -> bool {
    let fields = report.replace("\":\"", "").replace("\":", "");
    !fields.contains([':', '\\', ' ', '@', '%', '~']) && report.is_ascii()
}

proptest! {
    /// Whatever is at the place of the file: a report has no room for more than a path of source.
    #[test]
    fn no_text_gets_into_a_report(place in ".{0,300}", line: u32) {
        if let Some(file) = SourceFile::of(&place) {
            let report = Report { program: program(), place: Place::Code { file, line } };
            let text = report.to_string();
            prop_assert!(is_harmless(&text), "{}", text);
            prop_assert!(text.len() <= MAX_REPORT);
            prop_assert_eq!(Report::parse(&text), Some(report));
        }
    }

    /// The same with places that look like real ones, in the folder of a person.
    #[test]
    fn the_folder_of_a_person_never_gets_into_a_report(
        person in "[A-Z][a-z]{3,9}( [A-Z][a-z]{3,9})?",
        before in prop::sample::select(vec!["", r"\.cargo\registry\src\index-1", r"\lib\rustlib\src\rust"]),
        path in prop::sample::select(vec![r"crates\ui\src\now.rs", r"semver-1.0.28\src\lib.rs", r"library\std\src\fs.rs"]),
    ) {
        let place = format!(r"D:\Home\{person}{before}\{path}");
        if let Some(file) = SourceFile::of(&place) {
            prop_assert!(!file.0.contains(&person), "{}", file.0);
        } else {
            prop_assert_eq!(before, "");
        }
    }

    /// Whatever somebody wrote into the file on the disk: only a report comes out of it.
    #[test]
    fn a_damaged_report_is_no_report(at in 0_usize..100, with in any::<char>()) {
        let good = examples().accepted.remove(0);
        let mut damaged: Vec<char> = good.chars().collect();
        damaged[at] = with;
        let damaged: String = damaged.into_iter().collect();
        if let Some(report) = Report::parse(&damaged) {
            prop_assert_eq!(report.to_string(), damaged.clone());
            prop_assert!(is_harmless(&damaged), "{}", damaged);
        }
    }
}

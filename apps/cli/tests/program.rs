//! The program file carries the product, the version and the company (contracts C55).

#[cfg(windows)]
#[test]
fn the_program_says_what_it_is() {
    tasklumen_build::check_version(env!("CARGO_BIN_EXE_tl"));
}

/// Reviewers of a package manager start every program like this, and list each other exit code.
#[cfg(windows)]
#[test]
fn without_a_word_it_shows_its_commands_and_ends_with_0() {
    let program = env!("CARGO_BIN_EXE_tl");
    let output = std::process::Command::new(program).output().unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    let help = String::from_utf8(output.stdout).unwrap();
    for command in ["why", "history", "ps", "record", "doctor", "mcp"] {
        assert!(help.contains(&format!("\n  {command} ")), "{command}");
    }
    // A word that nobody knows is still an error.
    let output = std::process::Command::new(program)
        .arg("wy")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
}

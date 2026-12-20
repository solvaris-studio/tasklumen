//! What can be typed after `tl`.

use crate::why;
use clap::{Arg, ArgAction, Command};
use std::process::ExitCode;

pub(crate) fn run() -> ExitCode {
    let found = all().get_matches();
    let result = match found.subcommand() {
        Some(("why", found)) => why::run(&why::Options {
            json: found.get_flag("json"),
            details: found.get_flag("details"),
        }),
        // Without a command, the help has been shown and the program has ended.
        _ => return ExitCode::FAILURE,
    };
    result.unwrap_or_else(|error| {
        eprintln!("{error:#}");
        ExitCode::FAILURE
    })
}

fn all() -> Command {
    Command::new("tl")
        .about("The command line of Tasklumen, a task manager for Windows")
        .version(env!("CARGO_PKG_VERSION"))
        .subcommand_required(true)
        .arg_required_else_help(true)
        .disable_help_subcommand(true)
        .subcommand(
            Command::new("why")
                .about("Says what is slowing this PC down")
                .long_about(
                    "Says what is slowing this PC down.\n\n\
                     While Tasklumen is running, also as an icon in the tray, the answer is the one \
                     that its window shows. Otherwise this command measures by itself, which takes \
                     10 to 20 seconds. It changes nothing and writes no files.",
                )
                .arg(flag("json", "Print the answer as JSON, for scripts"))
                .arg(flag("details", "Also print what was measured").conflicts_with("json")),
        )
}

fn flag(name: &'static str, help: &'static str) -> Arg {
    Arg::new(name)
        .long(name)
        .help(help)
        .action(ArgAction::SetTrue)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_commands_are_well_formed() {
        all().debug_assert();
    }

    #[test]
    fn only_what_exists_is_understood() {
        let understood = |line: &str| {
            let words = line.split(' ');
            all().try_get_matches_from(words).is_ok()
        };
        for line in ["tl why", "tl why --json", "tl why --details"] {
            assert!(understood(line), "{line}");
        }
        for line in ["tl", "tl wy", "tl why now", "tl why --json --details"] {
            assert!(!understood(line), "{line}");
        }
    }
}

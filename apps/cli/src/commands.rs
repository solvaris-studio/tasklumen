//! What can be typed after `tl`.

use crate::{
    history::{self, Last},
    why,
};
use clap::{Arg, ArgAction, ArgMatches, Command, builder::PossibleValuesParser};
use std::process::ExitCode;
use tasklumen_core::history::Metric;

pub(crate) fn run() -> ExitCode {
    let found = all().get_matches();
    let result = match found.subcommand() {
        Some(("why", found)) => why::run(&why::Options {
            json: found.get_flag("json"),
            details: found.get_flag("details"),
        }),
        Some(("history", found)) => {
            let Some(last) = word(found, "last").and_then(Last::from_name) else {
                return ExitCode::FAILURE;
            };
            history::run(&history::Options {
                last,
                metric: word(found, "metric").and_then(Metric::from_name),
                json: found.get_flag("json"),
            })
        }
        // Without a command, the help has been shown and the program has ended.
        _ => return ExitCode::FAILURE,
    };
    result.unwrap_or_else(|error| {
        eprintln!("{error:#}");
        ExitCode::FAILURE
    })
}

fn word<'a>(found: &'a ArgMatches, name: &str) -> Option<&'a str> {
    found.get_one::<String>(name).map(String::as_str)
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
        .subcommand(
            Command::new("history")
                .about("Shows what slowed this PC down before, and what was measured")
                .long_about(
                    "Shows what slowed this PC down before, and which apps used the most. With \
                     --metric it shows one reading over time instead.\n\n\
                     It reads the history that Tasklumen keeps on this PC, for at most 30 days. It \
                     changes nothing and sends nothing.",
                )
                .arg(
                    Arg::new("last")
                        .long("last")
                        .value_name("TIME")
                        .help("How far back")
                        .value_parser(PossibleValuesParser::new(Last::ALL.map(|last| last.name)))
                        .default_value("24h"),
                )
                .arg(
                    Arg::new("metric")
                        .long("metric")
                        .value_name("NAME")
                        .help("One reading over time")
                        .value_parser(PossibleValuesParser::new(
                            Metric::ALL.iter().map(|metric| metric.name()),
                        )),
                )
                .arg(flag("json", "Print the answer as JSON, for scripts")),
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
        for line in [
            "tl why",
            "tl why --json",
            "tl why --details",
            "tl history",
            "tl history --last 7d --json",
            "tl history --metric cpu --last 1h",
        ] {
            assert!(understood(line), "{line}");
        }
        for line in [
            "tl",
            "tl wy",
            "tl why now",
            "tl why --json --details",
            "tl history --last 2h",
            "tl history --metric speed",
        ] {
            assert!(!understood(line), "{line}");
        }
    }
}

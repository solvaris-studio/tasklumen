//! What can be typed after `tl`.

use crate::{
    doctor,
    history::{self, Last},
    mcp,
    ps::{self, Use},
    record, why,
};
use clap::{Arg, ArgAction, ArgMatches, Command, builder::PossibleValuesParser, value_parser};
use std::{path::PathBuf, process::ExitCode, time::Duration};
use tasklumen_core::history::Metric;

pub(crate) fn run() -> ExitCode {
    // Who starts it like this wants to know what it is, and that is not an error.
    if std::env::args_os().len() < 2 {
        return match all().print_help() {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        };
    }
    let found = all().get_matches();
    let result = match found.subcommand() {
        Some(("why", found)) => why::run(&why::Options {
            json: found.get_flag("json"),
            details: found.get_flag("details"),
            from: found.get_one::<PathBuf>("from").cloned(),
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
        Some(("ps", found)) => {
            let Some(sort) = word(found, "sort").and_then(Use::from_name) else {
                return ExitCode::FAILURE;
            };
            let top = found.get_one::<u16>("top").map(|top| usize::from(*top));
            let tree = found.get_flag("tree");
            ps::run(&ps::Options {
                sort,
                top: top.filter(|_| !found.get_flag("all") && !tree),
                processes: found.get_flag("processes") || tree,
                tree,
                json: found.get_flag("json"),
            })
        }
        Some(("record", found)) => {
            let Some(seconds) = found.get_one::<u16>("seconds") else {
                return ExitCode::FAILURE;
            };
            record::run(&record::Options {
                length: Duration::from_secs((*seconds).into()),
            })
        }
        Some(("doctor", found)) => doctor::run(&doctor::Options {
            json: found.get_flag("json"),
        }),
        Some(("mcp", _)) => mcp::run(),
        // Clap has refused a line without a command.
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
                .arg(flag("details", "Also print what was measured").conflicts_with("json"))
                .arg(
                    Arg::new("from")
                        .long("from")
                        .value_name("FILE")
                        .help("Play a recording of \"tl record\" instead, and say what changes")
                        .value_parser(value_parser!(PathBuf))
                        .conflicts_with("details"),
                ),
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
        .subcommand(
            Command::new("ps")
                .about("Lists the apps that use the most now")
                .long_about(
                    "Lists the apps that use the most now, each with all its processes, or with \
                     --processes each process and its PID. With --tree each process stands below \
                     the one that started it.\n\n\
                     It measures for 2 to 3 seconds. It changes nothing and sends nothing.",
                )
                .arg(
                    Arg::new("sort")
                        .long("sort")
                        .value_name("NAME")
                        .help("What the order goes by")
                        .value_parser(PossibleValuesParser::new(Use::ALL.map(Use::name)))
                        .default_value("cpu"),
                )
                .arg(
                    Arg::new("top")
                        .long("top")
                        .value_name("NUMBER")
                        .help("At most so many lines")
                        .value_parser(value_parser!(u16).range(1..))
                        .default_value("15"),
                )
                .arg(flag("all", "All of them").conflicts_with("top"))
                .arg(flag("processes", "Each process instead of the apps"))
                .arg(
                    flag("tree", "Each process below the one that started it, all of them")
                        .conflicts_with("top"),
                )
                .arg(flag("json", "Print the answer as JSON, for scripts")),
        )
        .subcommand(
            Command::new("record")
                .about("Records what is measured for two minutes, without names")
                .long_about(
                    "Records everything that the answer of \"tl why\" depends on, as text for a \
                     file: tl record > recording.jsonl\n\n\
                     Apps are called App-A, App-B and so on; only the parts of Windows and \
                     Tasklumen itself keep their names. Titles, paths, command lines, users and \
                     addresses are left out. It changes nothing and sends nothing: what happens \
                     to the file is up to you.",
                )
                .arg(
                    Arg::new("seconds")
                        .long("seconds")
                        .value_name("NUMBER")
                        .help("How long, up to 300")
                        .value_parser(value_parser!(u16).range(1..=300))
                        .default_value("120"),
                ),
        )
        .subcommand(
            Command::new("doctor")
                .about("Says what Tasklumen can read on this PC, for a report about a problem")
                .long_about(
                    "Says what Tasklumen can read on this PC, and what not and why.\n\n\
                     The answer names the version of Windows, the processor and the graphics card, \
                     but no app, no file and no user, so it can go into a public report. It \
                     measures for up to 10 seconds. It changes nothing and sends nothing.",
                )
                .arg(flag("json", "Print the answer as JSON, for scripts")),
        )
        .subcommand(
            Command::new("mcp")
                .about("Answers an AI assistant on this PC, if you allow it in Settings")
                .long_about(
                    "Answers an AI assistant on this PC, as a local server of the Model Context \
                     Protocol. The assistant starts this command itself.\n\n\
                     It answers only after you allow it in Tasklumen, under Settings, AI \
                     assistants. Then the assistant can read what \"tl why\" and \"tl ps\" say, \
                     with the names of your apps, and with a second switch the history. It \
                     changes nothing and opens no network connection. What the assistant does with the \
                     answers is up to the assistant: most send them to their maker.",
                ),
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
            "tl why --from recording.jsonl",
            "tl why --from recording.jsonl --json",
            "tl history",
            "tl history --last 7d --json",
            "tl history --metric cpu --last 1h",
            "tl ps",
            "tl ps --all --json",
            "tl ps --processes --sort memory --top 5",
            "tl ps --tree",
            "tl ps --tree --sort memory --json",
            "tl record",
            "tl record --seconds 300",
            "tl doctor",
            "tl doctor --json",
            "tl mcp",
        ] {
            assert!(understood(line), "{line}");
        }
        for line in [
            "tl",
            "tl wy",
            "tl why now",
            "tl why --json --details",
            "tl why --from",
            "tl why --from recording.jsonl --details",
            "tl history --last 2h",
            "tl history --metric speed",
            "tl ps --sort name",
            "tl ps --top 0",
            "tl ps --top 5 --all",
            "tl ps --top 5 --tree",
            "tl record --seconds 0",
            "tl record --seconds 301",
            "tl doctor now",
            "tl mcp --json",
        ] {
            assert!(!understood(line), "{line}");
        }
    }
}

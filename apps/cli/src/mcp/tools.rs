//! The tools of the server: what an assistant can ask. Each is a command of `tl`, and its answer has
//! the fields of `--json`. Only long names are cut, as in the tables for people: a name is chosen by
//! whoever made the program, and an assistant reads every word of it.

use super::{allowed::Allowed, protocol::Answer};
use crate::{
    history::{self, Last},
    ps::{self, Use},
    why,
};
use serde_json::{Map, Value, json};
use tasklumen_core::history::Metric;

const WHY: &str = "why_is_it_slow";
const APPS: &str = "list_apps";
const PAST: &str = "look_back";

/// As many lines as `tl ps` prints, and at most.
const TOP: u64 = 15;
const MOST: u64 = 100;

const NOT_ALLOWED: &str = "Tasklumen does not answer AI assistants until the user allows it: in \
    Tasklumen, under Settings, AI assistants. Please tell the user. Only they can decide this.";
const NO_HISTORY: &str = "The user has not allowed AI assistants to read the history. It has a \
    switch of its own in Tasklumen, under Settings, AI assistants. The other tools work without it.";

/// In an order that stays the same, so that a program can keep the list.
pub(super) fn all() -> Value {
    let only_reads = |title: &str| json!({ "title": title, "readOnlyHint": true, "idempotentHint": true, "openWorldHint": false });
    let metrics: Vec<&str> = Metric::ALL.iter().map(|metric| metric.name()).collect();
    json!([
        {
            "name": WHY,
            "title": "What slows this PC down",
            "description": "Says what slows this PC down now and which app causes it, how sure that \
                is, and what was measured; or that everything is normal. \"said\" has the words that \
                the user sees in Tasklumen. Takes up to 20 seconds if Tasklumen is not running.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false },
            "annotations": only_reads("What slows this PC down"),
        },
        {
            "name": APPS,
            "title": "What the apps use now",
            "description": "Lists the apps that use the most now, each with all its processes, or \
                each process. Processor and graphics are shares of the whole PC from 0 to 1, memory \
                is in bytes, disk and network in bytes per second. null means that it could not be \
                read, not zero. Takes 2 to 5 seconds.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "sort": {
                        "type": "string",
                        "enum": Use::ALL.map(Use::name),
                        "default": Use::Processor.name(),
                        "description": "What the order goes by",
                    },
                    "top": {
                        "type": "integer",
                        "minimum": 1,
                        "maximum": MOST,
                        "default": TOP,
                        "description": "At most so many",
                    },
                    "processes": {
                        "type": "boolean",
                        "default": false,
                        "description": "Each process with the PID of the one that started it, \
                            instead of the apps",
                    },
                },
                "additionalProperties": false,
            },
            "annotations": only_reads("What the apps use now"),
        },
        {
            "name": PAST,
            "title": "What slowed this PC down before",
            "description": "Says what slowed this PC down before, when and for how long, and which \
                apps used the most; or, with \"metric\", how one reading went over time. Times are in \
                seconds since 1970, UTC. Gaps are times in which nothing was recorded.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "last": {
                        "type": "string",
                        "enum": Last::ALL.map(|last| last.name),
                        "default": "24h",
                        "description": "How far back",
                    },
                    "metric": {
                        "type": "string",
                        "enum": metrics,
                        "description": "One reading over time, instead of what was found",
                    },
                },
                "additionalProperties": false,
            },
            "annotations": only_reads("What slowed this PC down before"),
        },
    ])
}

/// Answers on this PC, as far as the user allows it.
pub(super) fn call(name: &str, arguments: &Map<String, Value>) -> Option<Answer> {
    let question = Question::read(name, arguments)?;
    Some(question.and_then(|question| question.answer(Allowed::read())))
}

/// What an assistant wants to know.
#[derive(Debug, PartialEq)]
pub(super) enum Question {
    Why,
    Apps(ps::Options),
    Past { last: Last, metric: Option<Metric> },
}

impl Question {
    /// `None`: there is no such tool. An error says what is wrong with the arguments.
    pub(super) fn read(name: &str, arguments: &Map<String, Value>) -> Option<Result<Self, String>> {
        match name {
            WHY => Some(known(arguments, &[]).map(|()| Self::Why)),
            APPS => Some(Self::apps(arguments)),
            PAST => Some(Self::past(arguments)),
            _ => None,
        }
    }

    fn apps(arguments: &Map<String, Value>) -> Result<Self, String> {
        known(arguments, &["sort", "top", "processes"])?;
        let sort = choice(arguments, "sort", Use::from_name, || {
            Use::ALL.map(Use::name).join(", ")
        });
        let top = match arguments.get("top") {
            None => TOP,
            Some(top) => top
                .as_u64()
                .filter(|top| (1..=MOST).contains(top))
                .ok_or_else(|| format!("\"top\" is a whole number from 1 to {MOST}"))?,
        };
        let processes = match arguments.get("processes") {
            None => false,
            Some(processes) => processes
                .as_bool()
                .ok_or("\"processes\" is true or false")?,
        };
        Ok(Self::Apps(ps::Options {
            sort: sort?.unwrap_or(Use::Processor),
            top: usize::try_from(top).ok(),
            processes,
            tree: false,
            json: true,
        }))
    }

    fn past(arguments: &Map<String, Value>) -> Result<Self, String> {
        known(arguments, &["last", "metric"])?;
        let last = choice(arguments, "last", Last::from_name, || {
            Last::ALL.map(|last| last.name).join(", ")
        });
        let metric = choice(arguments, "metric", Metric::from_name, || {
            let names: Vec<&str> = Metric::ALL.iter().map(|metric| metric.name()).collect();
            names.join(", ")
        });
        Ok(Self::Past {
            last: last?.unwrap_or(Last::DAY),
            metric: metric?,
        })
    }

    pub(super) fn answer(&self, allowed: Allowed) -> Answer {
        if !allowed.now {
            return Err(NOT_ALLOWED.into());
        }
        let json = match self {
            Self::Why => why::answer(),
            Self::Apps(options) => ps::answer(options),
            Self::Past { .. } if !allowed.history => return Err(NO_HISTORY.into()),
            Self::Past { last, metric } => history::answer(*last, *metric),
        };
        json.and_then(|json| Ok(serde_json::from_str(&json)?))
            .map_err(|error| format!("{error:#}"))
    }
}

/// An argument that nobody knows is a mistake of the assistant. It learns so, instead of taking
/// the answer for one to its question.
fn known(arguments: &Map<String, Value>, names: &[&str]) -> Result<(), String> {
    match arguments
        .keys()
        .find(|name| !names.contains(&name.as_str()))
    {
        Some(name) => Err(format!("There is no argument \"{name}\" here")),
        None => Ok(()),
    }
}

fn choice<T>(
    arguments: &Map<String, Value>,
    name: &str,
    from_name: impl FnOnce(&str) -> Option<T>,
    names: impl FnOnce() -> String,
) -> Result<Option<T>, String> {
    let Some(value) = arguments.get(name) else {
        return Ok(None);
    };
    let found = value.as_str().and_then(from_name);
    found
        .map(Some)
        .ok_or_else(|| format!("\"{name}\" is one of: {}", names()))
}

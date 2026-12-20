use super::{allowed::Allowed, next_line, protocol::*, tools::*};
use crate::{
    history::Last,
    ps::{self, Use},
};
use serde_json::{Map, Value, json};
use std::io::Cursor;
use tasklumen_core::history::Metric;

/// Knows one tool, which gives back its arguments, or says no.
fn echo(name: &str, arguments: &Map<String, Value>) -> Option<Answer> {
    (name == "echo").then(|| match arguments.get("no") {
        Some(why) => Err(why.as_str().unwrap_or_default().to_owned()),
        None => Ok(arguments.clone().into()),
    })
}

fn today(method: &str, mut params: Value) -> Value {
    params["_meta"] = json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": {},
    });
    json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params })
}

fn older(method: &str, params: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": "a", "method": method, "params": params })
}

fn code(answer: Option<Value>) -> i64 {
    answer.unwrap()["error"]["code"].as_i64().unwrap()
}

#[test]
fn a_question_of_today_stands_for_itself() {
    let mut server = Server::new(echo);
    let found = server.answer(Some(&today("server/discover", json!({}))));
    let found = found.unwrap();
    assert_eq!(
        (&found["jsonrpc"], &found["id"]),
        (&json!("2.0"), &json!(1))
    );
    let result = &found["result"];
    assert_eq!(result["supportedVersions"], json!(["2026-07-28"]));
    assert_eq!(result["capabilities"], json!({ "tools": {} }));
    for result in [
        result,
        &server
            .answer(Some(&today("tools/list", json!({}))))
            .unwrap()["result"],
    ] {
        assert_eq!(result["resultType"], "complete");
        assert_eq!(result["cacheScope"], "public");
        assert!(result["ttlMs"].as_u64().unwrap() > 0);
        let server = &result["_meta"]["io.modelcontextprotocol/serverInfo"];
        assert_eq!(server["version"], env!("CARGO_PKG_VERSION"));
    }

    let mut other = today("tools/list", json!({}));
    other["params"]["_meta"]["io.modelcontextprotocol/protocolVersion"] = "2031-01-01".into();
    let answer = server.answer(Some(&other)).unwrap();
    assert_eq!(answer["error"]["code"], -32_022);
    assert_eq!(
        answer["error"]["data"],
        json!({ "supported": ["2026-07-28"], "requested": "2031-01-01" })
    );
    let mut silent = today("tools/list", json!({}));
    silent["params"]["_meta"]
        .as_object_mut()
        .unwrap()
        .remove("io.modelcontextprotocol/clientCapabilities");
    assert_eq!(code(server.answer(Some(&silent))), -32_602);
    // These went with the version of today.
    for method in ["ping", "initialize", "resources/list"] {
        assert_eq!(
            code(server.answer(Some(&today(method, json!({}))))),
            -32_601
        );
    }
}

#[test]
fn an_older_program_says_initialize_first() {
    let mut server = Server::new(echo);
    assert_eq!(
        code(server.answer(Some(&older("tools/list", json!({}))))),
        -32_602
    );
    for (asked, said) in [
        ("2025-06-18", "2025-06-18"),
        ("2024-11-05", "2024-11-05"),
        ("2025-11-25", "2025-11-25"),
        ("1999-01-01", "2025-11-25"),
    ] {
        let hello = older("initialize", json!({ "protocolVersion": asked }));
        let answer = server.answer(Some(&hello)).unwrap();
        assert_eq!(answer["id"], "a");
        assert_eq!(answer["result"]["protocolVersion"], said);
        assert_eq!(answer["result"]["serverInfo"]["name"], "tasklumen");
    }
    let ready = json!({ "jsonrpc": "2.0", "method": "notifications/initialized" });
    assert_eq!(server.answer(Some(&ready)), None);
    let answer = server.answer(Some(&older("ping", Value::Null))).unwrap();
    assert_eq!(answer["result"], json!({}));
    let list = server.answer(Some(&older("tools/list", Value::Null)));
    let list = list.unwrap();
    assert_eq!(list["result"], json!({ "tools": all() }));
    assert_eq!(
        code(server.answer(Some(&older("server/discover", json!({}))))),
        -32_601
    );
    // A program of today may ask the same server.
    let answer = server
        .answer(Some(&today("tools/list", json!({}))))
        .unwrap();
    assert_eq!(answer["result"]["resultType"], "complete");
}

#[test]
fn what_is_no_question_gets_an_error_or_nothing() {
    let mut server = Server::new(echo);
    let answer = server.answer(None).unwrap();
    assert_eq!(answer["error"]["code"], -32_700);
    assert!(answer.get("id").is_none());
    for message in [
        json!([]),
        json!(5),
        json!({}),
        json!({ "id": 5 }),
        json!({ "id": null, "method": "ping" }),
        json!({ "id": {}, "method": "ping" }),
    ] {
        assert_eq!(code(server.answer(Some(&message))), -32_600, "{message}");
    }
    let notification = json!({ "jsonrpc": "2.0", "method": "notifications/whatever" });
    assert_eq!(server.answer(Some(&notification)), None);
    let cancel = json!({ "method": "notifications/cancelled", "params": { "requestId": 7 } });
    assert_eq!(given_up(&cancel), Some(&json!(7)));
    assert_eq!(given_up(&notification), None);
}

#[test]
fn a_tool_answers_or_says_why_not() {
    let mut server = Server::new(echo);
    let mut call = |params: Value| server.answer(Some(&today("tools/call", params))).unwrap();
    let answer = call(json!({ "name": "echo", "arguments": { "x": [1, "ü"] } }));
    let result = &answer["result"];
    assert_eq!(result["structuredContent"], json!({ "x": [1, "ü"] }));
    assert_eq!(result["content"][0]["text"], r#"{"x":[1,"ü"]}"#);
    assert_eq!(result["isError"], false);
    assert_eq!(result["resultType"], "complete");
    assert_eq!(
        call(json!({ "name": "echo" }))["result"]["structuredContent"],
        json!({})
    );

    let answer = call(json!({ "name": "echo", "arguments": { "no": "Not now" } }));
    let result = &answer["result"];
    assert_eq!(
        (&result["isError"], &result["content"][0]["text"]),
        (&json!(true), &json!("Not now"))
    );
    assert!(result.get("structuredContent").is_none());

    for params in [
        json!({}),
        json!({ "name": "other" }),
        json!({ "name": "echo", "arguments": 5 }),
    ] {
        assert_eq!(call(params)["error"]["code"], -32_602);
    }
}

#[test]
fn nothing_is_allowed_until_a_switch_is_on() {
    let none = Allowed::default();
    assert!(!none.now && !none.history);
    for text in [
        "",
        "{",
        "[]",
        "{}",
        r#"{ "assistants": true }"#,
        r#"{ "assistants": {} }"#,
        r#"{ "assistants": { "now": false, "history": true } }"#,
        r#"{ "assistants": { "now": "true", "history": 1 } }"#,
    ] {
        assert_eq!(Allowed::from_settings(text), none, "{text}");
    }
    let now = Allowed::from_settings(r#"{ "assistants": { "now": true } }"#);
    assert!(now.now && !now.history);
    let both = Allowed::from_settings(r#"{ "assistants": { "now": true, "history": true } }"#);
    assert!(both.now && both.history);

    let past = Question::Past {
        last: Last::DAY,
        metric: None,
    };
    for question in [&Question::Why, &past] {
        let why = question.answer(none).unwrap_err();
        assert!(why.contains("Settings, AI assistants"), "{why}");
    }
    let why = past.answer(now).unwrap_err();
    assert!(
        why.contains("has not allowed AI assistants to read the history"),
        "{why}"
    );
}

fn read(name: &str, arguments: &Value) -> Result<Question, String> {
    Question::read(name, arguments.as_object().unwrap()).unwrap()
}

#[test]
fn every_tool_takes_what_its_schema_says() {
    let tools = all();
    for tool in tools.as_array().unwrap() {
        let name = tool["name"].as_str().unwrap();
        assert!(read(name, &json!({})).is_ok(), "{name}");
        assert_eq!(tool["annotations"]["readOnlyHint"], true);
        let schema = &tool["inputSchema"];
        assert_eq!(schema["additionalProperties"], false);
        for (argument, about) in schema["properties"].as_object().unwrap() {
            if let Some(default) = about.get("default") {
                let arguments = json!({ argument: default });
                assert_eq!(
                    read(name, &arguments),
                    read(name, &json!({})),
                    "{arguments}"
                );
            }
            for value in about["enum"].as_array().into_iter().flatten() {
                let arguments = json!({ argument: value });
                assert!(read(name, &arguments).is_ok(), "{arguments}");
            }
        }
        let why = read(name, &json!({ "path": "C:\\" })).unwrap_err();
        assert_eq!(why, "There is no argument \"path\" here");
    }
    assert_eq!(Question::read("end_process", &Map::new()), None);
}

#[test]
fn an_argument_that_does_not_fit_is_explained() {
    let found = read(
        "list_apps",
        &json!({ "sort": "memory", "top": 3, "processes": true }),
    );
    let options = ps::Options {
        sort: Use::Memory,
        top: Some(3),
        processes: true,
        tree: false,
        json: true,
    };
    assert_eq!(found, Ok(Question::Apps(options)));
    let found = read("look_back", &json!({ "last": "7d", "metric": "cpu" }));
    let last = Last::from_name("7d").unwrap();
    let metric = Metric::from_name("cpu");
    assert_eq!(found, Ok(Question::Past { last, metric }));

    for (name, arguments, part) in [
        (
            "list_apps",
            json!({ "sort": "name" }),
            "cpu, memory, disk, network, gpu",
        ),
        ("list_apps", json!({ "sort": 5 }), "\"sort\" is one of"),
        ("list_apps", json!({ "top": 0 }), "from 1 to 100"),
        ("list_apps", json!({ "top": 101 }), "from 1 to 100"),
        ("list_apps", json!({ "top": 2.5 }), "from 1 to 100"),
        ("list_apps", json!({ "processes": "yes" }), "true or false"),
        ("look_back", json!({ "last": "2h" }), "1h, 24h, 7d, 30d"),
        (
            "look_back",
            json!({ "metric": "speed" }),
            "\"metric\" is one of: ",
        ),
    ] {
        let why = read(name, &arguments).unwrap_err();
        assert!(why.contains(part), "{arguments}: {why}");
    }
}

#[test]
fn a_line_that_is_too_long_does_not_spoil_the_next_one() {
    let long = "a".repeat(super::LONGEST as usize * 2 + 5);
    let exact = "b".repeat(super::LONGEST as usize - 1);
    let text = format!("one\r\n\n  \n{long}\ntwo\n{exact}\nthree");
    let mut input = Cursor::new(text);
    let mut next = || next_line(&mut input).unwrap();
    assert_eq!(next().unwrap(), b"one\r\n");
    assert_eq!(next().unwrap().len(), super::LONGEST as usize);
    assert_eq!(next().unwrap(), b"two\n");
    assert_eq!(next().unwrap().len(), super::LONGEST as usize);
    assert_eq!(next().unwrap(), b"three");
    assert_eq!(next(), None);
}

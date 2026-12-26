//! `tl mcp` beside a portable copy, as the program of an assistant uses it.
#![cfg(windows)]

mod past;

use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead as _, BufReader, Write as _},
    path::Path,
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    time::{Duration, Instant},
};
use tasklumen_ipc::names::file;

/// What programs of assistants hand over of the environment. Most leave out the rest, because there
/// may be secrets in it.
const HANDED_OVER: [&str; 8] = [
    "APPDATA",
    "LOCALAPPDATA",
    "PATH",
    "SYSTEMDRIVE",
    "SYSTEMROOT",
    "TEMP",
    "USERNAME",
    "USERPROFILE",
];

struct Assistant {
    server: Child,
    to: Option<ChildStdin>,
    from: BufReader<ChildStdout>,
    last: u32,
}

impl Assistant {
    fn new(program: &Path, runs_in: &Path) -> Self {
        let mut server = Command::new(program)
            .arg("mcp")
            .current_dir(runs_in)
            .env_clear()
            .envs(HANDED_OVER.map(|name| (name, std::env::var_os(name).unwrap_or_default())))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        Self {
            to: server.stdin.take(),
            from: BufReader::new(server.stdout.take().unwrap()),
            server,
            last: 0,
        }
    }

    fn send(&mut self, message: &Value) {
        writeln!(self.to.as_mut().unwrap(), "{message}").unwrap();
    }

    fn ask(&mut self, method: &str, mut params: Value) -> u32 {
        params["_meta"] = json!({
            "io.modelcontextprotocol/protocolVersion": "2026-07-28",
            "io.modelcontextprotocol/clientCapabilities": {},
        });
        self.last += 1;
        self.send(&json!({
            "jsonrpc": "2.0", "id": self.last, "method": method, "params": params,
        }));
        self.last
    }

    fn next(&mut self) -> Value {
        let mut line = String::new();
        self.from.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    }

    fn call(&mut self, tool: &str, arguments: Value) -> Value {
        let id = self.ask(
            "tools/call",
            json!({ "name": tool, "arguments": arguments }),
        );
        let answer = self.next();
        assert_eq!(answer["id"], id);
        answer["result"].clone()
    }
}

impl Drop for Assistant {
    fn drop(&mut self) {
        let _ = self.server.kill();
        let _ = self.server.wait();
    }
}

#[test]
fn an_assistant_learns_what_the_user_allows() {
    let folder = tempfile::tempdir().unwrap();
    let program = folder.path().join(file::CLI);
    fs::copy(env!("CARGO_BIN_EXE_tl"), &program).unwrap();
    fs::write(folder.path().join(file::PORTABLE), b"").unwrap();
    let allow = |text: &str| fs::write(folder.path().join(file::SETTINGS), text).unwrap();
    allow("{}");

    let runs_in = tempfile::tempdir().unwrap();
    let mut assistant = Assistant::new(&program, runs_in.path());
    assistant.ask("server/discover", json!({}));
    let found = assistant.next();
    assert_eq!(found["result"]["supportedVersions"], json!(["2026-07-28"]));
    for tool in ["why_is_it_slow", "list_apps", "look_back"] {
        let result = assistant.call(tool, json!({}));
        assert_eq!(result["isError"], true);
        let why = result["content"][0]["text"].as_str().unwrap();
        assert!(why.contains("Settings, AI assistants"), "{why}");
    }

    // The switch counts at once, and the same program can measure again and again.
    allow(r#"{ "assistants": { "now": true } }"#);
    for sort in ["cpu", "memory"] {
        let result = assistant.call("list_apps", json!({ "sort": sort, "top": 3 }));
        assert_eq!(result["isError"], false, "{result}");
        let apps = result["structuredContent"]["apps"].as_array().unwrap();
        assert_eq!(apps.len(), 3);
        assert!(apps.iter().all(|app| app["name"].is_string()), "{result}");
        let text = result["content"][0]["text"].as_str().unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(text).unwrap(),
            result["structuredContent"]
        );
    }
    let result = assistant.call("look_back", json!({ "last": "1h" }));
    assert_eq!(
        result["isError"], true,
        "the history has a switch of its own"
    );

    allow(r#"{ "assistants": { "now": true, "history": true } }"#);
    let result = assistant.call("look_back", json!({ "last": "1h" }));
    assert_eq!(result["isError"], true, "this copy has no history yet");
    past::write(&folder.path().join(file::HISTORY));
    let result = assistant.call("look_back", json!({ "last": "1h" }));
    let findings = &result["structuredContent"]["findings"];
    assert_eq!(findings[0]["app"], "Lanternfish Video", "{result}");
    // An assistant gets as much of a long name as a table shows.
    let name = &result["structuredContent"]["most_memory"][0]["name"];
    let name = name.as_str().unwrap();
    assert!(
        name.starts_with("Northwind xxx") && name.contains('…'),
        "{name}"
    );
    assert_eq!(name.chars().count(), 64);
    let result = assistant.call("look_back", json!({ "last": "1h", "metric": "cpu" }));
    let points = result["structuredContent"]["points"].as_array().unwrap();
    assert!((11..=13).contains(&points.len()), "{result}");

    // A question that is given up gets no answer.
    let given_up = assistant.ask("tools/call", json!({ "name": "list_apps" }));
    assistant.send(&json!({
        "jsonrpc": "2.0", "method": "notifications/cancelled", "params": { "requestId": given_up },
    }));
    let next = assistant.ask("tools/list", json!({}));
    let answer = assistant.next();
    assert_eq!(answer["id"], next);
    assert_eq!(answer["result"]["tools"].as_array().unwrap().len(), 3);

    // The last question is still answered when nobody asks any more, and then it ends.
    let last = assistant.ask("tools/list", json!({}));
    assistant.to = None;
    let closed = Instant::now();
    assert_eq!(assistant.next()["id"], last);
    assert!(assistant.server.wait().unwrap().success());
    assert!(closed.elapsed() < Duration::from_secs(10));

    // It often runs in a folder of the user, and leaves nothing there.
    let left = fs::read_dir(runs_in.path()).unwrap();
    let left: Vec<_> = left.map(|entry| entry.unwrap().file_name()).collect();
    assert!(left.is_empty(), "{left:?}");
}

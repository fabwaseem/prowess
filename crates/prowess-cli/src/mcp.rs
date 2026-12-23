// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! The Model Context Protocol over standard input and output, as far as a
//! server with only tools needs it. It speaks the version of 2026, where each
//! request stands alone, and the older ones, which begin with `initialize`.
//!
//! What the tools do is not decided here.

use serde_json::{Map, Value, json};
use std::io::{self, BufRead, Read, Write};

/// Each request names its version; there is no handshake.
const MODERN: &str = "2026-07-28";
/// Begin with `initialize`. The newest one comes first.
const LEGACY: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
const VERSION_KEY: &str = "io.modelcontextprotocol/protocolVersion";
const SERVER_KEY: &str = "io.modelcontextprotocol/serverInfo";

const LONGEST_MESSAGE: u64 = 1024 * 1024;
/// How long a client may keep the list of tools. It never changes while we run.
const LIST_LASTS_MS: u64 = 3_600_000;

const PARSE_ERROR: i32 = -32700;
const INVALID_REQUEST: i32 = -32600;
const NO_METHOD: i32 = -32601;
const INVALID_PARAMS: i32 = -32602;
const WRONG_VERSION: i32 = -32022;

pub trait Tools {
    fn instructions(&self) -> &str;
    /// Each with `name`, `description` and `inputSchema`.
    fn list(&self) -> Value;
    /// `None` if there is no such tool. An error is for the model to read.
    fn call(&self, name: &str, arguments: &Map<String, Value>) -> Option<Result<Value, String>>;
}

struct Refusal {
    code: i32,
    message: String,
    data: Option<Value>,
}

fn refuse(code: i32, message: impl Into<String>) -> Refusal {
    Refusal {
        code,
        message: message.into(),
        data: None,
    }
}

/// Answers one message per line until the client closes the input.
pub fn serve(
    mut input: impl BufRead,
    mut output: impl Write,
    tools: &impl Tools,
) -> io::Result<()> {
    loop {
        let mut line = Vec::new();
        let read = (&mut input)
            .take(LONGEST_MESSAGE)
            .read_until(b'\n', &mut line)?;
        if read == 0 {
            return Ok(());
        }
        if read as u64 == LONGEST_MESSAGE && !line.ends_with(b"\n") {
            return Err(io::Error::other("a message is longer than 1 MiB"));
        }
        if line.trim_ascii().is_empty() {
            continue;
        }
        if let Some(reply) = answer(&line, tools) {
            writeln!(output, "{reply}")?;
            output.flush()?;
        }
    }
}

/// `None` for what must not be answered.
fn answer(line: &[u8], tools: &impl Tools) -> Option<Value> {
    let (id, result) = match serde_json::from_slice::<Value>(line) {
        Err(error) => (
            Value::Null,
            Err(refuse(PARSE_ERROR, format!("not valid JSON: {error}"))),
        ),
        Ok(Value::Object(message)) => {
            let method = message.get("method").and_then(Value::as_str);
            match (message.get("id"), method) {
                (Some(id), Some(method)) => {
                    let empty = Map::new();
                    let params = message.get("params").and_then(Value::as_object);
                    (id.clone(), reply(method, params.unwrap_or(&empty), tools))
                }
                // A notification, or an answer to something we never asked.
                (_, Some(_)) | (Some(_), None) => return None,
                (None, None) => (Value::Null, Err(refuse(INVALID_REQUEST, "no method"))),
            }
        }
        Ok(_) => (
            Value::Null,
            Err(refuse(INVALID_REQUEST, "a message has to be an object")),
        ),
    };
    Some(match result {
        Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
        Err(Refusal {
            code,
            message,
            data,
        }) => {
            let mut error = json!({ "code": code, "message": message });
            if let Some(data) = data {
                error["data"] = data;
            }
            json!({ "jsonrpc": "2.0", "id": id, "error": error })
        }
    })
}

fn reply(method: &str, params: &Map<String, Value>, tools: &impl Tools) -> Result<Value, Refusal> {
    let version = params.get("_meta").and_then(|meta| meta.get(VERSION_KEY));
    let modern = version.is_some();
    if let Some(version) = version
        && version != MODERN
    {
        return Err(Refusal {
            data: Some(json!({ "supported": [MODERN], "requested": version })),
            ..refuse(
                WRONG_VERSION,
                "this version of the protocol is not supported",
            )
        });
    }
    let mut result = match method {
        "initialize" => {
            let wanted = params.get("protocolVersion").and_then(Value::as_str);
            let known = LEGACY.into_iter().find(|version| Some(*version) == wanted);
            json!({
                "protocolVersion": known.unwrap_or(LEGACY[0]),
                "capabilities": { "tools": {} },
                "serverInfo": server_info(),
                "instructions": tools.instructions(),
            })
        }
        "ping" => json!({}),
        "server/discover" => json!({
            "supportedVersions": [MODERN],
            "capabilities": { "tools": {} },
            "instructions": tools.instructions(),
        }),
        "tools/list" => json!({ "tools": tools.list() }),
        "tools/call" => call(params, tools)?,
        _ => return Err(refuse(NO_METHOD, format!("there is no method `{method}`"))),
    };
    if modern || method == "server/discover" {
        result["resultType"] = "complete".into();
        result["_meta"] = json!({ SERVER_KEY: server_info() });
        if method != "tools/call" {
            result["ttlMs"] = LIST_LASTS_MS.into();
            result["cacheScope"] = "private".into();
        }
    }
    Ok(result)
}

fn call(params: &Map<String, Value>, tools: &impl Tools) -> Result<Value, Refusal> {
    let name = params.get("name").and_then(Value::as_str);
    let name = name.ok_or_else(|| refuse(INVALID_PARAMS, "`name` is missing"))?;
    let empty = Map::new();
    let arguments = match params.get("arguments") {
        None => &empty,
        Some(Value::Object(arguments)) => arguments,
        Some(_) => return Err(refuse(INVALID_PARAMS, "`arguments` has to be an object")),
    };
    let (text, failed) = match tools.call(name, arguments) {
        None => return Err(refuse(INVALID_PARAMS, format!("Unknown tool: {name}"))),
        Some(Ok(value)) => (value.to_string(), false),
        Some(Err(message)) => (message, true),
    };
    Ok(json!({ "content": [{ "type": "text", "text": text }], "isError": failed }))
}

fn server_info() -> Value {
    json!({ "name": "prowess", "title": "Prowess", "version": env!("CARGO_PKG_VERSION") })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Echo;

    impl Tools for Echo {
        fn instructions(&self) -> &str {
            "hi"
        }
        fn list(&self) -> Value {
            json!([{ "name": "echo", "inputSchema": { "type": "object" } }])
        }
        fn call(&self, name: &str, given: &Map<String, Value>) -> Option<Result<Value, String>> {
            (name == "echo").then(|| match given.get("fail") {
                Some(_) => Err("no\nluck".into()),
                None => Ok(json!(given)),
            })
        }
    }

    fn talk(input: &str) -> Vec<Value> {
        let mut output = Vec::new();
        serve(input.as_bytes(), &mut output, &Echo).unwrap();
        let text = String::from_utf8(output).unwrap();
        text.lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    fn ask(method: &str, params: Value) -> Value {
        let message = json!({ "jsonrpc": "2.0", "id": 7, "method": method, "params": params });
        let mut replies = talk(&format!("{message}\n"));
        assert_eq!(replies.len(), 1);
        assert_eq!(replies[0]["id"], 7);
        replies.remove(0)
    }

    #[test]
    fn older_clients_shake_hands() {
        for (wanted, given) in [("2025-06-18", "2025-06-18"), ("1999-01-01", LEGACY[0])] {
            let reply = ask("initialize", json!({ "protocolVersion": wanted }));
            assert_eq!(reply["result"]["protocolVersion"], given);
            assert_eq!(reply["result"]["serverInfo"]["name"], "prowess");
        }
        let list = ask("tools/list", json!({}));
        assert_eq!(list["result"]["tools"][0]["name"], "echo");
        assert!(list["result"].get("resultType").is_none());
        assert_eq!(ask("ping", json!({}))["result"], json!({}));
    }

    #[test]
    fn newer_clients_name_the_version_each_time() {
        let meta = |version: &str| json!({ VERSION_KEY: version });
        let found = ask("server/discover", json!({ "_meta": meta(MODERN) }));
        assert_eq!(found["result"]["supportedVersions"], json!([MODERN]));
        for key in ["resultType", "ttlMs", "cacheScope", "capabilities"] {
            assert!(found["result"].get(key).is_some(), "{key}");
        }
        let list = ask("tools/list", json!({ "_meta": meta(MODERN) }));
        assert!(list["result"].get("ttlMs").is_some());
        let call = ask(
            "tools/call",
            json!({ "_meta": meta(MODERN), "name": "echo" }),
        );
        assert_eq!(call["result"]["resultType"], "complete");
        let refused = ask("tools/list", json!({ "_meta": meta("2030-01-01") }));
        assert_eq!(refused["error"]["code"], WRONG_VERSION);
        assert_eq!(refused["error"]["data"]["requested"], "2030-01-01");
    }

    #[test]
    fn failures_reach_the_right_reader() {
        let failed = ask(
            "tools/call",
            json!({ "name": "echo", "arguments": { "fail": 1 } }),
        );
        assert_eq!(failed["result"]["isError"], true);
        assert_eq!(failed["result"]["content"][0]["text"], "no\nluck");
        for (method, params, code) in [
            ("tools/call", json!({ "name": "nope" }), INVALID_PARAMS),
            ("tools/call", json!({}), INVALID_PARAMS),
            (
                "tools/call",
                json!({ "name": "echo", "arguments": 1 }),
                INVALID_PARAMS,
            ),
            ("resources/list", json!({}), NO_METHOD),
        ] {
            assert_eq!(ask(method, params)["error"]["code"], code);
        }
    }

    #[test]
    fn odd_input_does_not_stop_it() {
        let replies = talk(
            "\n{\"method\":\"notifications/initialized\"}\n{\"id\":1,\"result\":{}}\nnot json\n[]\n{}\n{\"id\":\"x\",\"method\":\"ping\"}",
        );
        let codes: Vec<_> = replies
            .iter()
            .map(|r| r["error"]["code"].as_i64())
            .collect();
        let expected = [PARSE_ERROR, INVALID_REQUEST, INVALID_REQUEST].map(|c| Some(c.into()));
        assert_eq!(codes[..3], expected);
        assert_eq!(replies[3]["id"], "x");
        let long = "x".repeat(LONGEST_MESSAGE as usize + 1);
        assert!(serve(long.as_bytes(), Vec::new(), &Echo).is_err());
    }
}

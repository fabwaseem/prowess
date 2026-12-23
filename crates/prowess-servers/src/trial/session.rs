// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! The client's side of MCP: finding out which version a server speaks, and
//! asking it for lists. The version of 2026 needs no handshake; the older ones
//! begin with `initialize`.

use super::Trouble;
use serde_json::{Map, Value, json};
use std::time::{Duration, Instant};

const MODERN: &str = "2026-07-28";
const LEGACY: &str = "2025-11-25";
const PREFIX: &str = "io.modelcontextprotocol/";
const WRONG_VERSION: i64 = -32022;
/// Older programs may never answer the first question. A website that is slow is
/// not old: taking it for one would hide what only the new version has.
const PROBE: Duration = Duration::from_secs(10);
const MOST_PAGES: usize = 100;

#[derive(Debug)]
pub(super) enum Fault {
    /// The server says no, in its own words.
    Refused {
        code: i64,
        message: String,
        data: Option<Value>,
    },
    /// No answer in the time it was given.
    Quiet(Duration),
    Trouble(Trouble),
}

impl From<Trouble> for Fault {
    fn from(trouble: Trouble) -> Self {
        Self::Trouble(trouble)
    }
}

/// A question that has to be answered.
pub(super) struct Question<'a> {
    pub id: u64,
    pub method: &'a str,
    pub version: &'a str,
    pub modern: bool,
    pub message: &'a Value,
}

/// How messages get to a server.
pub(super) trait Wire {
    /// Waits for the result.
    fn ask(&mut self, question: &Question, wait: Duration) -> Result<Value, Fault>;
    /// Sends something that is not answered.
    fn tell(&mut self, message: &Value, version: &str);
    /// Whether silence means that it does not know the question.
    fn may_ignore(&self) -> bool;
    /// Starts again from the beginning, if that is possible.
    fn again(&mut self) -> Result<(), Trouble>;
    /// What it wrote besides its answers, and whether that was among them.
    fn end(self: Box<Self>) -> (Option<String>, bool);
}

/// What a server says about itself.
pub(super) struct About {
    pub protocol: String,
    pub name: Option<String>,
    pub version: Option<String>,
    pub instructions: Option<String>,
    pub capabilities: Value,
}

pub(super) struct Session {
    wire: Box<dyn Wire>,
    until: Instant,
    started: Instant,
    next: u64,
    version: String,
    modern: bool,
}

impl Session {
    pub fn new(wire: Box<dyn Wire>, until: Instant) -> Self {
        Self {
            wire,
            until,
            started: Instant::now(),
            next: 0,
            version: MODERN.into(),
            modern: true,
        }
    }

    pub fn end(self) -> (Option<String>, bool) {
        self.wire.end()
    }

    /// Whether there is time for more.
    pub fn has_time(&self) -> bool {
        Instant::now() < self.until
    }

    fn ask_within(
        &mut self,
        method: &str,
        mut params: Value,
        most: Duration,
    ) -> Result<Value, Fault> {
        self.next += 1;
        if self.modern {
            params["_meta"] = json!({
                (format!("{PREFIX}protocolVersion")): MODERN,
                (format!("{PREFIX}clientInfo")): client(),
                (format!("{PREFIX}clientCapabilities")): {},
            });
        }
        let message =
            json!({ "jsonrpc": "2.0", "id": self.next, "method": method, "params": params });
        let left = self.until.saturating_duration_since(Instant::now());
        let question = Question {
            id: self.next,
            method,
            version: &self.version,
            modern: self.modern,
            message: &message,
        };
        let answer = self.wire.ask(&question, left.min(most));
        // How long it had in all is what people can make sense of.
        answer.map_err(|fault| match fault {
            Fault::Quiet(_) => Fault::Quiet(self.started.elapsed()),
            fault => fault,
        })
    }

    pub fn ask(&mut self, method: &str, params: Value) -> Result<Value, Fault> {
        self.ask_within(method, params, Duration::MAX)
    }

    pub fn open(&mut self) -> Result<About, Trouble> {
        let ignores = self.wire.may_ignore();
        let most = if ignores { PROBE } else { Duration::MAX };
        match self.ask_within("server/discover", json!({}), most) {
            Ok(about) if about.get("supportedVersions").is_some() => return modern(about),
            Err(fault @ Fault::Quiet(_)) if !ignores => return Err(fault.into()),
            Err(Fault::Refused { code, data, .. }) if code == WRONG_VERSION => {
                let versions = data.as_ref().and_then(|data| data.get("supported"));
                if !names(versions, |version| version < MODERN) {
                    return Err(foreign(versions));
                }
            }
            // Some older ones stop when they are asked something unknown.
            Err(Fault::Trouble(Trouble::Stopped(_))) => self.wire.again()?,
            Err(Fault::Trouble(trouble)) => return Err(trouble),
            Ok(_) | Err(Fault::Refused { .. } | Fault::Quiet(_)) => {}
        }
        self.modern = false;
        self.version = LEGACY.into();
        let hello = json!({
            "protocolVersion": LEGACY, "capabilities": {}, "clientInfo": client(),
        });
        let about = match self.ask("initialize", hello) {
            Ok(about) => about,
            Err(fault) => {
                // A new one that was not ready in time for the first question.
                self.modern = true;
                self.version = MODERN.into();
                if matches!(fault, Fault::Refused { .. })
                    && let Ok(about) = self.ask_within("server/discover", json!({}), PROBE)
                    && about.get("supportedVersions").is_some()
                {
                    return modern(about);
                }
                return Err(fault.into());
            }
        };
        let version = about.get("protocolVersion").and_then(Value::as_str);
        let version = version.ok_or_else(|| Trouble::NotMcp("it names no version".into()))?;
        self.version = version.into();
        let ready = json!({ "jsonrpc": "2.0", "method": "notifications/initialized" });
        self.wire.tell(&ready, &self.version);
        let info = about.get("serverInfo");
        Ok(describe(&about, info, version))
    }

    /// Every entry of a list with pages, and whether that was all.
    pub fn list(
        &mut self,
        method: &str,
        key: &str,
        most: usize,
    ) -> Result<(Vec<Value>, bool), Trouble> {
        let mut found = Vec::new();
        let mut params = json!({});
        for _ in 0..MOST_PAGES {
            let mut page = self.ask(method, params)?;
            let Some(Value::Array(entries)) = page.get_mut(key).map(Value::take) else {
                return Err(Trouble::NotMcp(format!("`{method}` gave no list")));
            };
            found.extend(entries);
            if found.len() > most {
                found.truncate(most);
                return Ok((found, false));
            }
            match page.get("nextCursor") {
                Some(Value::String(cursor)) => params = json!({ "cursor": cursor }),
                _ => return Ok((found, true)),
            }
        }
        Ok((found, false))
    }
}

fn client() -> Value {
    json!({ "name": "prowess", "version": env!("CARGO_PKG_VERSION") })
}

fn names(versions: Option<&Value>, wanted: impl Fn(&str) -> bool) -> bool {
    let versions = versions.and_then(Value::as_array).into_iter().flatten();
    versions.filter_map(Value::as_str).any(wanted)
}

fn foreign(versions: Option<&Value>) -> Trouble {
    let versions = versions.and_then(Value::as_array).into_iter().flatten();
    let versions: Vec<_> = versions.filter_map(Value::as_str).take(5).collect();
    Trouble::Unsupported(format!(
        "it only speaks versions of MCP that this Prowess does not know: {}",
        versions.join(", ")
    ))
}

fn modern(about: Value) -> Result<About, Trouble> {
    let versions = about.get("supportedVersions");
    if !names(versions, |version| version == MODERN) {
        return Err(foreign(versions));
    }
    let meta = about.get("_meta");
    let info = meta.and_then(|meta| meta.get(format!("{PREFIX}serverInfo")));
    Ok(describe(&about, info, MODERN))
}

fn describe(about: &Value, info: Option<&Value>, protocol: &str) -> About {
    let text = |from: Option<&Value>, key: &str| {
        let text = from?.get(key)?.as_str()?;
        (!text.is_empty()).then(|| text.to_string())
    };
    About {
        protocol: protocol.into(),
        name: text(info, "name"),
        version: text(info, "version"),
        instructions: text(Some(about), "instructions"),
        capabilities: about
            .get("capabilities")
            .cloned()
            .unwrap_or_else(|| Value::Object(Map::new())),
    }
}

/// The result in a message, if it answers this question.
pub(super) fn answer(mut message: Value, id: u64) -> Option<Result<Value, Fault>> {
    if message.get("method").is_some() || message.get("id").and_then(Value::as_u64) != Some(id) {
        return None;
    }
    Some(match message.get_mut("error").map(Value::take) {
        Some(error) => Err(refusal(&error)),
        None => Ok(message
            .get_mut("result")
            .map(Value::take)
            .unwrap_or_default()),
    })
}

pub(super) fn refusal(error: &Value) -> Fault {
    let said = error.get("message").and_then(Value::as_str);
    Fault::Refused {
        code: error
            .get("code")
            .and_then(Value::as_i64)
            .unwrap_or_default(),
        message: said
            .unwrap_or("it gives no reason")
            .chars()
            .take(500)
            .collect(),
        data: error.get("data").cloned(),
    }
}

// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! A server with an address: each question is a request of its own.

use super::Trouble;
use super::session::{Fault, Question, Wire, answer, refusal};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use prowess_source::{Http, PostError, Reply, is_loopback};
use serde_json::Value;
use std::io::{BufRead, BufReader, Read};
use std::time::Duration;

const MOST: u64 = 32 * 1024 * 1024;
const LONGEST: Duration = Duration::from_secs(60);

pub(super) struct Remote {
    http: Http,
    url: String,
    headers: Vec<(String, String)>,
    /// Older servers give one out and want it back.
    session: Option<String>,
}

impl Remote {
    pub fn new(url: String, headers: Vec<(String, String)>) -> Result<Self, Trouble> {
        let (scheme, rest) = url.split_once("://").unwrap_or_default();
        let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
        let host = host.rsplit('@').next().unwrap_or_default();
        let local = scheme.eq_ignore_ascii_case("http");
        if host.is_empty() || !(local || scheme.eq_ignore_ascii_case("https")) {
            return Err(Trouble::Unreachable("it is not a web address".into()));
        }
        if local && !headers.is_empty() && !is_loopback(host) {
            return Err(Trouble::Unsupported(
                "the address is not encrypted, so Prowess does not send its key there".into(),
            ));
        }
        Ok(Self {
            http: Http::new(local, LONGEST),
            url,
            headers,
            session: None,
        })
    }

    fn post(
        &self,
        message: &Value,
        version: &str,
        about: Option<&Question>,
        wait: Duration,
    ) -> Result<Reply, PostError> {
        let mut headers = self.headers.clone();
        let mut add = |name: &str, value: String| headers.push((name.into(), value));
        add("Content-Type", "application/json".into());
        add("Accept", "application/json, text/event-stream".into());
        add("MCP-Protocol-Version", version.into());
        if let Some(session) = &self.session {
            add("Mcp-Session-Id", session.clone());
        }
        if let Some(question) = about.filter(|question| question.modern) {
            add("Mcp-Method", question.method.into());
            let uri = question.message["params"].get("uri");
            if let Some(uri) = uri.and_then(Value::as_str) {
                add("Mcp-Name", header_value(uri));
            }
        }
        let body = message.to_string();
        self.http
            .post(&self.url, &headers, body.as_bytes(), wait.min(LONGEST))
    }
}

/// Anything but plain characters is sent as base64.
fn header_value(text: &str) -> String {
    let plain = text.bytes().all(|byte| matches!(byte, b' '..=b'~'));
    if plain && text.trim() == text && !text.starts_with("=?base64?") {
        text.into()
    } else {
        format!("=?base64?{}?=", STANDARD.encode(text))
    }
}

/// Reads until the answer is there: the connection may stay open after it.
fn from_events(body: impl Read, id: u64) -> std::io::Result<Option<Result<Value, Fault>>> {
    let mut data = String::new();
    for line in BufReader::new(body.take(MOST)).lines() {
        let line = line?;
        if let Some(part) = line.strip_prefix("data:") {
            data.push_str(part.strip_prefix(' ').unwrap_or(part));
            data.push('\n');
        } else if line.is_empty() {
            let message = serde_json::from_str(&std::mem::take(&mut data));
            if let Some(found) = message.ok().and_then(|message| answer(message, id)) {
                return Ok(Some(found));
            }
        }
    }
    let last = serde_json::from_str(&data).ok();
    Ok(last.and_then(|message| answer(message, id)))
}

impl Wire for Remote {
    fn ask(&mut self, question: &Question, wait: Duration) -> Result<Value, Fault> {
        let wait = wait.max(Duration::from_millis(1));
        let reply = self.post(question.message, question.version, Some(question), wait);
        let reply = reply.map_err(|error| match error {
            PostError::Slow => Fault::Quiet(wait),
            PostError::Failed(why) => Trouble::Unreachable(why).into(),
        })?;
        let status = reply.status;
        match status {
            401 => return Err(Trouble::SignIn.into()),
            300..=399 => {
                let place = "it sends everyone to another address, which Prowess does not follow";
                return Err(Trouble::Unreachable(place.into()).into());
            }
            _ => {}
        }
        if let Some(session) = reply.header("mcp-session-id") {
            self.session = Some(session.into());
        }
        let is_stream = reply
            .header("content-type")
            .is_some_and(|kind| kind.starts_with("text/event-stream"));
        let broken = |error: std::io::Error| match error.kind() {
            std::io::ErrorKind::TimedOut => Fault::Quiet(wait),
            _ => Trouble::Unreachable(error.to_string()).into(),
        };
        if is_stream {
            let found = from_events(reply.body, question.id).map_err(broken)?;
            return found.unwrap_or_else(|| {
                Err(Trouble::NotMcp("it ended the connection without an answer".into()).into())
            });
        }
        let mut body = Vec::new();
        let mut reader = reply.body.take(MOST);
        reader.read_to_end(&mut body).map_err(broken)?;
        let message = serde_json::from_slice::<Value>(&body).ok();
        // An error may come without the number of the question.
        let error = message.as_ref().and_then(|message| message.get("error"));
        if let Some(error) = error.filter(|error| error.is_object()) {
            return Err(refusal(error));
        }
        if !(200..300).contains(&status) {
            return Err(Fault::Refused {
                code: 0,
                message: format!("HTTP status {status}"),
                data: None,
            });
        }
        let found = message.and_then(|message| answer(message, question.id));
        found.unwrap_or_else(|| {
            Err(Trouble::NotMcp("the answer is not a message of the protocol".into()).into())
        })
    }

    fn tell(&mut self, message: &Value, version: &str) {
        // Not answered by definition. If it matters, the next question fails.
        drop(self.post(message, version, None, Duration::from_secs(10)));
    }

    fn may_ignore(&self) -> bool {
        false
    }

    fn again(&mut self) -> Result<(), Trouble> {
        Ok(())
    }

    fn end(self: Box<Self>) -> (Option<String>, bool) {
        (None, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_is_found_among_events() {
        let events = concat!(
            ": hello\n\n",
            "event: message\ndata: {\"method\":\"notifications/progress\"}\n\n",
            "data: {\"id\":7,\ndata: \"result\":{\"a\":1}}\n\n",
            "data: never read\n\n"
        );
        let found = from_events(events.as_bytes(), 7).expect("readable");
        assert_eq!(found.expect("an answer").expect("a result")["a"], 1);
        assert!(
            from_events(events.as_bytes(), 8)
                .expect("readable")
                .is_none()
        );
    }

    #[test]
    fn unusual_addresses_are_encoded() {
        assert_eq!(header_value("skill://a/SKILL.md"), "skill://a/SKILL.md");
        assert_eq!(header_value("é"), "=?base64?w6k=?=");
    }

    #[test]
    fn a_key_is_not_sent_in_the_open() {
        let key = || vec![("Authorization".to_string(), "Bearer x".to_string())];
        let new = |url: &str, headers| Remote::new(url.into(), headers).map(drop);
        assert!(matches!(
            new("http://example.com/mcp", key()),
            Err(Trouble::Unsupported(_))
        ));
        assert!(matches!(
            new("http://localhost@example.com/mcp", key()),
            Err(Trouble::Unsupported(_))
        ));
        assert_eq!(new("http://localhost:3000/mcp", key()), Ok(()));
        assert_eq!(new("http://example.com/mcp", Vec::new()), Ok(()));
        assert!(new("file:///etc/passwd", Vec::new()).is_err());
    }
}

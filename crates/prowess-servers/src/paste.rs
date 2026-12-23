// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! What people copy from a server's instructions: an address, a command, or
//! the settings of some agent. Nothing of it is run.

use crate::file::parse;
use crate::store::Switch;
use crate::style::Words;
use crate::value::is_variable_name;
use crate::{Link, ServerError, Value};
use regex::Regex;
use serde_json::{Map, Value as Json};
use std::collections::BTreeMap;
use std::sync::LazyLock;

/// A server from pasted text, and the name it has there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    pub name: Option<String>,
    pub link: Link,
}

/// VS Code asks for `${input:api-key}` and keeps the answer.
static ASKED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\$\{input:([^}]+)\}").expect("a valid pattern"));
/// Words that stand for a key which the reader has to put in.
static BLANK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(<[^>]*>|\[[^\]]*\]|\.{3}|x{3,}|your[-_ ].*|.*[-_ ]here|replace[-_ ].*)$")
        .expect("a valid pattern")
});

/// Understands the text, or says why not. Keys that the instructions leave
/// open become environment variables.
pub fn understand(text: &str) -> Result<Vec<Draft>, ServerError> {
    let text = text.trim();
    let mut drafts = if text.is_empty() {
        Vec::new()
    } else if text.starts_with("https://") || text.starts_with("http://") {
        if text.contains(char::is_whitespace) {
            return Err(cannot("an address has no spaces in it"));
        }
        vec![Draft {
            name: None,
            link: Link::Http {
                url: text.into(),
                headers: BTreeMap::new(),
            },
        }]
    } else if text.starts_with("[mcp_servers") {
        let all = parse(Words::Codex, text)?;
        named(&all, Words::Codex)?
    } else if text.starts_with(['{', '"']) {
        let whole = if text.starts_with('"') {
            // Only the inner part was copied.
            format!("{{{}}}", text.trim_end_matches(','))
        } else {
            text.into()
        };
        settings(&parse(Words::Cursor, &whole)?)?
    } else {
        vec![command(text)?]
    };
    for draft in &mut drafts {
        fill_blanks(&mut draft.link);
    }
    if drafts.is_empty() {
        return Err(cannot("there is no server in it"));
    }
    Ok(drafts)
}

fn cannot(why: &str) -> ServerError {
    ServerError::Cannot(why.into())
}

/// The shapes that agents have in common.
fn settings(all: &Json) -> Result<Vec<Draft>, ServerError> {
    if let Some(inner) = all.pointer("/mcp/servers") {
        return named(inner, words(inner));
    }
    for (key, own) in [
        ("mcpServers", None),
        ("servers", None),
        ("mcp", Some(Words::OpenCode)),
    ] {
        if let Some(inner) = all.get(key) {
            return named(inner, own.unwrap_or_else(|| words(inner)));
        }
    }
    let is_entry = ["command", "url", "httpUrl", "serverUrl"]
        .iter()
        .any(|key| all.get(key).is_some_and(|value| !value.is_object()));
    if is_entry {
        let mut one = Map::new();
        one.insert(String::new(), all.clone());
        let one = Json::Object(one);
        return named(&one, words(&one));
    }
    named(all, words(all))
}

/// Whose words an entry is written in, as far as that makes a difference.
fn words(servers: &Json) -> Words {
    let mut entries = servers.as_object().into_iter().flatten();
    let has = |key: &str| servers.to_string().contains(key);
    if entries.any(|(_, entry)| entry.get("command").is_some_and(Json::is_array)) {
        Words::OpenCode
    } else if has("\"httpUrl\"") {
        Words::Gemini
    } else if has("${env:") {
        Words::Cursor
    } else {
        Words::Claude
    }
}

fn named(servers: &Json, words: Words) -> Result<Vec<Draft>, ServerError> {
    let servers = if words == Words::Codex {
        servers.get("mcp_servers").unwrap_or(servers)
    } else {
        servers
    };
    let servers = servers
        .as_object()
        .ok_or_else(|| cannot("there is no list of servers in it"))?;
    let draft = |(name, entry): (&String, &Json)| {
        let entry = words.read(name, &without_questions(entry), Switch::None);
        let link = entry.link.map_err(|why| {
            let name = if name.is_empty() { "the server" } else { name };
            cannot(&format!("{name}: {why}"))
        })?;
        Ok(Draft {
            name: Some(name.clone()).filter(|name| !name.is_empty()),
            link,
        })
    };
    servers.iter().map(draft).collect()
}

fn without_questions(entry: &Json) -> Json {
    match entry {
        Json::String(text) => {
            let variable = |found: &regex::Captures<'_>| format!("${{{}}}", to_variable(&found[1]));
            ASKED.replace_all(text, variable).into_owned().into()
        }
        Json::Array(items) => items.iter().map(without_questions).collect(),
        Json::Object(map) => {
            let inner = |(key, value): (&String, &Json)| (key.clone(), without_questions(value));
            Json::Object(map.iter().map(inner).collect())
        }
        other => other.clone(),
    }
}

/// `API_KEY` for `api-key`.
fn to_variable(text: &str) -> String {
    let usable = |c: char| {
        if c.is_ascii_alphanumeric() {
            c.to_ascii_uppercase()
        } else {
            '_'
        }
    };
    let name: String = text.chars().map(usable).collect();
    if is_variable_name(&name) {
        name
    } else {
        format!("_{name}")
    }
}

fn fill_blanks(link: &mut Link) {
    match link {
        Link::Local { env, .. } => {
            for (name, value) in env {
                if BLANK.is_match(value.expose()) && is_variable_name(name) {
                    *value = Value::variable(name);
                }
            }
        }
        Link::Http { headers, .. } | Link::Sse { headers, .. } => {
            for (name, value) in headers {
                let text = value.expose();
                let (start, key) = match text.split_once(' ') {
                    Some((scheme, key)) if name.eq_ignore_ascii_case("authorization") => {
                        (format!("{scheme} "), key)
                    }
                    _ => (String::new(), text),
                };
                if BLANK.is_match(key) {
                    let inner = key.trim_matches(|c: char| "<>[]".contains(c));
                    let known = if inner.chars().any(char::is_alphanumeric) && inner != key {
                        to_variable(inner)
                    } else {
                        to_variable(name)
                    };
                    *value = Value::new(format!("{start}${{{known}}}"));
                }
            }
        }
    }
}

/// `KEY=value npx -y package`, as in a terminal. Anything a shell would do
/// with it, such as joining two commands, is refused.
fn command(text: &str) -> Result<Draft, ServerError> {
    let mut words = split(text.strip_prefix("$ ").unwrap_or(text))?.into_iter();
    let mut env = BTreeMap::new();
    let command = loop {
        let word = words
            .next()
            .ok_or_else(|| cannot("there is no command in it"))?;
        match word.split_once('=') {
            Some((name, value)) if is_variable_name(name) => {
                env.insert(name.to_string(), Value::new(value));
            }
            _ => break word,
        }
    };
    let link = Link::Local {
        command,
        args: words.collect(),
        env,
        cwd: None,
    };
    Ok(Draft { name: None, link })
}

fn split(text: &str) -> Result<Vec<String>, ServerError> {
    let mut words: Vec<String> = Vec::new();
    let mut word: Option<String> = None;
    let mut quote = None;
    for c in text.replace("\\\n", " ").replace("\\\r\n", " ").chars() {
        match (quote, c) {
            (Some(open), _) if c == open => quote = None,
            (Some(_), _) => word.get_or_insert_default().push(c),
            (None, '"' | '\'') => {
                quote = Some(c);
                word.get_or_insert_default();
            }
            (None, '|' | ';' | '&' | '>' | '<' | '`' | '\n') => {
                return Err(cannot("only one plain command can be added"));
            }
            (None, _) if c.is_whitespace() => words.extend(word.take()),
            (None, _) => word.get_or_insert_default().push(c),
        }
    }
    if quote.is_some() {
        return Err(cannot("a quote in the command is not closed"));
    }
    words.extend(word);
    Ok(words)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(text: &str) -> Draft {
        let mut drafts = understand(text).unwrap();
        assert_eq!(drafts.len(), 1, "{drafts:?}");
        drafts.remove(0)
    }

    fn values(draft: &Draft) -> Vec<&str> {
        draft.link.values().map(Value::expose).collect()
    }

    #[test]
    fn understands_what_instructions_have() {
        let settings = r#"{
            // from a README
            "mcpServers": { "brave": { "command": "npx", "args": ["-y", "b"], "env": { "BRAVE_KEY": "YOUR_API_KEY_HERE", "MODE": "fast" }, }, },
        }"#;
        let draft = one(settings);
        assert_eq!(draft.name.as_deref(), Some("brave"));
        assert_eq!(draft.link.shown(), "npx -y b");
        assert_eq!(values(&draft), ["${BRAVE_KEY}", "fast"]);

        let part = r#""gh": {"type": "http", "url": "https://a.b/mcp", "headers": {"Authorization": "Bearer ${input:github-pat}"}},"#;
        let draft = one(part);
        assert_eq!(draft.name.as_deref(), Some("gh"));
        assert_eq!(values(&draft), ["Bearer ${GITHUB_PAT}"]);

        let draft =
            one(r#"{"url": "https://a.b/sse", "type": "sse", "headers": {"X-Key": "<api key>"}}"#);
        assert_eq!(draft.name, None);
        assert!(matches!(draft.link, Link::Sse { .. }));
        assert_eq!(values(&draft), ["${API_KEY}"]);

        let open = r#"{"mcp": {"a": {"type": "local", "command": ["node", "x.js"], "environment": {"K": "{env:K}"}}}}"#;
        assert_eq!(values(&one(open)), ["${K}"]);
        let code = r#"{"servers": {"a": {"command": "uvx", "env": {"K": "${env:K}"}}, "b": {"url": "https://b.c"}}}"#;
        assert_eq!(understand(code).unwrap().len(), 2);
        let codex = "[mcp_servers.docs]\ncommand = \"npx\"\nenv_vars = [\"TOKEN\"]";
        assert_eq!(values(&one(codex)), ["${TOKEN}"]);
        assert_eq!(one("https://a.b/mcp").link.shown(), "https://a.b/mcp");
    }

    #[test]
    fn commands_are_split_as_in_a_terminal_but_never_joined() {
        let draft = one("$ API_KEY=abc docker run -i --rm 'a b' \"\" x=y");
        assert_eq!(draft.link.shown(), "docker run -i --rm \"a b\" \"\" x=y");
        assert_eq!(values(&draft), ["abc"]);
        for text in [
            "",
            "npx a && rm b",
            "npx a | sh",
            "npx \"a",
            "{",
            "K=v",
            "{\"a\": 1}",
            "https://a.b c",
        ] {
            assert!(understand(text).is_err(), "{text}");
        }
    }
}

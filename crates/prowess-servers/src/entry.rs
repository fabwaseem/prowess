// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! One server in an agent's own words, and back.

use crate::store::Switch;
use crate::style::{Sign, Style, Variables, Words};
use crate::value::{is_variable_name, references};
use crate::{Link, Value};
use regex::Regex;
use serde::Serialize;
use serde_json::{Map, Value as Json, json};
use std::collections::BTreeMap;
use std::sync::LazyLock;

/// A server as an agent has it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entry {
    pub name: String,
    /// Why not, if Prowess does not understand it.
    pub link: Result<Link, String>,
    pub enabled: bool,
    /// The agent uses its tools without asking.
    pub unasked: bool,
    /// Settings that other agents have no word for, by name.
    pub other: Vec<String>,
}

impl Entry {
    /// One that no agent has yet.
    pub fn of(name: &str, link: &Link) -> Self {
        Self {
            name: name.into(),
            link: Ok(link.clone()),
            enabled: true,
            unasked: false,
            other: Vec::new(),
        }
    }
}

/// `$NAME`, which Copilot and Gemini read like `${NAME}`.
static BARE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\$([A-Za-z_][A-Za-z0-9_]*)").expect("a valid pattern"));

impl Words {
    pub(crate) fn read(self, name: &str, entry: &Json, switch: Switch) -> Entry {
        let empty = Map::new();
        let map = entry.as_object();
        let link = match map {
            None => Err("it is not a table".into()),
            Some(_) if self.has_own_signs(entry) => {
                Err("it uses placeholders that only this agent knows".into())
            }
            Some(map) => self.link(map),
        };
        let map = map.unwrap_or(&empty);
        let flag = |key: &str| map.get(key).and_then(Json::as_bool);
        let off = match switch {
            Switch::Key(key, off) => flag(key) == Some(off),
            Switch::None => false,
        };
        // OpenCode's newer format turns the key around.
        let off = off || (self == Self::OpenCode && flag("disabled") == Some(true));
        let listed = |key: &str| {
            let list = map.get(key).and_then(Json::as_array);
            list.is_some_and(|list| !list.is_empty())
        };
        let unasked = flag("trust") == Some(true)
            || listed("autoApprove")
            || map
                .get("default_tools_approval_mode")
                .and_then(Json::as_str)
                == Some("approve");
        let other = map.keys().filter(|key| !self.knows(key)).cloned();
        Entry {
            name: name.into(),
            link,
            enabled: !off,
            unasked,
            other: other.collect(),
        }
    }

    fn knows(self, key: &str) -> bool {
        const SHARED: &[&str] = &[
            "type", "command", "args", "env", "cwd", "url", "headers", "enabled", "disabled",
        ];
        let style = self.style();
        let kinds = [style.local, style.http.1, style.sse.and_then(|sse| sse.1)];
        SHARED.contains(&key)
            || [style.command, style.env, style.http.0].contains(&key)
            || kinds.into_iter().flatten().any(|(own, _)| own == key)
            || style.own.contains(&key)
    }

    fn link(self, map: &Map<String, Json>) -> Result<Link, String> {
        let text = |key: &str| map.get(key).and_then(Json::as_str).map(String::from);
        let list = |key: &str| -> Result<Vec<String>, String> {
            let Some(items) = map.get(key) else {
                return Ok(Vec::new());
            };
            let items = items.as_array().ok_or(format!("`{key}` is not a list"))?;
            let text = |item: &Json| item.as_str().map(String::from);
            let all: Option<Vec<String>> = items.iter().map(text).collect();
            all.ok_or(format!("`{key}` holds something other than text"))
        };
        let values = |key: &str| -> BTreeMap<String, Value> {
            let table = map.get(key).and_then(Json::as_object);
            let value = |(name, value): (&String, &Json)| {
                let text = value
                    .as_str()
                    .map_or_else(|| value.to_string(), String::from);
                (name.clone(), Value::new(self.neutral(&text)))
            };
            table.into_iter().flatten().map(value).collect()
        };
        let neutral = |text: String| self.neutral(&text);
        let style = self.style();
        if map.contains_key(style.command) {
            let mut args: Vec<String> = Vec::new();
            let command = if self == Self::OpenCode {
                let mut words = list("command")?.into_iter().map(neutral);
                let first = words.next().ok_or("`command` is empty")?;
                args.extend(words);
                first
            } else {
                args.extend(list("args")?.into_iter().map(neutral));
                let odd = || format!("`{}` is not text", style.command);
                neutral(text(style.command).ok_or_else(odd)?)
            };
            let mut env = values(style.env);
            for name in list("env_vars")?.into_iter().chain(list("env_keys")?) {
                env.insert(name.clone(), Value::variable(&name));
            }
            return Ok(Link::Local {
                command,
                args,
                env,
                cwd: text("cwd"),
            });
        }
        // Its own word for the newer protocol, if there is one.
        let modern = text("httpUrl").filter(|_| style.knows("httpUrl"));
        let is_modern = modern.is_some();
        let url = modern.or_else(|| text(style.http.0));
        let url = url.or_else(|| text("url")).or_else(|| text("serverUrl"));
        let url = neutral(url.ok_or("it has neither a command nor an address")?);
        let headers = if self == Self::Codex {
            let mut headers = values("http_headers");
            let named = map.get("env_http_headers").and_then(Json::as_object);
            for (header, name) in named.into_iter().flatten() {
                if let Some(name) = name.as_str() {
                    headers.insert(header.clone(), Value::variable(name));
                }
            }
            if let Some(name) = text("bearer_token_env_var") {
                let bearer = Value::new(format!("Bearer ${{{name}}}"));
                headers.insert("Authorization".into(), bearer);
            }
            headers
        } else {
            values("headers")
        };
        let sse = match text("type").or_else(|| text("transport")).as_deref() {
            Some("sse") => true,
            Some("ws") => return Err("it uses WebSockets".into()),
            None => style.old_by_default && !is_modern,
            Some(_) => false,
        };
        Ok(if sse {
            Link::Sse { url, headers }
        } else {
            Link::Http { url, headers }
        })
    }

    /// Such as `${workspaceFolder}`, which would mean a variable elsewhere.
    fn has_own_signs(self, entry: &Json) -> bool {
        match entry {
            Json::String(text) => match self {
                Self::OpenCode => text.contains("{file:"),
                _ if self.style().sign == Sign::Env => {
                    let mut opened = text.split("${").skip(1);
                    opened.any(|rest| !rest.starts_with("env:"))
                }
                _ => false,
            },
            Json::Array(items) => items.iter().any(|item| self.has_own_signs(item)),
            Json::Object(map) => map.values().any(|item| self.has_own_signs(item)),
            _ => false,
        }
    }

    /// From the agent's way of naming variables to `${NAME}`.
    fn neutral(self, text: &str) -> String {
        match self.style().sign {
            _ if self == Self::OpenCode => rename(text, "{env:", "}", "${", "}"),
            Sign::Bare => BARE.replace_all(text, "$${$1}").into_owned(),
            Sign::Env => rename(text, "${env:", "}", "${", "}"),
            Sign::Braces => text.into(),
        }
    }

    fn native(self, text: &str) -> String {
        match self.style().sign {
            _ if self == Self::OpenCode => rename(text, "${", "}", "{env:", "}"),
            Sign::Env => rename(text, "${", "}", "${env:", "}"),
            _ => text.into(),
        }
    }

    /// The entry for a server in the agent's own words, or why the agent
    /// cannot have it.
    pub(crate) fn write(self, link: &Link) -> Result<Json, String> {
        match self {
            Self::Codex => return codex(link),
            Self::OpenCode => return Ok(self.opencode(link)),
            _ => {}
        }
        let style = self.style();
        style.check(link)?;
        let mut entry = Map::new();
        let mut say = |kind: Option<(&str, &str)>| {
            if let Some((key, word)) = kind {
                entry.insert(key.into(), word.into());
            }
        };
        match link {
            Link::Local {
                command,
                args,
                env,
                cwd,
            } => {
                say(style.local);
                entry.insert(style.command.into(), self.native(command).into());
                entry.insert("args".into(), self.all(args).into());
                let mut env = env.clone();
                if self == Self::Goose {
                    let handed_on = goose_keys(&mut env)?;
                    if !handed_on.is_empty() {
                        entry.insert("env_keys".into(), json!(handed_on));
                    }
                }
                if !env.is_empty() {
                    entry.insert(style.env.into(), self.values(&env));
                }
                if let Some(cwd) = cwd {
                    entry.insert("cwd".into(), cwd.as_str().into());
                }
            }
            Link::Http { url, headers } | Link::Sse { url, headers } => {
                let (key, kind) = match (link, style.sse) {
                    (Link::Sse { .. }, Some(sse)) => sse,
                    (Link::Sse { .. }, None) => return Err(NO_SSE.into()),
                    _ => style.http,
                };
                say(kind);
                entry.insert(key.into(), self.native(url).into());
                if !headers.is_empty() {
                    entry.insert("headers".into(), self.values(headers));
                }
                // It replaces only names that it was told about.
                let names = link.variables();
                if self == Self::Goose && !names.is_empty() {
                    entry.insert("env_keys".into(), json!(names));
                }
            }
        }
        if self == Self::Goose {
            entry.insert("enabled".into(), true.into());
        }
        if self == Self::Copilot {
            entry.insert("tools".into(), json!(["*"]));
        }
        Ok(entry.into())
    }

    fn all(self, words: &[String]) -> Vec<Json> {
        let own = |word: &String| Json::String(self.native(word));
        words.iter().map(own).collect()
    }

    fn values(self, values: &BTreeMap<String, Value>) -> Json {
        let own = |(name, value): (&String, &Value)| {
            (name.clone(), Json::String(self.native(value.expose())))
        };
        Json::Object(values.iter().map(own).collect())
    }

    fn opencode(self, link: &Link) -> Json {
        let mut entry = Map::new();
        match link {
            Link::Local {
                command,
                args,
                env,
                cwd,
            } => {
                let mut words = self.all(std::slice::from_ref(command));
                words.extend(self.all(args));
                entry.insert("type".into(), "local".into());
                entry.insert("command".into(), words.into());
                if !env.is_empty() {
                    entry.insert("environment".into(), self.values(env));
                }
                if let Some(cwd) = cwd {
                    entry.insert("cwd".into(), cwd.as_str().into());
                }
            }
            Link::Http { url, headers } | Link::Sse { url, headers } => {
                entry.insert("type".into(), "remote".into());
                entry.insert("url".into(), self.native(url).into());
                if !headers.is_empty() {
                    entry.insert("headers".into(), self.values(headers));
                }
            }
        }
        entry.into()
    }
}

const NO_SSE: &str = "it does not speak the older protocol (SSE)";

impl Style {
    fn knows(&self, key: &str) -> bool {
        self.http.0 == key || self.own.contains(&key)
    }

    /// Whether the agent can start this one as it is meant.
    fn check(&self, link: &Link) -> Result<(), String> {
        let place = match link {
            Link::Http { .. } | Link::Sse { .. } if !self.remote => {
                return Err(
                    "its file takes only programs. Add a website in its settings, under Connectors"
                        .into(),
                );
            }
            Link::Local { cwd: Some(_), .. } if !self.cwd => {
                return Err("it cannot start a server in a folder of its own".into());
            }
            Link::Local { command, args, .. } => {
                let mut words = args.iter().chain([command]);
                words.any(|word| !references(word).is_empty())
            }
            Link::Http { url, .. } | Link::Sse { url, .. } => !references(url).is_empty(),
        };
        let fits = match self.variables {
            Variables::Everywhere => true,
            Variables::Values => !place,
            Variables::Never => link.variables().is_empty(),
        };
        if fits {
            return Ok(());
        }
        Err(if self.variables == Variables::Never {
            "it does not read variables, so the server would get the name instead of the key".into()
        } else {
            "it cannot read a variable inside the command or the address".into()
        })
    }
}

/// Goose hands variables on by their name only. Takes those out of `env`.
fn goose_keys(env: &mut BTreeMap<String, Value>) -> Result<Vec<String>, String> {
    let own =
        |(name, value): (&String, &Value)| (*value == Value::variable(name)).then(|| name.clone());
    let keys: Vec<String> = env.iter().filter_map(own).collect();
    env.retain(|name, _| !keys.contains(name));
    match env.iter().find(|(_, value)| !value.variables().is_empty()) {
        Some((name, _)) => Err(only_own_name(name)),
        None => Ok(keys),
    }
}

fn only_own_name(name: &str) -> String {
    format!("it can only hand on `{name}` under its own name")
}

/// Codex takes values as they are, and has separate keys for variables.
fn codex(link: &Link) -> Result<Json, String> {
    let cannot = |place: &str| format!("it cannot read a variable inside {place}");
    let mut entry = Map::new();
    match link {
        Link::Local {
            command,
            args,
            env,
            cwd,
        } => {
            let words = args.iter().chain([command]);
            if words.into_iter().any(|word| !references(word).is_empty()) {
                return Err(cannot("the command"));
            }
            entry.insert("command".into(), command.as_str().into());
            entry.insert("args".into(), json!(args));
            let mut handed_on = Vec::new();
            let mut fixed = Map::new();
            for (name, value) in env {
                if *value == Value::variable(name) {
                    handed_on.push(name.as_str());
                } else if value.variables().is_empty() {
                    fixed.insert(name.clone(), value.expose().into());
                } else {
                    return Err(only_own_name(name));
                }
            }
            if !fixed.is_empty() {
                entry.insert("env".into(), fixed.into());
            }
            if !handed_on.is_empty() {
                entry.insert("env_vars".into(), json!(handed_on));
            }
            if let Some(cwd) = cwd {
                entry.insert("cwd".into(), cwd.as_str().into());
            }
        }
        Link::Sse { .. } => return Err(NO_SSE.into()),
        Link::Http { url, headers } => {
            if !references(url).is_empty() {
                return Err(cannot("an address"));
            }
            entry.insert("url".into(), url.as_str().into());
            let (mut fixed, mut named) = (Map::new(), Map::new());
            for (header, value) in headers {
                let text = value.expose();
                let whole = |text: &str| {
                    let name = text.strip_prefix("${")?.strip_suffix('}')?;
                    is_variable_name(name).then(|| name.to_string())
                };
                let bearer = text.strip_prefix("Bearer ").and_then(whole);
                if value.variables().is_empty() {
                    fixed.insert(header.clone(), text.into());
                } else if let Some(name) = whole(text) {
                    named.insert(header.clone(), name.into());
                } else if let (true, Some(name)) =
                    (header.eq_ignore_ascii_case("authorization"), bearer)
                {
                    entry.insert("bearer_token_env_var".into(), name.into());
                } else {
                    return Err(cannot("a longer header"));
                }
            }
            if !fixed.is_empty() {
                entry.insert("http_headers".into(), fixed.into());
            }
            if !named.is_empty() {
                entry.insert("env_http_headers".into(), named.into());
            }
        }
    }
    Ok(entry.into())
}

/// Changes how variables are written: `from NAME to`. Other uses of the same
/// signs, such as `${workspaceFolder}` with a default, stay as they are.
fn rename(text: &str, open: &str, close: &str, new_open: &str, new_close: &str) -> String {
    let mut result = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once(open) {
        result.push_str(before);
        match after.split_once(close) {
            Some((name, behind)) if is_variable_name(name) => {
                result.push_str(&format!("{new_open}{name}{new_close}"));
                rest = behind;
            }
            _ => {
                result.push_str(open);
                rest = after;
            }
        }
    }
    result + rest
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::STORES;

    fn values(given: &[(&str, &str)]) -> BTreeMap<String, Value> {
        let own = |(name, value): &(&str, &str)| ((*name).into(), Value::new(*value));
        given.iter().map(own).collect()
    }

    fn local() -> Link {
        Link::Local {
            command: "npx".into(),
            args: vec!["-y".into(), "@a/b@1.0.0".into()],
            env: values(&[("TOKEN", "${TOKEN}"), ("MODE", "fast")]),
            cwd: None,
        }
    }

    fn remote() -> Link {
        Link::Http {
            url: "https://x.invalid/mcp".into(),
            headers: values(&[("Authorization", "Bearer ${KEY}"), ("X-Team", "a")]),
        }
    }

    fn plain(mut link: Link) -> Link {
        match &mut link {
            Link::Local { env: values, .. }
            | Link::Http {
                headers: values, ..
            }
            | Link::Sse {
                headers: values, ..
            } => {
                for value in values.values_mut() {
                    *value = Value::new("fixed");
                }
            }
        }
        link
    }

    #[test]
    fn every_agent_gets_back_what_was_written() {
        for store in STORES {
            let fixed = [plain(local()), plain(remote())];
            for link in [local(), remote()].into_iter().chain(fixed) {
                let entry = match store.words.write(&link) {
                    Ok(entry) => entry,
                    Err(why) => {
                        let style = store.words.style();
                        if !style.remote && !matches!(link, Link::Local { .. }) {
                            assert!(why.contains("only programs"), "{}: {why}", store.agent);
                            continue;
                        }
                        // Else only because of the variables.
                        assert_eq!(style.variables, Variables::Never, "{}: {why}", store.agent);
                        assert!(!link.variables().is_empty(), "{}: {why}", store.agent);
                        continue;
                    }
                };
                let read = store.words.read("a", &entry, store.switch);
                assert_eq!(read.link.as_ref(), Ok(&link), "{}: {entry}", store.agent);
                assert!(read.enabled && !read.unasked);
                let rest: &[&str] = if store.words == Words::Copilot {
                    &["tools"]
                } else {
                    &[]
                };
                assert_eq!(read.other, rest, "{}", store.agent);
            }
        }
    }

    #[test]
    fn each_agent_has_its_own_words() {
        let words = |words: Words, link: &Link| words.write(link).expect("can be written");
        let entry = words(Words::OpenCode, &local());
        assert_eq!(entry["command"], json!(["npx", "-y", "@a/b@1.0.0"]));
        assert_eq!(entry["environment"]["TOKEN"], "{env:TOKEN}");
        let entry = words(Words::Codex, &local());
        assert_eq!(entry["env_vars"], json!(["TOKEN"]));
        assert_eq!(entry["env"], json!({"MODE": "fast"}));
        let entry = words(Words::Codex, &remote());
        assert_eq!(entry["bearer_token_env_var"], "KEY");
        assert_eq!(words(Words::Cline, &remote())["type"], "streamableHttp");
        assert_eq!(words(Words::MiniMax, &remote())["type"], "streamable-http");
        assert_eq!(words(Words::Devin, &remote())["transport"], "http");
        assert_eq!(words(Words::Claude, &remote())["type"], "http");
        assert_eq!(words(Words::Cursor, &remote()).get("type"), None);
        let entry = words(Words::Goose, &local());
        assert_eq!(
            (&entry["cmd"], &entry["enabled"]),
            (&json!("npx"), &json!(true))
        );
        assert_eq!(entry["env_keys"], json!(["TOKEN"]));
        assert_eq!(entry["envs"], json!({"MODE": "fast"}));
        let entry = words(Words::Goose, &remote());
        assert_eq!(
            (&entry["type"], &entry["env_keys"]),
            (&json!("streamable_http"), &json!(["KEY"]))
        );
        assert!(words(Words::Qwen, &remote())["httpUrl"].is_string());
        assert_eq!(
            words(Words::OpenClaw, &remote())["transport"],
            "streamable-http"
        );
        assert!(words(Words::Antigravity, &plain(remote()))["serverUrl"].is_string());
    }

    #[test]
    fn says_what_an_agent_cannot_do() {
        let renamed = Link::Local {
            command: "a".into(),
            args: Vec::new(),
            env: values(&[("TOKEN", "${OTHER}")]),
            cwd: None,
        };
        assert!(Words::Codex.write(&renamed).is_err());
        assert!(Words::Claude.write(&renamed).is_ok());
        let old = Link::Sse {
            url: "https://x.invalid".into(),
            headers: BTreeMap::new(),
        };
        assert!(Words::Codex.write(&old).is_err());
        assert!(Words::Goose.write(&old).is_err() && Words::Goose.write(&renamed).is_err());
        // The server would get the text `${TOKEN}` as its key.
        assert!(Words::Kimi.write(&renamed).is_err());
        assert_eq!(
            Words::Qwen.write(&old).expect("known")["url"],
            "https://x.invalid"
        );
    }

    #[test]
    fn reads_entries_that_people_wrote() {
        let read =
            |words: Words, entry: Json| words.read("a", &entry, Switch::Key("disabled", true));
        let gemini = read(
            Words::Gemini,
            json!({"httpUrl": "https://x.invalid", "trust": true}),
        );
        assert!(gemini.unasked && matches!(gemini.link, Ok(Link::Http { .. })));
        let cline = read(
            Words::Cline,
            json!({"url": "https://x.invalid", "disabled": true}),
        );
        assert!(!cline.enabled && matches!(cline.link, Ok(Link::Sse { .. })));
        let http = json!({"type": "http", "url": "https://x.invalid"});
        assert!(matches!(
            read(Words::MiniMax, http).link,
            Ok(Link::Http { .. })
        ));
        assert!(read(Words::Claude, json!({"args": []})).link.is_err());
        assert!(read(Words::Claude, json!("x")).link.is_err());
        let bare = read(Words::Gemini, json!({"command": "a", "env": {"K": "$KEY"}}));
        assert!(matches!(bare.link, Ok(Link::Local { env, .. }) if env["K"].expose() == "${KEY}"));
        assert!(
            read(Words::Cursor, json!({"command": "${workspaceFolder}/a"}))
                .link
                .is_err()
        );
        let odd = read(Words::Claude, json!({"command": "a", "timeout": 5}));
        assert_eq!(odd.other, ["timeout"]);
    }
}

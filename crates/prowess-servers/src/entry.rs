//! One server in an agent's own words, and back.

use crate::store::{Switch, Words};
use crate::value::is_variable_name;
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
        let unasked = match self {
            Self::Gemini => flag("trust") == Some(true),
            Self::Cline => listed("autoApprove"),
            Self::Codex => {
                let mode = map.get("default_tools_approval_mode");
                mode.and_then(Json::as_str) == Some("approve")
            }
            _ => false,
        };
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
        let own: &[&str] = match self {
            Self::Codex => &[
                "env_vars",
                "bearer_token_env_var",
                "http_headers",
                "env_http_headers",
            ],
            Self::OpenCode => &["environment"],
            Self::Devin => &["transport", "serverUrl"],
            Self::Gemini => &["httpUrl"],
            _ => &[],
        };
        SHARED.contains(&key) || own.contains(&key)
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
        let command = map.get("command").filter(|_| self != Self::OpenCode);
        let is_local = command.is_some() || (self == Self::OpenCode && map.contains_key("command"));
        if is_local {
            let mut args: Vec<String> = Vec::new();
            let command = if self == Self::OpenCode {
                let mut words = list("command")?.into_iter().map(neutral);
                let first = words.next().ok_or("`command` is empty")?;
                args.extend(words);
                first
            } else {
                args.extend(list("args")?.into_iter().map(neutral));
                neutral(text("command").ok_or("`command` is not text")?)
            };
            let key = if self == Self::OpenCode {
                "environment"
            } else {
                "env"
            };
            let mut env = values(key);
            for name in list("env_vars").unwrap_or_default() {
                env.insert(name.clone(), Value::variable(&name));
            }
            return Ok(Link::Local {
                command,
                args,
                env,
                cwd: text("cwd"),
            });
        }
        let modern = text("httpUrl").filter(|_| self == Self::Gemini);
        let url = modern.clone().or_else(|| text("url"));
        let url = url.or_else(|| text("serverUrl"));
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
        let kind = text(if self == Self::Devin {
            "transport"
        } else {
            "type"
        });
        let sse = match kind.as_deref() {
            Some("sse") => true,
            Some("ws") => return Err("it uses WebSockets".into()),
            // Cline's own default.
            None => self == Self::Cline,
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
                Self::Cline | Self::Devin | Self::Cursor => {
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
        let (open, close) = match self {
            Self::Copilot | Self::Gemini => return BARE.replace_all(text, "$${$1}").into_owned(),
            Self::OpenCode => ("{env:", "}"),
            Self::Cline | Self::Devin | Self::Cursor => ("${env:", "}"),
            _ => return text.into(),
        };
        rename(text, open, close, "${", "}")
    }

    fn native(self, text: &str) -> String {
        match self {
            Self::OpenCode => rename(text, "${", "}", "{env:", "}"),
            Self::Cline | Self::Devin | Self::Cursor => rename(text, "${", "}", "${env:", "}"),
            _ => text.into(),
        }
    }

    /// The entry for a server in the agent's own words, or why the agent
    /// cannot have it.
    pub(crate) fn write(self, link: &Link) -> Result<Json, String> {
        if self == Self::Codex {
            return codex(link);
        }
        let values = |values: &BTreeMap<String, Value>| -> Json {
            let own = |(name, value): (&String, &Value)| {
                (name.clone(), Json::String(self.native(value.expose())))
            };
            Json::Object(values.iter().map(own).collect())
        };
        let mut entry = Map::new();
        match link {
            Link::Local {
                command,
                args,
                env,
                cwd,
            } => {
                let words = |words: &[String]| -> Vec<Json> {
                    let own = |word: &String| Json::String(self.native(word));
                    words.iter().map(own).collect()
                };
                if self == Self::OpenCode {
                    let mut all = words(std::slice::from_ref(command));
                    all.extend(words(args));
                    entry.insert("type".into(), "local".into());
                    entry.insert("command".into(), all.into());
                } else {
                    if matches!(self, Self::Claude | Self::Copilot | Self::Cursor) {
                        entry.insert("type".into(), "stdio".into());
                    }
                    entry.insert("command".into(), self.native(command).into());
                    entry.insert("args".into(), words(args).into());
                }
                if !env.is_empty() {
                    let key = if self == Self::OpenCode {
                        "environment"
                    } else {
                        "env"
                    };
                    entry.insert(key.into(), values(env));
                }
                if let Some(cwd) = cwd {
                    if matches!(self, Self::Claude | Self::Devin | Self::Cursor) {
                        return Err("it cannot start a server in a folder of its own".into());
                    }
                    entry.insert("cwd".into(), cwd.as_str().into());
                }
            }
            Link::Http { url, headers } | Link::Sse { url, headers } => {
                let sse = matches!(link, Link::Sse { .. });
                let kind = match self {
                    Self::OpenCode => Some(("type", "remote")),
                    Self::Cursor => None,
                    Self::Devin => Some(("transport", if sse { "sse" } else { "http" })),
                    Self::Cline => Some(("type", if sse { "sse" } else { "streamableHttp" })),
                    _ => Some(("type", if sse { "sse" } else { "http" })),
                };
                if let Some((key, kind)) = kind {
                    entry.insert(key.into(), kind.into());
                }
                entry.insert("url".into(), self.native(url).into());
                if !headers.is_empty() {
                    entry.insert("headers".into(), values(headers));
                }
            }
        }
        if self == Self::Copilot {
            entry.insert("tools".into(), json!(["*"]));
        }
        Ok(entry.into())
    }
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
            if words
                .into_iter()
                .any(|word| !crate::value::references(word).is_empty())
            {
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
                    return Err(format!("it can only hand on `{name}` under its own name"));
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
        Link::Sse { .. } => return Err("it does not speak the older protocol (SSE)".into()),
        Link::Http { url, headers } => {
            if !crate::value::references(url).is_empty() {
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

    #[test]
    fn every_agent_gets_back_what_was_written() {
        for store in STORES {
            for link in [local(), remote()] {
                let entry = store.words.write(&link).expect("can be written");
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
        assert_eq!(words(Words::Devin, &remote())["transport"], "http");
        assert_eq!(words(Words::Claude, &remote())["type"], "http");
        assert_eq!(words(Words::Cursor, &remote()).get("type"), None);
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

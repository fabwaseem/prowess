// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! A server as `prowess.toml` lists it: readable, the same for every agent,
//! and without keys, because the file is shared.

use crate::{Entry, Link, Value, check};
use std::collections::BTreeMap;
use toml_edit::{Array, InlineTable, Item, TableLike, Value as Toml, value};

/// What agents accept as the name of a server.
pub fn is_server_name(name: &str) -> bool {
    let usable = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
    !name.is_empty() && name.len() <= 64 && name.chars().all(usable)
}

impl Link {
    /// Reads an address, or a table with a `command` or a `url`.
    pub fn from_toml(item: &Item) -> Result<Self, String> {
        if let Some(url) = item.as_str() {
            return Ok(Self::Http {
                url: address(url)?,
                headers: BTreeMap::new(),
            });
        }
        let table = item
            .as_table_like()
            .ok_or("it is neither an address nor a table")?;
        let known: &[&str] = if table.contains_key("command") {
            &["command", "args", "env", "cwd"]
        } else {
            &["url", "headers", "sse"]
        };
        // A misspelled key would otherwise be ignored without a word.
        if let Some((key, _)) = table.iter().find(|(key, _)| !known.contains(key)) {
            return Err(format!("`{}` does not belong there", key.escape_debug()));
        }
        if let Some(command) = text(table, "command")? {
            return Ok(Self::Local {
                command,
                args: list(table, "args")?,
                env: values(table, "env")?,
                cwd: text(table, "cwd")?,
            });
        }
        let url = text(table, "url")?.ok_or("it has neither a `command` nor a `url`")?;
        let url = address(&url)?;
        let headers = values(table, "headers")?;
        let sse = match table.get("sse") {
            Some(item) => item.as_bool().ok_or("`sse` is not true or false")?,
            None => false,
        };
        Ok(if sse {
            Self::Sse { url, headers }
        } else {
            Self::Http { url, headers }
        })
    }

    /// `None` if there is a key in it, which must not get into a shared file.
    pub fn to_toml(&self) -> Option<Item> {
        if self.has_plain_key() {
            return None;
        }
        let mut table = InlineTable::new();
        let mut put = |key: &str, value: Toml| drop(table.insert(key, value));
        let named = |values: &BTreeMap<String, Value>| -> Toml {
            let pair = |(name, value): (&String, &Value)| (name.clone(), value.expose().to_owned());
            values.iter().map(pair).collect::<InlineTable>().into()
        };
        match &*self.itself() {
            Self::Http { url, headers } if headers.is_empty() => return Some(value(url)),
            Self::Http { url, headers } | Self::Sse { url, headers } => {
                put("url", url.into());
                if !headers.is_empty() {
                    put("headers", named(headers));
                }
                if matches!(self, Self::Sse { .. }) {
                    put("sse", true.into());
                }
            }
            Self::Local {
                command,
                args,
                env,
                cwd,
            } => {
                put("command", command.into());
                if !args.is_empty() {
                    put("args", args.iter().collect::<Array>().into());
                }
                if !env.is_empty() {
                    put("env", named(env));
                }
                if let Some(cwd) = cwd {
                    put("cwd", cwd.into());
                }
            }
        }
        Some(value(table))
    }

    pub fn has_plain_key(&self) -> bool {
        let found = check(&Entry::of("", self));
        let keys = ["plain-key", "key-in-command"];
        found.iter().any(|finding| keys.contains(&finding.rule))
    }
}

fn address(url: &str) -> Result<String, String> {
    let is_web = url.starts_with("https://") || url.starts_with("http://");
    if !is_web || url.contains(char::is_whitespace) {
        return Err("the address has to start with https:// and have no spaces".into());
    }
    Ok(url.into())
}

fn text(table: &dyn TableLike, key: &str) -> Result<Option<String>, String> {
    let read = |item: &Item| item.as_str().map(String::from);
    let item = table.get(key);
    item.map(|item| read(item).ok_or_else(|| format!("`{key}` is not text")))
        .transpose()
}

fn list(table: &dyn TableLike, key: &str) -> Result<Vec<String>, String> {
    let Some(item) = table.get(key) else {
        return Ok(Vec::new());
    };
    let words = item.as_array().and_then(|list| {
        let word = |word: &Toml| word.as_str().map(String::from);
        list.iter().map(word).collect()
    });
    words.ok_or_else(|| format!("`{key}` is not a list of texts"))
}

fn values(table: &dyn TableLike, key: &str) -> Result<BTreeMap<String, Value>, String> {
    let Some(item) = table.get(key) else {
        return Ok(BTreeMap::new());
    };
    let named = item.as_table_like().and_then(|table| {
        let pair =
            |(name, item): (&str, &Item)| Some((name.to_string(), Value::new(item.as_str()?)));
        table.iter().map(pair).collect()
    });
    // Without the value: it may be a password.
    named.ok_or_else(|| format!("`{key}` is not a table of texts"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use toml_edit::DocumentMut;

    fn read(text: &str) -> Result<Link, String> {
        let document: DocumentMut = text.parse().expect("TOML");
        Link::from_toml(&document["x"])
    }

    #[test]
    fn what_is_written_is_read_again() {
        for text in [
            r#"x = "https://mcp.example.com/mcp""#,
            r#"x = { url = "https://a.example/sse", headers = { Authorization = "Bearer ${TOKEN}" }, sse = true }"#,
            r#"x = { command = "npx", args = ["-y", "a@1.0.0"], env = { LEVEL = "debug" }, cwd = "tools" }"#,
        ] {
            let link = read(text).expect("understood");
            let written = link.to_toml().expect("no key in it");
            assert_eq!(format!("x = {}", written.to_string().trim()), text);
        }
    }

    #[test]
    fn keys_do_not_get_into_the_file() {
        for text in [
            r#"x = { command = "a", env = { API_KEY = "hunter2hunter2" } }"#,
            r#"x = "https://a.example/mcp?token=hunter2hunter2""#,
        ] {
            assert!(read(text).expect("understood").to_toml().is_none());
        }
    }

    #[test]
    fn mistakes_are_reported_without_values() {
        for text in [
            "x = 1",
            "x = {}",
            r#"x = "ftp://a""#,
            r#"x = { command = "a", url = "https://a" }"#,
            r#"x = { command = "a", arguments = [] }"#,
            r#"x = { command = "a", args = [1] }"#,
            r#"x = { command = "a", env = { A = 77441 } }"#,
        ] {
            let error = read(text).expect_err(text);
            assert!(!error.contains("77441"));
        }
    }
}

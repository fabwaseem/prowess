// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! MCP servers: programs and websites that give agents more tools. This crate
//! knows how to describe one, where to find them, and how each agent stores
//! them. Only [`Trial::run`] starts one, and a person has to have agreed.

mod carry;
mod check;
mod entry;
mod file;
mod guard;
mod identity;
mod paste;
mod registry;
mod store;
mod style;
mod trial;
mod upkeep;
mod value;
mod wanted;
mod yaml;

pub use check::{Finding, check, covered};
pub use entry::Entry;
pub use file::{File, Raw};
pub use guard::{Guarded, WITH_KEYS, own_programs};
pub use paste::{Draft, understand};
pub use registry::{Field, Offer, Registry, Status, Way, WayKind, short_name};
pub use store::{STORES, Store, store, stores, variables};
pub use trial::{ServedSkill, Setting, Tool, Trial, Trouble};
pub use upkeep::{Index, Indexes, Release, State, Upkeep};
pub use value::Value;
pub use wanted::is_server_name;

use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use thiserror::Error;

/// How an agent reaches a server.
///
/// Printing or serialising one covers keys, also those in a command.
#[derive(Clone, PartialEq, Eq)]
pub enum Link {
    /// A program that the agent starts.
    Local {
        command: String,
        args: Vec<String>,
        env: BTreeMap<String, Value>,
        cwd: Option<String>,
    },
    /// Streamable HTTP.
    Http {
        url: String,
        headers: BTreeMap<String, Value>,
    },
    /// The older protocol with server-sent events.
    Sse {
        url: String,
        headers: BTreeMap<String, Value>,
    },
}

impl fmt::Debug for Link {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let values = match self {
            Self::Local { env, .. } => env,
            Self::Http { headers, .. } | Self::Sse { headers, .. } => headers,
        };
        write!(f, "{} {values:?}", self.shown())
    }
}

impl Serialize for Link {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        match self {
            Self::Local {
                command,
                args,
                env,
                cwd,
            } => {
                map.serialize_entry("kind", "local")?;
                map.serialize_entry("command", &covered(command))?;
                let args: Vec<String> = args.iter().map(|arg| covered(arg)).collect();
                map.serialize_entry("args", &args)?;
                map.serialize_entry("env", env)?;
                map.serialize_entry("cwd", cwd)?;
            }
            Self::Http { url, headers } | Self::Sse { url, headers } => {
                let sse = matches!(self, Self::Sse { .. });
                map.serialize_entry("kind", if sse { "sse" } else { "http" })?;
                map.serialize_entry("url", &covered(url))?;
                map.serialize_entry("headers", headers)?;
            }
        }
        map.end()
    }
}

impl Link {
    /// The whole command or address, as far as it may be shown. Words with
    /// spaces are quoted, for people and not for a shell.
    pub fn shown(&self) -> String {
        match self {
            Self::Local { command, args, .. } => {
                let quoted = |word: &String| {
                    if word.is_empty() || word.contains(char::is_whitespace) {
                        format!("\"{word}\"")
                    } else {
                        word.clone()
                    }
                };
                let words: Vec<String> = [command].into_iter().chain(args).map(quoted).collect();
                covered(&words.join(" "))
            }
            Self::Http { url, .. } | Self::Sse { url, .. } => covered(url),
        }
    }

    /// Environment variables that it needs, in order and once each.
    pub fn variables(&self) -> BTreeSet<&str> {
        let words: Vec<&String> = match self {
            Self::Local { command, args, .. } => [command].into_iter().chain(args).collect(),
            Self::Http { url, .. } | Self::Sse { url, .. } => vec![url],
        };
        let of_words = words.into_iter().flat_map(|word| value::references(word));
        of_words
            .chain(self.values().flat_map(Value::variables))
            .collect()
    }

    /// A short name for one that has none: `linear` for
    /// `https://mcp.linear.app/mcp`, `server-x` for `npx -y @a/server-x@1`.
    pub fn suggested_name(&self) -> Option<String> {
        let link = self.itself();
        let name = match &*link {
            Self::Local { args, .. } => {
                let package = args.iter().find(|arg| !arg.starts_with('-'))?;
                let last = package.rsplit(['/', '\\']).next()?;
                last.split(['@', '=', ':']).next()?
            }
            Self::Http { url, .. } | Self::Sse { url, .. } => {
                let host = url.split_once("://")?.1.split(['/', ':', '?']).next()?;
                let parts: Vec<&str> = host.split('.').collect();
                match parts.as_slice() {
                    [.., name, _] => name,
                    _ => host,
                }
            }
        };
        let usable = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
        (!name.is_empty() && name.chars().all(usable)).then(|| name.to_string())
    }

    /// Its variables or headers.
    pub fn values(&self) -> impl Iterator<Item = &Value> {
        match self {
            Self::Local { env, .. } => env.values(),
            Self::Http { headers, .. } | Self::Sse { headers, .. } => headers.values(),
        }
    }
}

#[derive(Debug, Error)]
pub enum ServerError {
    #[error("the MCP registry: {0}")]
    Registry(String),
    #[error("the MCP registry has no server called `{0}`")]
    NotFound(String),
    /// Not what is wrong in detail: a parser's message can quote a password.
    #[error("it is not valid {0}, so nothing in it was changed")]
    Unreadable(&'static str),
    #[error("`{0}` in it is not what the agent expects, so nothing was changed")]
    Unexpected(String),
    #[error("there is no server `{0}` in it")]
    NoSuchServer(String),
    #[error("changing it would also have changed something else, so nothing was done")]
    NotAlone,
    #[error("{0}")]
    Cannot(String),
    #[error("`{0}` needs a value")]
    Missing(String),
    #[error("`{key}` has to be one of: {}", choices.join(", "))]
    NotAChoice { key: String, choices: Vec<String> },
}

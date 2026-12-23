// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Where each agent has written down which plugins it has.

mod claude;
mod codex;
mod copilot;
mod droid;
mod gemini;
mod grok;
mod opencode;

pub(crate) use codex::switched as switched_codex;

use crate::files::{Files, Folder};
use crate::parts::{Parts, json, parts};
use crate::{Keeper, MarketPlace, Plugin, PluginError, Reach};
use prowess_agents::Environment;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Variables that move an agent's plugins.
const VARIABLES: &[&str] = &[
    "CLAUDE_CODE_PLUGIN_CACHE_DIR",
    "CODEX_HOME",
    "COPILOT_HOME",
    "GEMINI_CLI_HOME",
    "GROK_HOME",
    "QODER_CONFIG_DIR",
    "QWEN_HOME",
];

pub(crate) type Problem = (PathBuf, PluginError);
type Reader = fn(&Environment, Option<&Path>) -> Result<Vec<Plugin>, Problem>;

const READERS: &[(&str, Reader)] = &[
    ("claude-code", claude::installed),
    ("codex", codex::installed),
    ("github-copilot", copilot::installed),
    ("gemini-cli", gemini::installed),
    ("opencode", opencode::installed),
    ("droid", droid::installed),
    ("qwen-code", gemini::qwen),
    ("grok", grok::installed),
    ("qoder", claude::qoder),
];

/// Whether this crate knows the plugins of an agent.
pub fn looks_at(agent: &str) -> bool {
    READERS.iter().any(|(id, _)| *id == agent)
}

/// Variables that [`Environment::moved`] should have for [`find`].
pub fn variables() -> impl Iterator<Item = &'static str> {
    VARIABLES.iter().copied()
}

#[derive(Debug, Default)]
pub struct Found {
    pub plugins: Vec<Plugin>,
    /// Files that say which there are, but not in a way that is understood.
    pub unreadable: Vec<(PathBuf, String)>,
}

/// Every plugin that the agents have for this user, and in `project` if there
/// is one. Starts no agent and asks no website.
pub fn find(env: &Environment, project: Option<&Path>) -> Found {
    let mut found = Found::default();
    let all: Vec<_> = std::thread::scope(|scope| {
        let readers = READERS.iter();
        let running: Vec<_> = readers
            .map(|(_, read)| scope.spawn(move || read(env, project)))
            .collect();
        running
            .into_iter()
            .map(|one| one.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
            .collect()
    });
    for one in all {
        match one {
            Ok(plugins) => found.plugins.extend(plugins),
            Err((path, error)) => found.unreadable.push((path, error.to_string())),
        }
    }
    found.plugins.sort_by(|a, b| {
        let key = |p: &Plugin| (p.name.to_lowercase(), p.agent, p.id.clone(), p.reach);
        key(a).cmp(&key(b))
    });
    found
}

/// The text of a file, or `None` if there is no such file.
fn text(path: &Path) -> Result<Option<String>, Problem> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err((path.into(), PluginError::Io(error.to_string()))),
    }
}

/// A JSON file, also one with comments. Empty if there is no such file.
fn settings(path: &Path) -> Result<Value, Problem> {
    match text(path)? {
        Some(text) if !text.trim().is_empty() => {
            json(&text).ok_or_else(|| (path.into(), PluginError::Unreadable("JSON")))
        }
        _ => Ok(Value::Null),
    }
}

/// `enabledPlugins` as Claude Code and Copilot write it.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Switches {
    #[serde(rename = "enabledPlugins")]
    plugins: BTreeMap<String, Value>,
}

/// Later files win, one plugin at a time.
fn switches(files: &[PathBuf]) -> Result<BTreeMap<String, bool>, Problem> {
    let mut all = BTreeMap::new();
    for path in files {
        let settings = settings(path)?;
        let read = if settings.is_null() {
            Switches::default()
        } else {
            serde_json::from_value(settings)
                .map_err(|_| (path.clone(), PluginError::Unreadable("a list of plugins")))?
        };
        // A list of versions instead of `true` means the same.
        let on = |value: Value| value.as_bool().unwrap_or(!value.is_null());
        all.extend(read.plugins.into_iter().map(|(id, value)| (id, on(value))));
    }
    Ok(all)
}

/// The folders in a folder, by name. None if it does not exist.
fn folders(path: &Path) -> Vec<(String, PathBuf)> {
    let names = Folder(path.into()).names("").into_iter();
    names
        .filter_map(|name| {
            let name = name.strip_suffix('/')?.to_string();
            let folder = path.join(&name);
            (!name.starts_with('.')).then_some((name, folder))
        })
        .collect()
}

fn contents(path: &Path) -> Parts {
    parts(&Folder(path.into()))
}

/// What a plugin says about itself, completed by what the agent knows.
fn plugin(agent: &'static str, id: &str, path: Option<PathBuf>) -> Plugin {
    let parts = path.as_deref().map(contents).unwrap_or_default();
    let (name, market) = match id.rsplit_once('@') {
        Some((name, market)) if !name.is_empty() => (name, Some(market.to_string())),
        _ => (id, None),
    };
    Plugin {
        agent,
        id: id.into(),
        name: name.into(),
        market,
        version: parts.version.clone(),
        description: parts.description.clone(),
        reach: Reach::User,
        enabled: true,
        keeper: Keeper::User,
        path,
        parts,
    }
}

/// The marketplaces that the user has added to an agent.
pub(crate) fn markets(env: &Environment) -> Vec<MarketPlace> {
    let mut all = claude::markets(env);
    all.extend(codex::markets(env));
    all.extend(droid::markets(env));
    all
}

// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Making a plugin from skills and servers that are here. It gets the files
//! of the shared format (agent-plugins.org, version 1.1) and those of Claude
//! Code, which has names of its own for the same things.

use crate::author::faults;
use crate::context::{Engine, ScopeContext};
use crate::error::{EngineError, IoContext};
use prowess_core::{FileSet, Limits, is_valid_name};
use prowess_servers::{File, Link, Value, store};
use serde::Serialize;
use serde_json::{Map, Value as Json, json};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Not 1.1.0: an agent has to refuse a version that it does not know, as Codex
/// 0.180 does, and all that is written here is the same in both.
const FORMAT: &str = "https://agent-plugins.org/schemas/1.0.0";
const VERSION: &str = "0.1.0";

/// What somebody wants in it.
#[derive(Debug, Clone, Default)]
pub struct Recipe {
    pub name: String,
    pub description: String,
    pub skills: Vec<String>,
    pub servers: Vec<String>,
    pub author: Option<String>,
    /// An SPDX identifier, such as `MIT`.
    pub license: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Made {
    pub folder: PathBuf,
    pub skills: Vec<String>,
    pub servers: Vec<String>,
    /// Environment variables that whoever installs it has to set.
    pub needs: BTreeSet<String>,
    /// What the author should know before others get it.
    pub notes: Vec<String>,
}

/// Claude Code keeps these for itself, and says no only when it is installed.
fn is_reserved(name: &str) -> bool {
    let words: Vec<&str> = name.split('-').collect();
    words.contains(&"claude") || words.contains(&"anthropic") || words.contains(&"anthropics")
}

/// A server in the shared format. `None` if it cannot say what this needs:
/// it has no way to ask for a variable, except that a program gets those of
/// its surroundings.
fn shared(link: &Link) -> Option<Json> {
    let plain = |values: &std::collections::BTreeMap<String, Value>| -> Option<Map<String, Json>> {
        let mut found = Map::new();
        for (name, value) in values {
            match value.variables().as_slice() {
                [] => drop(found.insert(name.clone(), value.expose().into())),
                [one] if one == name && value.expose() == format!("${{{name}}}") => {}
                _ => return None,
            }
        }
        Some(found)
    };
    let words = |all: &[String]| {
        all.iter()
            .all(|word| Value::new(word).variables().is_empty())
    };
    Some(match link {
        Link::Local {
            command, args, env, ..
        } => {
            if !words(args) || !words(std::slice::from_ref(command)) {
                return None;
            }
            json!({ "type": "stdio", "command": command, "args": args, "env": plain(env)? })
        }
        Link::Http { url, headers } | Link::Sse { url, headers } => {
            let headers = plain(headers)?;
            if headers.len() != headers_of(link) || !words(std::slice::from_ref(url)) {
                return None;
            }
            let kind = if matches!(link, Link::Sse { .. }) {
                "sse"
            } else {
                "streamable-http"
            };
            json!({ "type": kind, "url": url, "headers": headers })
        }
    })
}

fn headers_of(link: &Link) -> usize {
    match link {
        Link::Http { headers, .. } | Link::Sse { headers, .. } => headers.len(),
        Link::Local { .. } => 0,
    }
}

fn readme(recipe: &Recipe, made: &Made) -> String {
    let mut text = format!("# {}\n\n{}\n", recipe.name, recipe.description.trim());
    let mut list = |title: &str, names: &mut dyn Iterator<Item = &String>| {
        let lines: String = names.map(|name| format!("- `{name}`\n")).collect();
        if !lines.is_empty() {
            text.push_str(&format!("\n## {title}\n\n{lines}"));
        }
    };
    list("Skills", &mut made.skills.iter());
    list("MCP servers", &mut made.servers.iter());
    list(
        "Before you use it, set these environment variables",
        &mut made.needs.iter(),
    );
    let name = &recipe.name;
    text.push_str(&format!(
        "\n## Install\n\nWrite the owner and name of this repository instead of `<owner>/<repository>`.\n\n\
         | Agent | Commands |\n|---|---|\n\
         | Claude Code | `claude plugin marketplace add <owner>/<repository>`, then `claude plugin install {name}@{name}` |\n\
         | Codex | `codex plugin marketplace add <owner>/<repository>`, then `codex plugin add {name}@{name}` |\n\
         | GitHub Copilot | `copilot plugin marketplace add <owner>/<repository>`, then `copilot plugin install {name}@{name}` |\n"
    ));
    text
}

impl Engine {
    /// Writes a new folder `name` in `parent`. All of it or nothing.
    pub fn make_plugin(
        &self,
        context: &ScopeContext,
        recipe: &Recipe,
        parent: &Path,
    ) -> Result<Made, EngineError> {
        let name = recipe.name.as_str();
        if !is_valid_name(name) {
            return Err(EngineError::BadName(name.into()));
        }
        let mut problems = Vec::new();
        if is_reserved(name) {
            problems.push("Claude Code does not take plugins that have its name in theirs".into());
        }
        if recipe.description.trim().is_empty() {
            problems.push("it needs a description".into());
        }
        if recipe.skills.is_empty() && recipe.servers.is_empty() {
            problems.push("there is nothing in it".into());
        }
        let folder = parent.join(name);
        let mut made = Made {
            folder: folder.clone(),
            skills: Vec::new(),
            servers: Vec::new(),
            needs: BTreeSet::new(),
            notes: Vec::new(),
        };
        let mut all = FileSet::new();
        let limits = Limits::default();
        let mut put = |path: &str, bytes: Vec<u8>, executable: bool| {
            let done = all.insert(path, bytes, executable, &limits);
            done.map_err(|source| EngineError::Files {
                name: name.into(),
                source,
            })
        };
        let pretty = |value: &Json| {
            let text = serde_json::to_string_pretty(value).expect("only text as keys");
            format!("{text}\n").into_bytes()
        };

        let known = context.inventory()?.installed;
        for skill in recipe.skills.iter().collect::<BTreeSet<_>>() {
            let files = context.installed_files(skill)?.1;
            problems.extend(faults(&files, Some(skill)).map(|fault| format!("{skill}: {fault}")));
            for (path, file) in files.iter() {
                let path = format!("skills/{skill}/{path}");
                put(&path, file.bytes.clone(), file.executable)?;
            }
            let entry = known.iter().find(|one| one.entry.name == **skill);
            if let Some(entry) = entry {
                made.notes.push(format!(
                    "{skill} comes from {}: check that its licence lets you pass it on",
                    entry.entry.source
                ));
            }
            made.skills.push(skill.clone());
        }

        let copies = self.servers(context).servers;
        let mut servers = Map::new();
        let claude = store("claude-code").expect("its servers are managed");
        let mut for_claude = File::read(claude, "{}").map_err(EngineError::Server)?;
        for server in recipe.servers.iter().collect::<BTreeSet<_>>() {
            let copy = copies.iter().find(|copy| copy.entry.name == **server);
            let copy = copy.ok_or_else(|| EngineError::NoSuchServer(server.clone()))?;
            let link = match &copy.entry.link {
                Ok(link) => link.carried(server),
                Err(_) => Err("Prowess does not understand how it is started"),
            };
            let link = match link {
                Ok((link, _)) => link,
                Err(reason) => {
                    problems.push(format!("{server}: {reason}"));
                    continue;
                }
            };
            made.needs
                .extend(link.variables().into_iter().map(String::from));
            for_claude = for_claude.put(server, &link).map_err(EngineError::Server)?;
            if let Some(entry) = shared(&link) {
                servers.insert(server.clone(), entry);
            } else {
                made.notes.push(format!(
                    "{server} is only in the version for Claude Code: the shared format has no way to ask for its key"
                ));
            }
            made.servers.push(server.clone());
        }
        if !problems.is_empty() {
            return Err(EngineError::NotReady(problems));
        }
        if !made.servers.is_empty() {
            let shared =
                json!({ "$schema": format!("{FORMAT}/mcp.schema.json"), "mcpServers": servers });
            put("mcp.json", pretty(&shared), false)?;
            let text = format!("{}\n", for_claude.text().trim_end());
            put(".mcp.json", text.into_bytes(), false)?;
        }
        let description = recipe.description.trim();
        let mut manifest = json!({ "name": name, "version": VERSION, "description": description });
        let given = |text: &Option<String>| {
            let text = text.as_deref().map(str::trim);
            text.filter(|text| !text.is_empty()).map(String::from)
        };
        let author = given(&recipe.author);
        if let Some(author) = &author {
            manifest["author"] = json!({ "name": author });
        }
        if let Some(license) = given(&recipe.license) {
            manifest["license"] = license.into();
        } else {
            made.notes.push(
                "it has no licence yet, so others may not use it: add one to plugin.json and .claude-plugin/plugin.json"
                    .into(),
            );
        }
        put("README.md", readme(recipe, &made).into_bytes(), false)?;
        put(".claude-plugin/plugin.json", pretty(&manifest), false)?;
        manifest["$schema"] = format!("{FORMAT}/plugin.schema.json").into();
        put("plugin.json", pretty(&manifest), false)?;
        // With this, the folder or its repository can be added as it is.
        let market = json!({
            "name": name,
            "description": description,
            "owner": { "name": author.as_deref().unwrap_or(name) },
            "plugins": [{ "name": name, "source": "./", "description": description }],
        });
        put(".claude-plugin/marketplace.json", pretty(&market), false)?;

        fs::create_dir_all(parent).at("create", parent)?;
        if fs::symlink_metadata(&folder).is_ok() {
            return Err(EngineError::Exists(folder));
        }
        let draft = parent.join(format!(".{name}-{}", std::process::id()));
        let written = all.write_to(&draft).map_err(|source| EngineError::Files {
            name: name.into(),
            source,
        });
        let done = written.and_then(|()| fs::rename(&draft, &folder).at("create", &folder));
        if done.is_err() {
            // Nobody else has a folder with this name.
            drop(fs::remove_dir_all(&draft));
        }
        done?;
        Ok(made)
    }
}

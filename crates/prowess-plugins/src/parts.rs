// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! What is in a plugin. Agents share most of the format: a manifest, and
//! folders with fixed names that the manifest can add to.

use crate::files::{Files, Folder};
use prowess_core::{Listed, Skill};
use prowess_servers::{Entry, File, store};
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const COMMANDS: &[&str] = &[".md", ".toml"];
const AGENTS: &[&str] = &[".md"];

/// Each is a place where some agent looks for the manifest, the shared one of
/// agent-plugins.org last because the others say more.
const MANIFESTS: &[&str] = &[
    ".claude-plugin/plugin.json",
    ".codex-plugin/plugin.json",
    ".plugin/plugin.json",
    ".github/plugin/plugin.json",
    ".devin-plugin/plugin.json",
    ".factory-plugin/plugin.json",
    ".qoder-plugin/plugin.json",
    "qwen-extension.json",
    "gemini-extension.json",
    "plugin.json",
];

#[derive(Debug, Clone, Default, Serialize)]
pub struct Parts {
    #[serde(skip)]
    pub name: Option<String>,
    #[serde(skip)]
    pub version: Option<String>,
    #[serde(skip)]
    pub description: Option<String>,
    /// What the author wants if the user has not decided.
    #[serde(skip)]
    pub enabled_by_default: Option<bool>,
    pub skills: Vec<String>,
    pub commands: Vec<String>,
    pub agents: Vec<String>,
    /// Commands that the agent runs by itself.
    pub hooks: Vec<Hook>,
    #[serde(skip)]
    pub servers: Vec<Entry>,
    /// Language servers.
    pub languages: Vec<String>,
    /// Programs that the agent can then start by name.
    pub programs: Vec<String>,
    /// Services that are connected in the user's account on a website.
    pub connectors: Vec<String>,
    /// Code that runs inside the agent, with everything the agent may do.
    pub code: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Hook {
    /// When it runs, such as `SessionStart`.
    pub event: String,
    pub what: String,
}

/// Reads JSON, also with comments and a mark at its start.
pub(crate) fn json(text: &str) -> Option<Value> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    jsonc_parser::parse_to_serde_value::<Value>(text, &Default::default()).ok()
}

/// A path as a manifest writes it. `None` if it would lead out of the plugin.
fn inside(path: &str) -> Option<String> {
    let parts: Vec<&str> = path
        .split(['/', '\\'])
        .filter(|part| !part.is_empty() && *part != ".")
        .collect();
    let odd = parts.iter().any(|part| *part == ".." || part.contains(':'));
    (!odd).then(|| parts.join("/"))
}

/// One path, or a list of them.
fn paths(value: Option<&Value>) -> Vec<String> {
    let one = |value: &Value| inside(value.as_str()?);
    match value {
        Some(Value::Array(list)) => list.iter().filter_map(one).collect(),
        Some(value) => one(value).into_iter().collect(),
        None => Vec::new(),
    }
}

fn manifest(files: &dyn Files) -> Map<String, Value> {
    let manifests = MANIFESTS.iter().filter_map(|path| json(&files.text(path)?));
    let mut maps = manifests.filter_map(|value| match value {
        Value::Object(map) => Some(map),
        _ => None,
    });
    maps.next().unwrap_or_default()
}

pub fn parts(files: &dyn Files) -> Parts {
    let manifest = manifest(files);
    let text = |key: &str| {
        let text = manifest.get(key)?.as_str()?.trim();
        (!text.is_empty()).then(|| text.to_string())
    };
    let mut parts = Parts {
        name: text("name"),
        version: text("version"),
        description: text("description"),
        enabled_by_default: manifest.get("defaultEnabled").and_then(Value::as_bool),
        skills: skills(files, &manifest),
        commands: names(documents(files, &manifest, "commands", COMMANDS)),
        agents: names(documents(files, &manifest, "agents", AGENTS)),
        hooks: hooks(files, &manifest),
        servers: servers(files, &manifest),
        ..Parts::default()
    };
    parts.languages = keys(files, &manifest, "lspServers", &[".lsp.json"]);
    parts.connectors = keys(files, &manifest, "apps", &[".app.json"]);
    parts.programs = plain(files.names("bin"));
    for (name, code) in [
        ("mods", &[".js", ".ts", ".mjs"][..]),
        ("extensions", &[".js", ".ts", ".mjs"]),
    ] {
        let found = files.names(name).into_iter();
        let is_code =
            |name: &String| name.ends_with('/') || code.iter().any(|end| name.ends_with(end));
        parts
            .code
            .extend(found.filter(is_code).map(|file| format!("{name}/{file}")));
    }
    // Watches something all the time, and is a command like a hook.
    if let Some(Value::Array(list)) = files
        .text("monitors/monitors.json")
        .and_then(|text| json(&text))
    {
        let commands = list.iter().filter_map(|one| one.get("command")?.as_str());
        parts.hooks.extend(commands.map(|what| Hook {
            event: "All the time".into(),
            what: what.into(),
        }));
    }
    parts
}

fn plain(names: Vec<String>) -> Vec<String> {
    let files = names.into_iter();
    files
        .filter(|name| !name.ends_with('/') && !name.starts_with('.'))
        .collect()
}

fn skills(files: &dyn Files, manifest: &Map<String, Value>) -> Vec<String> {
    let names = skill_files(files, manifest)
        .into_iter()
        .map(|(path, bytes)| {
            let name = Skill::parse(&bytes).map(|skill| skill.name.to_string());
            name.unwrap_or_else(|_| folder_name(&path).to_string())
        });
    names.collect::<BTreeSet<_>>().into_iter().collect()
}

/// `skills/pdf/SKILL.md` is in `pdf`.
fn folder_name(path: &str) -> &str {
    let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
    folder.rsplit('/').next().unwrap_or(folder)
}

/// Every `SKILL.md` of the plugin, with its path.
fn skill_files(files: &dyn Files, manifest: &Map<String, Value>) -> BTreeMap<String, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut folders = vec!["skills".to_string()];
    folders.extend(paths(manifest.get("skills")));
    let mut look = |folder: &str| {
        let path = format!("{folder}/SKILL.md");
        let bytes = files.read(&path);
        let is_there = bytes.is_some();
        found.extend(bytes.map(|bytes| (path, bytes)));
        is_there
    };
    for folder in folders {
        // The manifest may name one skill, or a folder with several.
        if !look(&folder) {
            for name in files.names(&folder) {
                if let Some(name) = name.strip_suffix('/') {
                    look(&format!("{folder}/{name}"));
                }
            }
        }
    }
    found
}

/// What the agent lists of a plugin.
#[derive(Debug, Clone, Default)]
pub struct Listing {
    /// Commands are skills by now.
    pub skills: Vec<Listed>,
    pub subagents: Vec<Listed>,
}

/// Of a plugin on this computer.
pub fn listed(folder: &Path) -> Listing {
    let files = Folder(folder.into());
    let manifest = manifest(&files);
    let skills = skill_files(&files, &manifest).into_iter();
    let skills = skills.map(|(path, bytes)| Listed::read(&bytes, folder_name(&path)));
    let read = |kind, ends| {
        let documents = documents(&files, &manifest, kind, ends).into_iter();
        let read = |(name, path): (String, String)| Some(Listed::read(&files.read(&path)?, &name));
        documents.filter_map(read).collect::<Vec<_>>()
    };
    Listing {
        skills: skills.chain(read("commands", COMMANDS)).collect(),
        subagents: read("agents", AGENTS),
    }
}

fn names(documents: BTreeMap<String, String>) -> Vec<String> {
    documents.into_keys().collect()
}

/// Commands and agents: the paths of files with text, by their names.
fn documents(
    files: &dyn Files,
    manifest: &Map<String, Value>,
    kind: &str,
    ends: &[&str],
) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    let stem = |name: &str| {
        let stem = ends.iter().find_map(|end| name.strip_suffix(end))?;
        Some(stem.trim_end_matches(".agent").to_string())
    };
    let mut places = vec![kind.to_string()];
    places.extend(paths(manifest.get(kind)));
    for place in places {
        if let Some(name) = place.rsplit('/').next().and_then(stem) {
            found.insert(name, place);
            continue;
        }
        for name in files.names(&place) {
            match name.strip_suffix('/') {
                Some(folder) => {
                    let inner = files.names(&format!("{place}/{folder}"));
                    found.extend(inner.iter().filter_map(|name| {
                        let path = format!("{place}/{folder}/{name}");
                        Some((format!("{folder}:{}", stem(name)?), path))
                    }));
                }
                None => found.extend(stem(&name).map(|stem| (stem, format!("{place}/{name}")))),
            }
        }
    }
    found
}

/// The values under `key`: written into the manifest, in a file that it names,
/// or in the usual file.
fn sections(
    files: &dyn Files,
    manifest: &Map<String, Value>,
    key: &str,
    usual: &[&str],
) -> Vec<Map<String, Value>> {
    let mut found: Vec<Value> = Vec::new();
    let mut read = usual.iter().map(ToString::to_string).collect::<Vec<_>>();
    match manifest.get(key) {
        Some(Value::Object(map)) => found.push(Value::Object(map.clone())),
        other => read.extend(paths(other)),
    }
    read.dedup();
    found.extend(read.iter().filter_map(|path| json(&files.text(path)?)));
    let maps = found.into_iter().filter_map(|value| match value {
        // Some files have the key around it, others start with the names.
        Value::Object(mut map) => match map.remove(key) {
            Some(Value::Object(inner)) => Some(inner),
            Some(_) => None,
            None => Some(map),
        },
        _ => None,
    });
    maps.collect()
}

fn keys(
    files: &dyn Files,
    manifest: &Map<String, Value>,
    key: &str,
    usual: &[&str],
) -> Vec<String> {
    let all = sections(files, manifest, key, usual).into_iter().flatten();
    let names: BTreeSet<String> = all.map(|(name, _)| name).collect();
    names
        .into_iter()
        .filter(|name| !name.starts_with('$'))
        .collect()
}

fn servers(files: &dyn Files, manifest: &Map<String, Value>) -> Vec<Entry> {
    // Gemini has its own words for a server, and Qwen kept them.
    let is_gemini = ["gemini-extension.json", "qwen-extension.json"]
        .iter()
        .any(|manifest| files.read(manifest).is_some());
    let agent = if is_gemini {
        "gemini-cli"
    } else {
        "claude-code"
    };
    let Some(store) = store(agent) else {
        return Vec::new();
    };
    let usual = [".mcp.json", "mcp.json"];
    let all: Map<String, Value> = sections(files, manifest, "mcpServers", &usual)
        .into_iter()
        .flatten()
        .filter(|(name, entry)| !name.starts_with('$') && entry.is_object())
        .collect();
    let text = serde_json::json!({ "mcpServers": all }).to_string();
    File::read(store, &text).map_or_else(|_| Vec::new(), |file| file.entries())
}

fn hooks(files: &dyn Files, manifest: &Map<String, Value>) -> Vec<Hook> {
    let mut found = Vec::new();
    let usual = ["hooks/hooks.json", "hooks.json"];
    for (event, rules) in sections(files, manifest, "hooks", &usual)
        .into_iter()
        .flatten()
    {
        commands(&rules, &mut |what| {
            let hook = Hook {
                event: event.clone(),
                what,
            };
            if !found.contains(&hook) {
                found.push(hook);
            }
        });
    }
    found
}

/// Agents nest them differently, but all say what to run in the same few words.
pub(crate) fn commands(value: &Value, add: &mut dyn FnMut(String)) {
    match value {
        Value::Array(list) => list.iter().for_each(|one| commands(one, add)),
        Value::Object(map) => {
            let text = |key: &str| map.get(key).and_then(Value::as_str);
            let words = [
                "command",
                "commandWindows",
                "command_windows",
                "bash",
                "powershell",
                "exec",
                "url",
                "prompt",
            ];
            if let (Some(server), Some(tool)) = (text("server"), text("tool")) {
                add(format!("MCP server {server}, tool {tool}"));
            }
            // It can have one for each system.
            for said in words.iter().filter_map(|key| text(key)) {
                let args = map.get("args").and_then(Value::as_array);
                let args = args.into_iter().flatten().filter_map(Value::as_str);
                let words: Vec<&str> = [said].into_iter().chain(args).collect();
                add(words.join(" "));
            }
            map.values()
                .filter(|value| value.is_array() || value.is_object())
                .for_each(|value| commands(value, add));
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use prowess_core::{FileSet, Limits};

    fn plugin(files: &[(&str, &str)]) -> Parts {
        let mut set = FileSet::new();
        for (path, text) in files {
            set.insert(path, text.as_bytes().to_vec(), false, &Limits::default())
                .unwrap();
        }
        parts(&set)
    }

    #[test]
    fn everything_a_plugin_can_have_is_found() {
        let parts = plugin(&[
            (
                ".claude-plugin/plugin.json",
                r#"{"name":"p","version":"1.2.0","skills":"./more/","lspServers":{"go":{"command":"gopls"}}}"#,
            ),
            ("skills/a/SKILL.md", "---\nname: a\ndescription: d\n---\n"),
            ("more/b/SKILL.md", "---\nname: b\ndescription: d\n---\n"),
            ("commands/go.md", "x"),
            ("commands/git/push.md", "x"),
            ("agents/critic.agent.md", "x"),
            ("bin/tool", "x"),
            ("mods/panel.js", "x"),
            (
                "hooks/hooks.json",
                r#"{"hooks":{"Stop":[{"matcher":"*","hooks":[{"type":"command","command":"node","args":["x.js"]}]}]}}"#,
            ),
            (
                ".mcp.json",
                r#"{"files":{"command":"npx","args":["-y","files"]}}"#,
            ),
            (".app.json", r#"{"apps":{"drive":{"id":"1"}}}"#),
            (
                "monitors/monitors.json",
                r#"[{"name":"m","command":"tail -f log"}]"#,
            ),
        ]);
        assert_eq!(
            (parts.name.as_deref(), parts.version.as_deref()),
            (Some("p"), Some("1.2.0"))
        );
        assert_eq!(parts.skills, ["a", "b"]);
        assert_eq!(parts.commands, ["git:push", "go"]);
        assert_eq!(parts.agents, ["critic"]);
        assert_eq!(parts.programs, ["tool"]);
        assert_eq!(parts.code, ["mods/panel.js"]);
        assert_eq!(parts.languages, ["go"]);
        assert_eq!(parts.connectors, ["drive"]);
        let hooks: Vec<_> = parts
            .hooks
            .iter()
            .map(|h| (h.event.as_str(), h.what.as_str()))
            .collect();
        assert_eq!(
            hooks,
            [("Stop", "node x.js"), ("All the time", "tail -f log")]
        );
        assert_eq!(parts.servers.len(), 1);
        assert_eq!(
            parts.servers[0].link.as_ref().unwrap().shown(),
            "npx -y files"
        );
    }

    #[test]
    fn what_an_agent_lists_is_read_from_its_files() {
        let dir = tempfile::tempdir().unwrap();
        let write = |path: &str, text: &str| {
            let path = dir.path().join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        write(
            "skills/a/SKILL.md",
            "---\nname: a\ndescription: four\nwhen_to_use: five.\n---\n",
        );
        write("commands/go.md", "# Go\n\nMore text.\n");
        write(
            "agents/critic.md",
            "---\ndescription: Looks.\n---\nLong text.\n",
        );
        let listing = listed(dir.path());
        let short = |all: &[Listed]| {
            let one = |one: &Listed| (one.name.clone(), one.described);
            all.iter().map(one).collect::<Vec<_>>()
        };
        assert_eq!(short(&listing.skills), [("a".into(), 9), ("go".into(), 4)]);
        assert_eq!(short(&listing.subagents), [("critic".into(), 6)]);
    }

    #[test]
    fn a_manifest_cannot_lead_out_of_the_plugin() {
        assert_eq!(inside("./a//b/").as_deref(), Some("a/b"));
        for path in ["../x", "a/../../x", "C:/x"] {
            assert_eq!(inside(path), None, "{path}");
        }
        assert_eq!(inside("/etc").as_deref(), Some("etc"));
    }

    #[test]
    fn a_gemini_extension_is_read_in_its_own_words() {
        let parts = plugin(&[(
            "gemini-extension.json",
            r#"{"name":"g","version":"1.0.0","mcpServers":{"web":{"httpUrl":"https://x.example/mcp"}}}"#,
        )]);
        let link = parts.servers[0].link.as_ref().unwrap();
        assert_eq!(link.shown(), "https://x.example/mcp");
        assert!(plugin(&[("plugin.json", "[")]).name.is_none());
    }
}

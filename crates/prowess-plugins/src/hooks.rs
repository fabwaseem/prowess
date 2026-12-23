// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Hooks that stand outside of plugins: commands which an agent runs by
//! itself, at the start, before a tool, when it is done. From the
//! documentation of each agent, or its source, read in December 2026. Only
//! read, never written.

use crate::Hook;
use crate::parts::{commands, json};
use prowess_agents::{Environment, Scope, guide};
use serde_json::{Map, Value};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const LARGEST: u64 = 4 * 1024 * 1024;
const MOST_FILES: usize = 200;

/// Where one agent looks for hooks. A name that ends with `/` is a folder of
/// which it reads every `.json`.
struct Source {
    agent: &'static str,
    user: &'static [&'static str],
    project: &'static [&'static str],
    /// Folders in which each file is a script, named after when it runs.
    user_scripts: &'static [&'static str],
    project_scripts: &'static [&'static str],
    /// What turns off the hooks of the same file.
    off: &'static [(&'static [&'static str], bool)],
}

const NOTHING: Source = Source {
    agent: "",
    user: &[],
    project: &[],
    user_scripts: &[],
    project_scripts: &[],
    off: &[],
};

const OFF: &[(&[&str], bool)] = &[(&["disableAllHooks"], true)];

/// OpenCode has only plugins for this, and those are code.
static SOURCES: &[Source] = &[
    Source {
        agent: "claude-code",
        user: &[".claude/settings.json"],
        project: &[".claude/settings.json", ".claude/settings.local.json"],
        off: OFF,
        ..NOTHING
    },
    Source {
        agent: "codex",
        user: &[".codex/hooks.json", ".codex/config.toml"],
        project: &[".codex/hooks.json", ".codex/config.toml"],
        off: &[(&["features", "hooks"], false)],
        ..NOTHING
    },
    Source {
        agent: "gemini-cli",
        user: &[".gemini/settings.json"],
        project: &[".gemini/settings.json"],
        off: &[(&["hooksConfig", "enabled"], false)],
        ..NOTHING
    },
    Source {
        agent: "github-copilot",
        user: &[".copilot/hooks/", ".copilot/settings.json"],
        project: &[
            ".github/hooks/",
            ".github/copilot/settings.json",
            ".github/copilot/settings.local.json",
        ],
        off: OFF,
        ..NOTHING
    },
    Source {
        agent: "cursor",
        user: &[".cursor/hooks.json"],
        project: &[".cursor/hooks.json"],
        ..NOTHING
    },
    Source {
        agent: "windsurf",
        user: &[if cfg!(windows) {
            "AppData/Roaming/devin/config.json"
        } else {
            ".config/devin/config.json"
        }],
        project: &[
            ".devin/hooks.v1.json",
            ".devin/config.json",
            ".devin/config.local.json",
        ],
        ..NOTHING
    },
    Source {
        agent: "droid",
        user: &[
            ".factory/hooks.json",
            ".factory/settings.json",
            ".factory/settings.local.json",
        ],
        project: &[
            ".factory/hooks.json",
            ".factory/settings.json",
            ".factory/settings.local.json",
        ],
        off: &[
            (&["hooksDisabled"], true),
            (&["hooks", "hooksDisabled"], true),
        ],
        ..NOTHING
    },
    Source {
        agent: "qwen-code",
        user: &[".qwen/settings.json"],
        project: &[".qwen/settings.json"],
        off: OFF,
        ..NOTHING
    },
    Source {
        agent: "kiro",
        user: &[".kiro/hooks/"],
        project: &[".kiro/hooks/"],
        ..NOTHING
    },
    Source {
        agent: "cline",
        user_scripts: &["Documents/Cline/Hooks", ".cline/hooks"],
        project_scripts: &[".clinerules/hooks", ".cline/hooks"],
        ..NOTHING
    },
    Source {
        agent: "augment",
        user: &[".augment/settings.json"],
        project: &[".augment/settings.json", ".augment/settings.local.json"],
        ..NOTHING
    },
    Source {
        agent: "qoder",
        user: &[".qoder/settings.json"],
        project: &[".qoder/settings.json", ".qoder/settings.local.json"],
        off: &[
            (&["disableAllHooks"], true),
            (&["hooksConfig", "enabled"], false),
        ],
        ..NOTHING
    },
    Source {
        agent: "codebuddy",
        user: &[".codebuddy/settings.json"],
        project: &[".codebuddy/settings.json", ".codebuddy/settings.local.json"],
        off: OFF,
        ..NOTHING
    },
    Source {
        agent: "grok",
        user: &[".grok/hooks/", ".grok/config.toml"],
        project: &[".grok/hooks/"],
        ..NOTHING
    },
    Source {
        agent: "hermes",
        user: &[if cfg!(windows) {
            "AppData/Local/hermes/config.yaml"
        } else {
            ".hermes/config.yaml"
        }],
        ..NOTHING
    },
];

/// A hook and where it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loose {
    pub agent: &'static str,
    pub path: PathBuf,
    pub hook: Hook,
    /// It, or all in its file, is turned off there.
    pub off: bool,
    /// The file is the command.
    pub is_script: bool,
}

/// All of them in one scope, and the files that could not be read.
pub fn loose_hooks(
    env: &Environment,
    scope: Scope,
    project: &Path,
) -> (Vec<Loose>, Vec<(PathBuf, String)>) {
    let mut found = Vec::new();
    let mut unread = Vec::new();
    for source in SOURCES {
        let place = |name: &&str| match guide(source.agent) {
            Some(guide) => guide.place(env, scope, project, name),
            None => env.resolve(scope, project, name),
        };
        let (names, scripts) = match scope {
            Scope::User => (source.user, source.user_scripts),
            Scope::Project => (source.project, source.project_scripts),
        };
        let mut paths = Vec::new();
        for name in names {
            if name.ends_with('/') {
                let files = files_in(&place(name)).into_iter();
                paths.extend(files.filter(|path| path.extension().is_some_and(|x| x == "json")));
            } else {
                paths.push(place(name));
            }
        }
        for path in paths {
            match read(&path) {
                Ok(Some(value)) => {
                    let all_off = source.off.iter().any(|(keys, when)| {
                        let end = keys.iter().try_fold(&value, |value, key| value.get(key));
                        end.and_then(Value::as_bool) == Some(*when)
                    });
                    let hooks = hooks_of(&path, &value).into_iter();
                    found.extend(hooks.map(|(hook, off)| Loose {
                        agent: source.agent,
                        path: path.clone(),
                        hook,
                        off: off || all_off,
                        is_script: false,
                    }));
                }
                Ok(None) => {}
                Err(error) => unread.push((path, error)),
            }
        }
        for path in scripts.iter().flat_map(|name| files_in(&place(name))) {
            let (Some(event), Some(what)) = (path.file_stem(), path.file_name()) else {
                continue;
            };
            let event = event.to_string_lossy().into_owned();
            // Beside them are often a README and the like.
            if !event.starts_with(|c: char| c.is_ascii_uppercase()) || event == "README" {
                continue;
            }
            let what = what.to_string_lossy().into_owned();
            found.push(Loose {
                agent: source.agent,
                hook: Hook { event, what },
                off: false,
                is_script: true,
                path,
            });
        }
    }
    (found, unread)
}

fn files_in(folder: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let files = entries
        .map(|entry| entry.path())
        .filter(|path| path.is_file());
    let mut files: Vec<_> = files.take(MOST_FILES).collect();
    files.sort();
    files
}

/// `None` if there is no such file.
fn read(path: &Path) -> Result<Option<Value>, String> {
    let size = match fs::metadata(path) {
        Ok(about) => about.len(),
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    if size > LARGEST {
        return Err("it is too large".into());
    }
    let text = fs::read_to_string(path).map_err(|error| error.to_string())?;
    if text.trim().is_empty() {
        return Ok(None);
    }
    let value = match path.extension().and_then(|end| end.to_str()) {
        Some("toml") => toml::from_str(&text).ok(),
        Some("yaml") => serde_saphyr::from_str(&text).ok(),
        _ => json(&text),
    };
    value
        .map(Some)
        .ok_or_else(|| "it cannot be understood".into())
}

/// The hooks of one file, and whether each is turned off by itself.
fn hooks_of(path: &Path, value: &Value) -> Vec<(Hook, bool)> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let mut found = Vec::new();
    match value.get("hooks") {
        Some(Value::Object(events)) => by_event(events, &mut found),
        // Kiro has a list, in which each says when it runs.
        Some(Value::Array(list)) => {
            for one in list {
                let event = one.get("trigger").and_then(Value::as_str);
                handlers(event.unwrap_or("?"), one, false, &mut found);
            }
        }
        // In a file for hooks alone the events can start at once.
        _ if name.starts_with("hooks") => {
            by_event(value.as_object().unwrap_or(&Map::new()), &mut found)
        }
        _ => {}
    }
    found
}

fn by_event(events: &Map<String, Value>, found: &mut Vec<(Hook, bool)>) {
    for (event, value) in events {
        handlers(event, value, false, found);
    }
}

fn handlers(event: &str, value: &Value, off: bool, found: &mut Vec<(Hook, bool)>) {
    if let Value::Array(list) = value {
        return list.iter().for_each(|one| handlers(event, one, off, found));
    }
    let off = off || value.get("enabled").and_then(Value::as_bool) == Some(false);
    if let Some(inner @ Value::Array(_)) = value.get("hooks") {
        return handlers(event, inner, off, found);
    }
    commands(value, &mut |what| {
        let hook = Hook {
            event: event.into(),
            what,
        };
        if !found.iter().any(|(known, _)| *known == hook) {
            found.push((hook, off));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(files: &[(&str, &str)]) -> (tempfile::TempDir, Environment) {
        let folder = tempfile::tempdir().unwrap();
        for (path, text) in files {
            let path = folder.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        let env = Environment {
            home: folder.path().join("home"),
            ..Environment::default()
        };
        (folder, env)
    }

    fn shown(found: &[Loose]) -> Vec<String> {
        let line = |one: &Loose| {
            let off = if one.off { " off" } else { "" };
            format!("{} {}: {}{off}", one.agent, one.hook.event, one.hook.what)
        };
        found.iter().map(line).collect()
    }

    #[test]
    fn every_agent_writes_them_in_its_own_way() {
        let (folder, env) = world(&[
            (
                "p/.claude/settings.json",
                r#"{"permissions":{"allow":[]},"hooks":{"Stop":[{"matcher":"*","hooks":[{"type":"command","command":"a.sh"}]}],"PreToolUse":[{"hooks":[{"type":"mcp_tool","server":"s","tool":"t"}]}]}}"#,
            ),
            (
                "p/.codex/config.toml",
                "[[hooks.PostToolUse]]\nmatcher = \"^Bash$\"\n[[hooks.PostToolUse.hooks]]\ntype = \"command\"\ncommand = \"x.py\"\ncommand_windows = \"py x.py\"\n",
            ),
            (
                "p/.github/hooks/one.json",
                r#"{"version":1,"hooks":{"preToolUse":[{"type":"command","bash":"./a.sh","powershell":"./a.ps1"}]}}"#,
            ),
            (
                "p/.cursor/hooks.json",
                r#"{"version":1,"hooks":{"stop":[{"command":"c.sh"}]}}"#,
            ),
            (
                "p/.factory/hooks.json",
                r#"{"PreToolUse":[{"hooks":[{"type":"command","command":"d.sh"}]}]}"#,
            ),
            (
                "p/.kiro/hooks/k.json",
                r#"{"version":"v1","hooks":[{"name":"l","trigger":"PostFileSave","enabled":false,"action":{"type":"command","command":"npx eslint"}}]}"#,
            ),
            ("p/.clinerules/hooks/PreToolUse", "#!/bin/sh"),
            ("p/.clinerules/hooks/README.md", "x"),
        ]);
        let (found, unread) = loose_hooks(&env, Scope::Project, &folder.path().join("p"));
        assert_eq!(unread, []);
        assert_eq!(
            shown(&found),
            [
                "claude-code PreToolUse: MCP server s, tool t",
                "claude-code Stop: a.sh",
                "codex PostToolUse: x.py",
                "codex PostToolUse: py x.py",
                "github-copilot preToolUse: ./a.sh",
                "github-copilot preToolUse: ./a.ps1",
                "cursor stop: c.sh",
                "droid PreToolUse: d.sh",
                "kiro PostFileSave: npx eslint off",
                "cline PreToolUse: PreToolUse",
            ]
        );
    }

    #[test]
    fn what_is_off_and_what_cannot_be_read_is_said() {
        let hermes = if cfg!(windows) {
            "home/AppData/Local/hermes/config.yaml"
        } else {
            "home/.hermes/config.yaml"
        };
        let (folder, env) = world(&[
            (
                "home/.claude/settings.json",
                r#"{"disableAllHooks":true,"hooks":{"Stop":[{"hooks":[{"command":"a"}]}]}}"#,
            ),
            ("home/.codex/hooks.json", "{ not json"),
            ("home/.gemini/settings.json", r#"{"theme":"x"}"#),
            (
                hermes,
                "hooks:\n  pre_tool_call:\n    - matcher: terminal\n      command: g.sh\n",
            ),
        ]);
        let (found, unread) = loose_hooks(&env, Scope::User, folder.path());
        assert_eq!(
            shown(&found),
            ["claude-code Stop: a off", "hermes pre_tool_call: g.sh"]
        );
        assert_eq!(unread.len(), 1);
    }
}

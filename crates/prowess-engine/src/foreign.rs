// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Reads what a project asks for in the files of other tools: `apm.yml` of
//! Microsoft's APM and `skills-lock.json` of Vercel's `skills`. It ends up in
//! `prowess.toml`; their files stay as they are, and nothing is installed.

use crate::context::{Engine, ScopeContext};
use crate::error::{EngineError, IoContext};
use prowess_agents::{Agent, find};
use prowess_core::is_valid_name;
use prowess_servers::{File, Link, is_server_name, store};
use prowess_source::{Origin, SourceSpec};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::io::ErrorKind;

pub const FOREIGN_FILES: [&str; 2] = ["apm.yml", "skills-lock.json"];
/// Nobody writes a longer one by hand.
const LONGEST: usize = 1 << 20;

#[derive(Debug, Default)]
pub struct Foreign {
    /// Which of [`FOREIGN_FILES`] were read.
    pub files: Vec<&'static str>,
    pub agents: Vec<&'static Agent>,
    /// The source of each skill, as `prowess.toml` has it.
    pub skills: BTreeMap<String, String>,
    pub servers: BTreeMap<String, Link>,
    /// What was not understood, and why.
    pub left_out: Vec<String>,
}

fn text<'a>(entry: &'a Value, key: &str) -> Option<&'a str> {
    entry.get(key)?.as_str().filter(|text| !text.is_empty())
}

/// Adds a version, in the way that fits the source.
fn at(source: &str, version: Option<&str>) -> String {
    let mark = if source.contains("://") || source.contains('@') {
        '#'
    } else {
        '@'
    };
    version.map_or_else(
        || source.into(),
        |version| format!("{source}{mark}{version}"),
    )
}

/// The names of agents in APM.
fn agent(target: &str) -> Option<&'static Agent> {
    find(match target {
        "copilot" | "vscode" => "github-copilot",
        "claude" => "claude-code",
        "grok-build" => "grok",
        "gemini" => "gemini-cli",
        other => other,
    })
}

impl Foreign {
    fn skill(&mut self, name: &str, source: String) {
        if is_valid_name(name) && SourceSpec::parse(&source).is_ok() {
            self.skills.insert(name.into(), source);
        } else {
            self.left_out
                .push(format!("{name}: its source or name is not understood"));
        }
    }

    fn skills_lock(&mut self, file: &Value) {
        let skills = file.get("skills").and_then(Value::as_object);
        for (key, entry) in skills.into_iter().flatten() {
            // It can be installed under another name; its own is what counts.
            let name = text(entry, "skillName").unwrap_or(key);
            let Some(source) = text(entry, "source") else {
                self.left_out.push(format!("{key}: it has no source"));
                continue;
            };
            let version = text(entry, "ref");
            // The name leads to the folder, wherever it is in the source.
            let source = match text(entry, "sourceType").unwrap_or_default() {
                "github" => at(source, version),
                "gitlab" => at(&format!("gitlab:{source}"), version),
                "git" => at(text(entry, "sourceUrl").unwrap_or(source), version),
                "local" => source.into(),
                other => {
                    self.left_out.push(format!(
                        "{key}: sources of the kind `{other}` are not supported"
                    ));
                    continue;
                }
            };
            self.skill(name, source);
        }
    }

    fn server(&mut self, entry: &Value) {
        let name = entry.as_str().or_else(|| text(entry, "name"));
        let name = name.unwrap_or("a server");
        if entry.get("registry") != Some(&Value::Bool(false)) {
            self.left_out.push(format!(
                "{name}: it is only named; `prowess server add {name}` asks for what it needs"
            ));
            return;
        }
        let mut own = Map::new();
        for key in ["command", "args", "env", "url", "headers"] {
            if let Some(value) = entry.get(key) {
                own.insert(key.into(), value.clone());
            }
        }
        if own.contains_key("url") {
            let kind = if text(entry, "transport") == Some("sse") {
                "sse"
            } else {
                "http"
            };
            own.insert("type".into(), kind.into());
        }
        let own = Value::Object(own).to_string().replace("${env:", "${");
        let own: Value = serde_json::from_str(&own).unwrap_or_default();
        let file = json!({ "mcpServers": { name: own } }).to_string();
        let store = store("claude-code").expect("its servers are managed");
        let read = File::read(store, &file).map(|file| file.entries());
        let link = read.ok().and_then(|mut entries| entries.pop());
        match link.map(|entry| entry.link) {
            Some(Ok(link)) if is_server_name(name) => {
                self.servers.insert(name.into(), link);
            }
            _ => self
                .left_out
                .push(format!("{name}: how it is started is not understood")),
        }
    }
}

impl Engine {
    /// What the files of other tools in this folder ask for. Packages of APM
    /// are looked up at their source, because the file does not say which
    /// skills are in them.
    pub fn read_foreign(&self, context: &ScopeContext) -> Result<Foreign, EngineError> {
        let mut found = Foreign::default();
        for name in FOREIGN_FILES {
            let path = context.base.join(name);
            let bytes = match std::fs::read(&path) {
                Ok(bytes) => bytes,
                Err(error) if error.kind() == ErrorKind::NotFound => continue,
                Err(error) => return Err(error).at("read", &path),
            };
            let wrong = |reason: String| EngineError::Foreign {
                path: path.clone(),
                reason,
            };
            if bytes.len() > LONGEST {
                return Err(wrong("it is too long".into()));
            }
            let text = String::from_utf8_lossy(&bytes);
            let read: Result<Value, String> = if name.ends_with(".json") {
                serde_json::from_str(&text).map_err(|error| error.to_string())
            } else {
                serde_saphyr::from_str(&text).map_err(|error| {
                    let text = error.to_string();
                    text.lines().next().unwrap_or("it is not YAML").into()
                })
            };
            let file = read.map_err(wrong)?;
            found.files.push(name);
            if name == "apm.yml" {
                self.read_apm(&file, context, &mut found);
            } else {
                found.skills_lock(&file);
            }
        }
        Ok(found)
    }

    fn read_apm(&self, file: &Value, context: &ScopeContext, found: &mut Foreign) {
        let targets = file.get("targets").or_else(|| file.get("target"));
        let one = targets.and_then(Value::as_str);
        let many = targets.and_then(Value::as_array).into_iter().flatten();
        for target in one.into_iter().chain(many.filter_map(Value::as_str)) {
            match agent(target) {
                Some(agent) => found.agents.push(agent),
                None => found
                    .left_out
                    .push(format!("{target}: this agent is not known here")),
            }
        }
        let part = |group: &str, kind: &str| {
            let list = file.get(group).and_then(|group| group.get(kind));
            list.and_then(Value::as_array).cloned().unwrap_or_default()
        };
        for group in ["dependencies", "devDependencies"] {
            for entry in part(group, "apm") {
                self.read_package(&entry, context, found);
            }
            for entry in part(group, "mcp") {
                found.server(&entry);
            }
        }
    }

    fn read_package(&self, entry: &Value, context: &ScopeContext, found: &mut Foreign) {
        let place = entry
            .as_str()
            .or_else(|| text(entry, "git"))
            .or_else(|| text(entry, "path"));
        let Some(place) = place else {
            found
                .left_out
                .push("a package that is neither in git nor a folder".into());
            return;
        };
        let source = at(place, text(entry, "ref"));
        // They mean other hosts too, which are full addresses here.
        let source = match source.strip_prefix("gitlab.com/") {
            Some(rest) => format!("gitlab:{rest}"),
            None => source.strip_prefix("github.com/").unwrap_or(&source).into(),
        };
        let mut fail = |why: String| found.left_out.push(format!("{place}: {why}"));
        let mut spec = match SourceSpec::parse(&source) {
            Ok(spec) => spec,
            Err(error) => return fail(error.reason),
        };
        let folder = spec.skill.take();
        let folder = text(entry, "git")
            .and_then(|_| text(entry, "path"))
            .map(String::from)
            .or(folder);
        let fetched = match self.fetch(&spec, &context.base) {
            Ok(fetched) => fetched,
            Err(error) => return fail(error.to_string()),
        };
        let only = entry.get("skills").and_then(Value::as_array);
        let only: Vec<&str> = only
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .filter(|name| *name != "*")
            .collect();
        let inside = |path: &str| {
            folder.as_deref().is_none_or(|folder| {
                let folder = folder.trim_matches('/');
                path == folder || path.starts_with(&format!("{folder}/"))
            })
        };
        let offered = fetched
            .offered()
            .into_iter()
            .filter(|one| inside(&one.path));
        let named = offered.filter_map(|one| Some((one.name()?, one.path.as_str())));
        let chosen: Vec<_> = named
            .filter(|(name, _)| only.is_empty() || only.contains(name))
            .collect();
        if chosen.is_empty() {
            return fail("there is no skill in it".into());
        }
        for (name, path) in chosen {
            // In a folder there is no list of skills to choose from by name.
            let source = match &spec.origin {
                Origin::Local(root) if !path.is_empty() => {
                    let root = root.to_string_lossy().replace('\\', "/");
                    format!("{}/{path}", root.trim_end_matches('/'))
                }
                _ => without_folder(&source, folder.as_deref()),
            };
            found.skill(name, source);
        }
    }
}

/// `owner/repository/folder@v1` without the folder.
fn without_folder(source: &str, folder: Option<&str>) -> String {
    folder.map_or_else(
        || source.into(),
        |folder| source.replacen(&format!("/{}", folder.trim_matches('/')), "", 1),
    )
}

/// Only for the errors of a missing file.
pub(crate) fn names() -> String {
    FOREIGN_FILES.map(|name| format!("`{name}`")).join(" or ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use prowess_agents::Environment;

    fn read(files: &[(&str, &str)]) -> Foreign {
        let dir = tempfile::tempdir().unwrap();
        for (path, text) in files {
            let path = dir.path().join("project").join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        let env = Environment {
            home: dir.path().join("home"),
            ..Environment::default()
        };
        let engine = Engine::new(dir.path().join("state"), env);
        let project = engine.project(&dir.path().join("project")).unwrap();
        engine.read_foreign(&project).unwrap()
    }

    #[test]
    fn a_lock_of_skills_is_understood() {
        let found = read(&[(
            "skills-lock.json",
            r#"{"version":2,"skills":{
                "pdf":{"source":"anthropics/skills","sourceType":"github","ref":"main","computedHash":""},
                "renamed":{"skillName":"real","source":"o/r","sourceType":"gitlab","computedHash":""},
                "ours":{"source":"./packages/ours","sourceType":"local","computedHash":""},
                "own":{"source":"x","sourceUrl":"https://h.example/r.git","ref":"v1","sourceType":"git","computedHash":""},
                "pack":{"source":"notion://x","sourceType":"notion","computedHash":""}}}"#,
        )]);
        let skills: Vec<_> = found.skills.iter().map(|(a, b)| (&**a, &**b)).collect();
        assert_eq!(
            skills,
            [
                ("ours", "./packages/ours"),
                ("own", "https://h.example/r.git#v1"),
                ("pdf", "anthropics/skills@main"),
                ("real", "gitlab:o/r"),
            ]
        );
        assert_eq!(found.left_out.len(), 1);
    }

    #[test]
    fn a_manifest_of_apm_is_understood() {
        let skill = |name: &str| format!("---\nname: {name}\ndescription: d\n---\nx");
        let found = read(&[
            (
                "apm.yml",
                "name: x\nversion: 1.0.0\ntargets: [copilot, claude, unknown]\ndependencies:\n  apm:\n    - path: ./packages\n      skills: [one]\n    - ./single\n    - ./gone\n  mcp:\n    - io.example/server\n    - name: mine\n      registry: false\n      transport: stdio\n      command: npx\n      args: [-y, thing]\n      env:\n        KEY: ${env:KEY}\n",
            ),
            ("packages/skills/one/SKILL.md", &skill("one")),
            ("packages/skills/two/SKILL.md", &skill("two")),
            ("single/SKILL.md", &skill("single")),
        ]);
        let skills: Vec<_> = found.skills.iter().map(|(a, b)| (&**a, &**b)).collect();
        assert_eq!(
            skills,
            [("one", "./packages/skills/one"), ("single", "./single")]
        );
        let ids: Vec<_> = found.agents.iter().map(|agent| agent.id).collect();
        assert_eq!(ids, ["github-copilot", "claude-code"]);
        assert_eq!(found.servers["mine"].variables().len(), 1);
        assert_eq!(found.left_out.len(), 3, "{:?}", found.left_out);
    }

    #[test]
    fn a_folder_is_taken_out_of_a_source() {
        assert_eq!(without_folder("o/r/a/b@v1", Some("a/b")), "o/r@v1");
        assert_eq!(without_folder("o/r@v1", None), "o/r@v1");
    }
}

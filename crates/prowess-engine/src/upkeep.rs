// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Which MCP servers nobody looks after any more.
//!
//! Asking tells npm, PyPI and GitHub the names of the packages, so it happens
//! only when the user wants it, and never for packages that may come from a
//! private index. The answers are kept, and shown without asking again.

use crate::context::{Engine, ScopeContext};
use crate::error::{EngineError, IoContext};
use crate::fsx::write_atomic;
use crate::ops::parallel;
use prowess_agents::Environment;
use prowess_servers::{Index, Indexes, Link, Release, Upkeep};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;
use std::path::PathBuf;

/// By release, such as `npm:@a/b@1.0.0`.
type Memory = BTreeMap<String, Upkeep>;

#[derive(Debug, Serialize)]
pub struct CheckedServer {
    pub name: String,
    pub package: String,
    pub upkeep: Upkeep,
}

#[derive(Debug, Default, Serialize)]
pub struct UpkeepReport {
    pub checked: Vec<CheckedServer>,
    /// Those with a package that could not be asked about, and why.
    pub failed: Vec<(String, String)>,
    /// Websites, containers and programs of another kind. Nobody can be asked.
    pub others: Vec<String>,
}

impl Engine {
    /// Goes online. Asks once for each package.
    pub fn check_upkeep(&self, contexts: &[ScopeContext]) -> Result<UpkeepReport, EngineError> {
        let mut report = UpkeepReport::default();
        let mut asked: BTreeMap<String, (Release, BTreeSet<String>)> = BTreeMap::new();
        let mut others = BTreeSet::new();
        let mut private = BTreeSet::new();
        for context in contexts {
            let own = self.servers(context).servers.into_iter();
            let own = own.map(|copy| (copy.entry.name.clone(), copy.entry));
            let plugins = self.plugins(context).plugins.into_iter();
            let of_plugins = plugins.filter(|plugin| plugin.enabled).flat_map(|plugin| {
                let servers = plugin.parts.servers.into_iter();
                let of = plugin.name;
                servers.map(move |entry| (format!("{} of {of}", entry.name), entry))
            });
            for (name, entry) in own.chain(of_plugins) {
                let release = entry.link.ok().and_then(|link| link.release());
                let Some(release) = release else {
                    others.insert(name);
                    continue;
                };
                if may_be_private(&self.env, contexts, &release) {
                    let why = format!("{release} may come from the private index you have set up");
                    private.insert((name, why));
                    continue;
                }
                let entry = asked.entry(release.to_string());
                let (_, names) = entry.or_insert((release, BTreeSet::new()));
                names.insert(name);
            }
        }
        report.failed.extend(private);
        let indexes = self.packages.as_deref().map(Indexes::at);
        let indexes = indexes.unwrap_or_default();
        let answers = parallel(asked.keys().cloned().collect(), |key: &String| {
            indexes.upkeep(&asked[key].0)
        });
        let mut memory = self.upkeep_memory()?;
        for (package, answer) in answers {
            for name in &asked[&package].1 {
                match &answer {
                    Ok(upkeep) => report.checked.push(CheckedServer {
                        name: name.clone(),
                        package: package.clone(),
                        upkeep: upkeep.clone(),
                    }),
                    Err(error) => report.failed.push((name.clone(), error.clone())),
                }
            }
            if let Ok(upkeep) = answer {
                memory.insert(package, upkeep);
            }
        }
        report.checked.sort_by(|a, b| a.name.cmp(&b.name));
        // A name can stand for different servers.
        others.retain(|name| !report.checked.iter().any(|one| one.name == *name));
        report.others = others.into_iter().collect();
        std::fs::create_dir_all(&self.home).at("create", &self.home)?;
        let text = serde_json::to_vec_pretty(&memory).expect("text can always be written");
        write_atomic(&self.upkeep_path(), &text)?;
        Ok(report)
    }

    /// What was found the last time. Asks nobody.
    pub fn known_upkeep(&self) -> Result<impl Fn(&Link) -> Option<Upkeep> + use<>, EngineError> {
        let memory = self.upkeep_memory()?;
        Ok(move |link: &Link| memory.get(&link.release()?.to_string()).cloned())
    }

    fn upkeep_path(&self) -> PathBuf {
        self.home.join("upkeep.json")
    }

    fn upkeep_memory(&self) -> Result<Memory, EngineError> {
        let path = self.upkeep_path();
        match std::fs::read(&path) {
            // One from another version is only asked for again.
            Ok(text) => Ok(serde_json::from_slice(&text).unwrap_or_default()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Memory::new()),
            Err(error) => Err(error).at("read", &path),
        }
    }
}

/// Settings that send `npx` or `uvx` elsewhere. In doubt nobody is asked.
fn may_be_private(env: &Environment, contexts: &[ScopeContext], release: &Release) -> bool {
    let home = &env.home;
    let bases = contexts.iter().map(|context| &context.base).chain([home]);
    let lines = |files: Vec<PathBuf>| -> Vec<String> {
        let texts = files
            .into_iter()
            .filter_map(|file| std::fs::read_to_string(file).ok());
        let lines = texts.flat_map(|text| {
            text.lines()
                .map(|line| line.trim().to_lowercase())
                .collect::<Vec<_>>()
        });
        lines.filter(|line| !line.starts_with(['#', ';'])).collect()
    };
    let is_set = |names: &[&str]| {
        std::env::vars_os().any(|(name, value)| {
            let name = name.to_string_lossy().to_lowercase();
            names.contains(&name.as_str()) && !value.is_empty()
        })
    };
    match release.index {
        Index::Npm => {
            let mut files: Vec<PathBuf> = bases
                .flat_map(|base| {
                    [
                        base.join(".npmrc"),
                        base.join("bunfig.toml"),
                        base.join(".bunfig.toml"),
                    ]
                })
                .collect();
            files.push(home.join("AppData/Roaming/npm/etc/npmrc"));
            files.extend(
                [
                    "/etc/npmrc",
                    "/usr/local/etc/npmrc",
                    "/opt/homebrew/etc/npmrc",
                ]
                .map(PathBuf::from),
            );
            let scope = release.name.split_once('/').map(|(scope, _)| scope);
            let elsewhere = |line: String| {
                let Some((key, value)) = line.split_once('=') else {
                    return line.contains("install.scopes");
                };
                let (key, value) = (key.trim(), value.trim());
                let applies = match key.strip_suffix(":registry") {
                    Some(of) => Some(of) == scope,
                    None => key == "registry",
                };
                applies && !value.contains("//registry.npmjs.org")
            };
            is_set(&["npm_config_registry", "bun_config_registry"])
                || lines(files).into_iter().any(elsewhere)
        }
        Index::Pypi => {
            let mut files: Vec<PathBuf> = bases
                .flat_map(|base| [base.join("uv.toml"), base.join("pyproject.toml")])
                .collect();
            let own = [
                ".config/uv/uv.toml",
                ".config/pip/pip.conf",
                ".pip/pip.conf",
                "AppData/Roaming/uv/uv.toml",
                "AppData/Roaming/pip/pip.ini",
            ];
            files.extend(own.map(|file| home.join(file)));
            files.extend(["/etc/uv/uv.toml", "/etc/pip.conf"].map(PathBuf::from));
            let sets = |line: String| {
                let key = line
                    .split('=')
                    .next()
                    .unwrap_or_default()
                    .trim()
                    .to_string();
                [
                    "index-url",
                    "extra-index-url",
                    "default-index",
                    "index",
                    "[[index]]",
                    "[[tool.uv.index]]",
                ]
                .contains(&key.as_str())
            };
            is_set(&[
                "uv_index",
                "uv_index_url",
                "uv_default_index",
                "uv_extra_index_url",
                "pip_index_url",
                "pip_extra_index_url",
            ]) || lines(files).into_iter().any(sets)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_package_that_may_be_private_is_not_asked_about() {
        let dir = tempfile::tempdir().unwrap();
        let env = Environment {
            home: dir.path().into(),
            ..Environment::default()
        };
        let of = |index, name: &str| Release {
            index,
            name: name.into(),
            version: None,
        };
        let npm = |name| may_be_private(&env, &[], &of(Index::Npm, name));
        let pypi = || may_be_private(&env, &[], &of(Index::Pypi, "a"));
        let write = |name: &str, text: &str| std::fs::write(dir.path().join(name), text).unwrap();
        assert!(!npm("@own/a") && !pypi());
        write(
            ".npmrc",
            "registry=https://registry.npmjs.org/\n@own:registry = https://npm.own.example\n",
        );
        assert!(npm("@own/a"));
        assert!(!npm("@other/a") && !npm("a"));
        write(
            ".npmrc",
            "# registry=https://a.example\nregistry=https://npm.own.example\n",
        );
        assert!(npm("a"));
        write("uv.toml", "[[index]]\nurl = \"https://own.example\"\n");
        assert!(pypi());
    }
}

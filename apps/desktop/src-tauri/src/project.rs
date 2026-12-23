// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! The open project: its file, and the projects opened before.

use crate::desk::{Answer, Desk, display, say};
use crate::look::visible;
use crate::view::{
    ProjectView, Recommended, RecommendedThing, WantedPlugin, WantedRow, WantedServer,
};
use prowess_engine::FOREIGN_FILES;
use std::path::{Path, PathBuf};

const REMEMBERED: usize = 8;

impl Desk {
    /// `None` when no project is open.
    pub fn project(&self) -> Answer<Option<ProjectView>> {
        let context = self.context()?;
        let Some(path) = context.manifest_path() else {
            return Ok(None);
        };
        let manifest = context.manifest().map_err(say)?;
        let exists = manifest.is_some();
        let manifest = manifest.unwrap_or_default();
        let drift = manifest.drift(&context.lockfile().map_err(say)?, &context);
        let wanted = manifest.skills.iter().map(|(name, spec)| WantedRow {
            name: name.clone(),
            source: spec.origin.id(),
            follows: Some(spec.requested.to_string()).filter(|text| !text.is_empty()),
            in_step: !drift.changed.contains(name),
        });
        let servers = self.engine.server_drift(&context, &manifest);
        let state = |name: &String| {
            if servers.missing.contains(name) {
                "missing"
            } else if servers.changed.contains(name) {
                "changed"
            } else {
                "fine"
            }
        };
        let wanted_servers = manifest.servers.iter().map(|(name, link)| WantedServer {
            name: name.clone(),
            what: link.shown(),
            state: state(name).into(),
        });
        let missing = self.engine.missing_plugins(&context, &manifest.plugins);
        let agents = self.engine.detected_agents();
        let mut plugins = manifest.plugins.clone();
        plugins.retain(|one| agents.iter().any(|agent| agent.id == one.agent));
        let plugins = plugins.into_iter().map(|one| WantedPlugin {
            is_here: !missing.contains(&one),
            agent: one.agent.into(),
            id: one.id,
        });
        Ok(Some(ProjectView {
            plugins: plugins.collect(),
            others: FOREIGN_FILES
                .into_iter()
                .filter(|name| context.base.join(name).is_file())
                .map(String::from)
                .collect(),
            file: display(&path),
            exists,
            policy: manifest.policy.is_some(),
            wanted: wanted.collect(),
            servers: wanted_servers.collect(),
            unlisted_servers: if manifest.lists_servers {
                servers.extra
            } else {
                Vec::new()
            },
            unlisted: if exists { drift.extra } else { Vec::new() },
        }))
    }

    /// What others use for the things this project is built with.
    pub fn recommend(&self) -> Answer<Vec<Recommended>> {
        let context = self.context()?;
        let all = self.stoppable(|| self.engine.recommend(&context, 3).map_err(say))?;
        let show = |kind: &str, name: String, search: String, about: &str| RecommendedThing {
            kind: kind.into(),
            name: visible(&name),
            search,
            about: visible(about),
        };
        let one = |one: prowess_engine::Recommended| {
            let mut things = Vec::new();
            for skill in one.skills {
                let search = skill.name.clone();
                things.push(show("skill", skill.name, search, &skill.description));
            }
            for server in one.servers {
                let short = server.title.clone().unwrap_or_else(|| server.name.clone());
                things.push(show("server", short, server.name, &server.description));
            }
            for plugin in one.plugins {
                let name = plugin.offer.name.clone();
                things.push(show(
                    "plugin",
                    name.clone(),
                    name,
                    &plugin.offer.description,
                ));
            }
            Recommended {
                technology: one.technology.word.into(),
                evidence: one.technology.evidence,
                things,
            }
        };
        Ok(all.found.into_iter().map(one).collect())
    }

    /// Writes `prowess.toml` from what is installed. Never replaces one.
    /// Returns what could not be listed. With `import`, what other tools ask
    /// for is in it as well.
    pub fn start_project_file(&self, import: bool) -> Answer<Vec<String>> {
        let context = self.context()?;
        if import {
            let done = self.stoppable(|| self.engine.import_manifest(&context, &[]).map_err(say));
            return Ok(done?.1.left_out);
        }
        let done = self.engine.init_manifest(&context, &[]).map_err(say)?;
        Ok(done.1)
    }

    fn recent_file(&self) -> PathBuf {
        self.engine.settings_path().with_file_name("desktop.json")
    }

    /// Projects opened before that still exist, the last one first.
    pub fn recent(&self) -> Vec<String> {
        // Only a convenience: a file that cannot be read is an empty list.
        let text = std::fs::read_to_string(self.recent_file()).unwrap_or_default();
        let paths: Vec<String> = serde_json::from_str(&text).unwrap_or_default();
        paths
            .into_iter()
            .filter(|path| Path::new(path).is_dir())
            .collect()
    }

    /// Only a project from that list, so the window cannot name any folder.
    pub fn open_recent(&self, path: &str) -> Answer<()> {
        if !self.recent().iter().any(|known| known == path) {
            return Err("this project was not opened before".into());
        }
        self.open(Some(path.into()))
    }

    pub(crate) fn remember(&self, project: &Path) -> Answer<()> {
        let project = display(project);
        let mut recent = self.recent();
        recent.retain(|path| *path != project);
        recent.insert(0, project);
        recent.truncate(REMEMBERED);
        let file = self.recent_file();
        let text = serde_json::to_string_pretty(&recent).map_err(|error| error.to_string())?;
        let folder = file.parent().unwrap_or(Path::new(""));
        std::fs::create_dir_all(folder)
            .and_then(|()| std::fs::write(&file, text))
            .map_err(|error| format!("could not remember the project: {error}"))
    }
}

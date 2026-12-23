// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! OpenCode: packages in its settings, and files in its folders. They are code
//! that runs inside the agent, and nothing says what is in them.
//! <https://opencode.ai/docs/plugins.md>

use super::{Problem, settings};
use crate::files::{Files, Folder};
use crate::parts::Parts;
use crate::{Keeper, Plugin, Reach};
use prowess_agents::Environment;
use serde_json::Value;
use std::path::{Path, PathBuf};

const AGENT: &str = "opencode";

pub fn installed(env: &Environment, project: Option<&Path>) -> Result<Vec<Plugin>, Problem> {
    let own = env.home.join(".config/opencode");
    let mut places = vec![(own.clone(), own, Reach::User)];
    if let Some(project) = project {
        places.push((project.into(), project.join(".opencode"), Reach::Project));
        places.push((project.join(".opencode"), PathBuf::new(), Reach::Project));
    }
    let mut all = Vec::new();
    for (config, folder, reach) in places {
        for file in ["opencode.json", "opencode.jsonc"] {
            let settings = settings(&config.join(file))?;
            let lists = ["plugins", "plugin"]
                .iter()
                .filter_map(|key| settings.get(*key));
            for entry in lists.filter_map(Value::as_array).flatten() {
                let package = entry
                    .as_str()
                    .or_else(|| entry.get("package")?.as_str())
                    .or_else(|| entry.get(0)?.as_str());
                // One with a minus turns another off.
                if let Some(package) = package.filter(|name| !name.starts_with('-')) {
                    all.push(code(package, None, reach));
                }
            }
        }
        if folder.as_os_str().is_empty() {
            continue;
        }
        for kind in ["plugins", "plugin"] {
            for name in Folder(folder.join(kind)).names("") {
                if [".js", ".ts", ".mjs"].iter().any(|end| name.ends_with(end)) {
                    all.push(code(&name, Some(folder.join(kind).join(&name)), reach));
                }
            }
        }
    }
    all.dedup_by(|a, b| a.id == b.id && a.reach == b.reach);
    Ok(all)
}

fn code(id: &str, path: Option<PathBuf>, reach: Reach) -> Plugin {
    // `@owner/name@1.2.0`, where only the second mark starts a version.
    let (name, version) = match id.rsplit_once('@') {
        Some((name, version)) if !name.is_empty() && path.is_none() => (name, Some(version)),
        _ => (id, None),
    };
    Plugin {
        agent: AGENT,
        id: id.into(),
        name: name.into(),
        market: path.is_none().then(|| "npm".to_string()),
        version: version.map(String::from),
        description: None,
        reach,
        enabled: true,
        keeper: Keeper::Hand,
        path,
        parts: Parts {
            code: vec![id.into()],
            ..Parts::default()
        },
    }
}

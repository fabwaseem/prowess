// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Gemini CLI calls them extensions: one folder each.
//! <https://github.com/google-gemini/gemini-cli/blob/main/docs/extensions/reference.md>
//!
//! Qwen Code began as a copy of it, and keeps them in the same way.
//! <https://github.com/QwenLM/qwen-code/blob/main/docs/users/extension/introduction.md>

use super::{Problem, folders, plugin, settings};
use crate::{Plugin, PluginError};
use prowess_agents::Environment;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const AGENT: &str = "gemini-cli";

#[derive(Default, Deserialize)]
struct Rules {
    #[serde(default)]
    overrides: Vec<String>,
}

pub fn installed(env: &Environment, project: Option<&Path>) -> Result<Vec<Plugin>, Problem> {
    let home = env.moved.get("GEMINI_CLI_HOME").unwrap_or(&env.home);
    let root = home.join(".gemini/extensions");
    extensions(
        AGENT,
        "gemini-extension.json",
        &root,
        project.unwrap_or(home),
    )
}

pub fn qwen(env: &Environment, project: Option<&Path>) -> Result<Vec<Plugin>, Problem> {
    let moved = env.moved.get("QWEN_HOME").cloned();
    let root = moved.unwrap_or_else(|| env.home.join(".qwen"));
    let place = project.unwrap_or(&env.home);
    extensions(
        "qwen-code",
        "qwen-extension.json",
        &root.join("extensions"),
        place,
    )
}

fn extensions(
    agent: &'static str,
    manifest: &str,
    root: &Path,
    place: &Path,
) -> Result<Vec<Plugin>, Problem> {
    let path = root.join("extension-enablement.json");
    let rules = settings(&path)?;
    let rules: BTreeMap<String, Rules> = if rules.is_null() {
        BTreeMap::new()
    } else {
        serde_json::from_value(rules)
            .map_err(|_| (path, PluginError::Unreadable("a list of extensions")))?
    };
    let known = |(name, folder): (String, PathBuf)| {
        // Only a folder with this file is an extension.
        folder.join(manifest).is_file().then(|| {
            let known = plugin(agent, &name, Some(folder));
            // Its commands go by the name in the manifest.
            let id = known.parts.name.clone().unwrap_or(name);
            let rules = rules.get(&id).map_or(&[][..], |rules| &rules.overrides);
            Plugin {
                enabled: is_on(rules, place),
                name: id.clone(),
                market: None,
                id,
                ..known
            }
        })
    };
    Ok(folders(root).into_iter().filter_map(known).collect())
}

/// The last rule that fits the folder counts. A rule is a folder with `/` at
/// both ends, `*` for everything inside, and `!` at the start for "off".
fn is_on(rules: &[String], place: &Path) -> bool {
    let place = format!(
        "/{}/",
        place.to_string_lossy().replace('\\', "/").trim_matches('/')
    );
    let fits = |rule: &str| match rule.strip_suffix('*') {
        Some(start) => is_start(start, &place),
        None => rule.len() == place.len() && is_start(rule, &place),
    };
    let last = rules
        .iter()
        .rev()
        .find_map(|rule| match rule.strip_prefix('!') {
            Some(rule) => fits(rule).then_some(false),
            None => fits(rule).then_some(true),
        });
    last.unwrap_or(true)
}

fn is_start(start: &str, text: &str) -> bool {
    let head = text.get(..start.len());
    head.is_some_and(|head| {
        if cfg!(windows) {
            head.eq_ignore_ascii_case(start)
        } else {
            head == start
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_rule_that_fits_counts() {
        let on = |rules: &[&str], place: &str| {
            let rules: Vec<String> = rules.iter().map(ToString::to_string).collect();
            is_on(&rules, Path::new(place))
        };
        assert!(on(&[], "/home/me"));
        assert!(!on(&["!/home/me/*"], "/home/me/work"));
        assert!(!on(&["!/home/me/*"], "/home/me"));
        assert!(on(&["!/home/me/*", "/home/me/work/*"], "/home/me/work"));
        assert!(on(&["!/home/me/*"], "/home/meg"));
        // As Gemini writes it on Windows.
        assert!(!on(&["!/C:/Users/me/*"], "C:\\Users\\me\\x"));
    }
}

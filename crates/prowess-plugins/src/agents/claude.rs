//! Claude Code: `installed_plugins.json`, and `enabledPlugins` in the settings.
//! <https://code.claude.com/docs/en/plugins/loading.md>

use super::{Problem, folders, plugin, settings, switches};
use crate::{Keeper, MarketPlace, Plugin, PluginError, Reach};
use prowess_agents::{Environment, Scope};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const AGENT: &str = "claude-code";
const KNOWN: u32 = 2;

#[derive(Deserialize)]
struct Installed {
    version: u32,
    plugins: BTreeMap<String, Vec<Copy>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Copy {
    scope: String,
    install_path: PathBuf,
    version: Option<String>,
    project_path: Option<PathBuf>,
}

pub fn root(env: &Environment) -> PathBuf {
    env.moved
        .get("CLAUDE_CODE_PLUGIN_CACHE_DIR")
        .cloned()
        .unwrap_or_else(|| env.resolve(Scope::User, Path::new(""), ".claude/plugins"))
}

pub fn installed(env: &Environment, project: Option<&Path>) -> Result<Vec<Plugin>, Problem> {
    let mut files = vec![env.resolve(Scope::User, Path::new(""), ".claude/settings.json")];
    if let Some(project) = project {
        files.push(project.join(".claude/settings.json"));
        files.push(project.join(".claude/settings.local.json"));
    }
    let switches = switches(&files)?;
    let root = root(env);
    let path = root.join("installed_plugins.json");
    let list = settings(&path)?;
    let mut all = synced(&root, &switches);
    if list.is_null() {
        return Ok(all);
    }
    let list: Installed = serde_json::from_value(list)
        .map_err(|_| (path.clone(), PluginError::Unreadable("a list of plugins")))?;
    if list.version != KNOWN {
        return Err((path, PluginError::Newer));
    }
    for (id, copies) in list.plugins {
        for copy in copies {
            let here = || copy.project_path.as_deref().zip(project);
            let reach = match copy.scope.as_str() {
                "user" | "managed" => Reach::User,
                "project" if here().is_some_and(|(a, b)| is_same(a, b)) => Reach::Project,
                "local" if here().is_some_and(|(a, b)| is_same(a, b)) => Reach::Local,
                // It belongs to another project.
                _ => continue,
            };
            let plugin = plugin(AGENT, &id, Some(copy.install_path));
            all.push(Plugin {
                reach,
                // One that nobody has turned on is off.
                enabled: switches.get(&id).copied().unwrap_or(false),
                keeper: if copy.scope == "managed" {
                    Keeper::Agent
                } else {
                    Keeper::User
                },
                version: copy
                    .version
                    .filter(|v| v != "unknown")
                    .or(plugin.version.clone()),
                ..plugin
            });
        }
    }
    Ok(all)
}

fn is_same(a: &Path, b: &Path) -> bool {
    let real = |path: &Path| std::fs::canonicalize(path).unwrap_or_else(|_| path.into());
    real(a) == real(b)
}

/// Plugins of the user's claude.ai account, which the agent keeps up to date.
fn synced(root: &Path, switches: &BTreeMap<String, bool>) -> Vec<Plugin> {
    let mut all: BTreeMap<String, Plugin> = BTreeMap::new();
    for (_, account) in folders(&root.join("synced")) {
        for (folder, path) in folders(&account) {
            // Without this file next to it, it is not complete yet.
            if !account.join(format!("{folder}.meta.json")).is_file() {
                continue;
            }
            let known = plugin(AGENT, &folder, Some(path));
            let name = known.parts.name.clone().unwrap_or(folder);
            let id = format!("{name}@synced");
            all.entry(id.clone()).or_insert(Plugin {
                enabled: switches.get(&id).copied().unwrap_or(true),
                keeper: Keeper::Account,
                market: Some("claude.ai".into()),
                id,
                name,
                ..known
            });
        }
    }
    all.into_values().collect()
}

pub fn markets(env: &Environment) -> Vec<MarketPlace> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Known {
        install_location: PathBuf,
    }
    // Only for offering more, so a list that is not understood is no problem.
    let known = settings(&root(env).join("known_marketplaces.json")).unwrap_or_default();
    let known: BTreeMap<String, Known> = serde_json::from_value(known).unwrap_or_default();
    let market = |(name, known): (String, Known)| MarketPlace {
        agent: AGENT,
        name,
        folder: known.install_location,
    };
    known.into_iter().map(market).collect()
}

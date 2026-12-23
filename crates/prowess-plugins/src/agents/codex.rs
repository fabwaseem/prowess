// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Codex: `[plugins."name@market"]` in `config.toml`, and the files in its
//! cache. <https://learn.chatgpt.com/docs/plugins.md>

use super::{Problem, folders, plugin, text};
use crate::{Keeper, MarketPlace, Plugin, PluginError};
use prowess_agents::Environment;
use std::path::{Path, PathBuf};
use toml_edit::{DocumentMut, Item, Table, value};

const AGENT: &str = "codex";
/// Next to the versions of a plugin that the user's ChatGPT account has.
const ACCOUNT_MARK: &str = ".codex-remote-plugin-install.json";
const OWN: &str = "openai-";

fn root(env: &Environment) -> PathBuf {
    env.moved
        .get("CODEX_HOME")
        .cloned()
        .unwrap_or_else(|| env.home.join(".codex"))
}

fn read(path: &Path) -> Result<DocumentMut, Problem> {
    let text = text(path)?.unwrap_or_default();
    text.parse()
        .map_err(|_| (path.into(), PluginError::Unreadable("TOML")))
}

pub fn installed(env: &Environment, _project: Option<&Path>) -> Result<Vec<Plugin>, Problem> {
    let root = root(env);
    let config = read(&root.join("config.toml"))?;
    let cache = root.join("plugins/cache");
    let known = config.get("plugins").and_then(Item::as_table_like);
    let mut all = Vec::new();
    for (id, entry) in known.into_iter().flat_map(|table| table.iter()) {
        let Some((name, market)) = id.rsplit_once('@') else {
            continue;
        };
        // A setting for something that is not here any more is no plugin.
        let Some(path) = newest(&cache.join(market).join(name)) else {
            continue;
        };
        let is_on = entry.get("enabled").and_then(Item::as_bool);
        let is_own = market.starts_with(OWN) && market != "openai-curated";
        all.push(Plugin {
            enabled: is_on.unwrap_or(true),
            keeper: if is_own { Keeper::Agent } else { Keeper::User },
            ..plugin(AGENT, id, Some(path))
        });
    }
    for (market, folder) in folders(&cache) {
        for (name, folder) in folders(&folder) {
            let id = format!("{name}@{market}");
            if !folder.join(ACCOUNT_MARK).is_file() || all.iter().any(|one| one.id == id) {
                continue;
            }
            if let Some(path) = newest(&folder) {
                let known = plugin(AGENT, &id, Some(path));
                all.push(Plugin {
                    name: known.parts.name.clone().unwrap_or(name),
                    market: Some("ChatGPT".into()),
                    keeper: Keeper::Account,
                    ..known
                });
            }
        }
    }
    Ok(all)
}

/// The version that was written last. Older ones may still be in use.
fn newest(folder: &Path) -> Option<PathBuf> {
    let has_files =
        |path: &PathBuf| std::fs::read_dir(path).is_ok_and(|mut all| all.next().is_some());
    let versions = folders(folder).into_iter().map(|(_, path)| path);
    versions.filter(has_files).max_by_key(|path| {
        let time = std::fs::metadata(path).and_then(|meta| meta.modified());
        (time.ok(), path.clone())
    })
}

/// The settings with one plugin turned on or off, and everything else as it
/// was. Codex has no command for this. Returns the file and its new text.
pub(crate) fn switched(
    env: &Environment,
    id: &str,
    on: bool,
) -> Result<(PathBuf, String), Problem> {
    let path = root(env).join("config.toml");
    let mut config = read(&path)?;
    let odd = || (path.clone(), PluginError::Unreadable("a list of plugins"));
    let plugins = config
        .entry("plugins")
        .or_insert_with(|| {
            let mut table = Table::new();
            table.set_implicit(true);
            Item::Table(table)
        })
        .as_table_like_mut()
        .ok_or_else(odd)?;
    let entry = plugins
        .entry(id)
        .or_insert_with(|| Item::Table(Table::new()));
    let entry = entry.as_table_like_mut().ok_or_else(odd)?;
    match entry.get_mut("enabled").and_then(Item::as_value_mut) {
        Some(old) => {
            let decor = old.decor().clone();
            *old = on.into();
            *old.decor_mut() = decor;
        }
        None => drop(entry.insert("enabled", value(on))),
    }
    Ok((path, config.to_string()))
}

/// Those in a folder. Codex's own come with it and are in no public place.
pub fn markets(env: &Environment) -> Vec<MarketPlace> {
    let root = root(env);
    let Ok(config) = read(&root.join("config.toml")) else {
        return Vec::new();
    };
    let known = config.get("marketplaces").and_then(Item::as_table_like);
    let market = |(name, entry): (&str, &Item)| {
        let word = |key: &str| entry.get(key).and_then(Item::as_str);
        let folder = match word("source_type")? {
            "local" => PathBuf::from(word("source")?),
            _ => root.join(".tmp/marketplaces").join(name),
        };
        (!name.starts_with(OWN)).then(|| MarketPlace {
            agent: AGENT,
            name: name.into(),
            folder,
        })
    };
    known
        .into_iter()
        .flat_map(|table| table.iter())
        .filter_map(market)
        .filter(|market| market.folder.is_dir())
        .collect()
}

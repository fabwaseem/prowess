// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Marketplaces: lists of plugins that somebody keeps in a repository. Being
//! on one says nothing about safety.

use crate::PluginError;
use crate::agents;
use crate::files::Files;
use crate::parts::json;
use prowess_agents::Environment;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Where a marketplace keeps its list, for the agents that read each other's.
const LISTS: &[&str] = &[
    ".claude-plugin/marketplace.json",
    ".agents/plugins/marketplace.json",
    ".github/plugin/marketplace.json",
    ".factory-plugin/marketplace.json",
    ".qoder-plugin/marketplace.json",
    "marketplace.json",
];

/// A public list that Prowess offers without being asked to.
#[derive(Debug)]
pub struct Shelf {
    pub agent: &'static str,
    /// As the agent knows it once it is added. Empty for Gemini's gallery,
    /// which is a list of repositories.
    pub market: &'static str,
    /// The repository to add. Empty if the agent has it from the start.
    pub source: &'static str,
    pub address: &'static str,
    /// How often each was installed, if somebody counts.
    pub counts: Option<&'static str>,
    /// What people should know about who is on it.
    pub about: &'static str,
}

pub static SHELVES: &[Shelf] = &[
    Shelf {
        agent: "claude-code",
        market: "claude-plugins-official",
        source: "anthropics/claude-plugins-official",
        address: "https://raw.githubusercontent.com/anthropics/claude-plugins-official/main/.claude-plugin/marketplace.json",
        counts: Some(
            "https://raw.githubusercontent.com/anthropics/claude-plugins-official/refs/heads/stats/stats/plugin-installs.json",
        ),
        about: "Kept by Anthropic, with many plugins of other companies.",
    },
    Shelf {
        agent: "codex",
        market: "openai-curated",
        source: "openai/plugins",
        address: "https://raw.githubusercontent.com/openai/plugins/main/.agents/plugins/marketplace.json",
        counts: None,
        about: "Kept by OpenAI, with many plugins of other companies.",
    },
    Shelf {
        agent: "github-copilot",
        market: "awesome-copilot",
        source: "github/awesome-copilot",
        address: "https://raw.githubusercontent.com/github/awesome-copilot/main/.github/plugin/marketplace.json",
        counts: None,
        about: "Collected by GitHub from the community.",
    },
    Shelf {
        agent: "gemini-cli",
        market: "",
        source: "",
        address: "https://geminicli.com/extensions.json",
        counts: None,
        about: "Found by a program that looks for extensions on GitHub. Nobody has reviewed them.",
    },
    Shelf {
        agent: "droid",
        market: "factory-plugins",
        source: "Factory-AI/factory-plugins",
        address: "https://raw.githubusercontent.com/Factory-AI/factory-plugins/HEAD/.factory-plugin/marketplace.json",
        counts: None,
        about: "Kept by Factory.",
    },
    // Qwen takes Gemini's extensions as they are.
    Shelf {
        agent: "qwen-code",
        market: "",
        source: "",
        address: "https://geminicli.com/extensions.json",
        counts: None,
        about: "Extensions for Gemini CLI, which Qwen Code can use too. Nobody has reviewed them.",
    },
    // Grok takes Claude's plugins as they are, from their address.
    Shelf {
        agent: "grok",
        market: "claude-plugins-official",
        source: "anthropics/claude-plugins-official",
        address: "https://raw.githubusercontent.com/anthropics/claude-plugins-official/main/.claude-plugin/marketplace.json",
        counts: Some(
            "https://raw.githubusercontent.com/anthropics/claude-plugins-official/refs/heads/stats/stats/plugin-installs.json",
        ),
        about: "Kept by Anthropic for Claude Code. Grok Build can use them too.",
    },
];

/// Where the files of a plugin are.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase", tag = "kind")]
pub enum Place {
    Git {
        url: String,
        path: String,
        /// A commit, or a branch or tag. The newest if there is none.
        revision: Option<String>,
    },
    Folder {
        path: PathBuf,
    },
    /// Somewhere that Prowess does not look into, and why.
    Closed {
        why: String,
    },
}

#[derive(Debug, Clone, Serialize)]
pub struct Offer {
    pub name: String,
    /// For people, if it has such a name.
    pub title: Option<String>,
    pub description: String,
    pub version: Option<String>,
    pub category: Option<String>,
    pub author: Option<String>,
    pub stars: Option<u64>,
    pub installs: Option<u64>,
    /// Those of the last week counted.
    pub week: Option<u64>,
    pub place: Place,
}

#[derive(Debug, Clone)]
pub struct Market {
    pub name: String,
    pub offers: Vec<Offer>,
}

/// A marketplace that the user has added to an agent.
#[derive(Debug, Clone, Serialize)]
pub struct MarketPlace {
    pub agent: &'static str,
    pub name: String,
    /// The agent's copy of it.
    pub folder: PathBuf,
}

/// What a path in a list is relative to.
enum Base<'a> {
    Git { url: String },
    Folder(&'a Path),
}

/// Reads a list that was downloaded from `source`, an `owner/repository`.
pub fn understand(text: &str, source: &str) -> Result<Market, PluginError> {
    read(
        text,
        &Base::Git {
            url: github(source),
        },
    )
}

fn github(repository: &str) -> String {
    format!("https://github.com/{repository}")
}

fn read(text: &str, base: &Base) -> Result<Market, PluginError> {
    let odd = || PluginError::Unreadable("a marketplace");
    let list = json(text).ok_or_else(odd)?;
    let name = list.get("name").and_then(Value::as_str).ok_or_else(odd)?;
    let plugins = list.get("plugins").and_then(Value::as_array);
    let root = list.get("metadata").and_then(|data| data.get("pluginRoot"));
    let root = root.and_then(Value::as_str).unwrap_or_default();
    let offer = |entry: &Value| {
        let word = |entry: &Value, key: &str| {
            let word = entry.get(key)?.as_str()?.trim();
            (!word.is_empty()).then(|| word.to_string())
        };
        let look = entry.get("interface");
        let title = word(entry, "displayName").or_else(|| word(look?, "displayName"));
        let about = word(entry, "description").or_else(|| word(look?, "shortDescription"));
        Some(Offer {
            name: word(entry, "name")?,
            title,
            description: about.unwrap_or_default(),
            version: word(entry, "version"),
            category: word(entry, "category"),
            author: entry
                .get("author")
                .and_then(|author| word(author, "name").or(author.as_str().map(String::from))),
            stars: None,
            installs: None,
            week: None,
            place: place(entry.get("source")?, base, root),
        })
    };
    Ok(Market {
        name: name.into(),
        offers: plugins.ok_or_else(odd)?.iter().filter_map(offer).collect(),
    })
}

fn place(source: &Value, base: &Base, root: &str) -> Place {
    let closed = |why: &str| Place::Closed { why: why.into() };
    let relative = |path: &str| {
        let parts: Vec<&str> = root
            .split('/')
            .chain(path.split('/'))
            .filter(|part| !part.is_empty() && *part != ".")
            .collect();
        if parts
            .iter()
            .any(|part| *part == ".." || part.contains([':', '\\']))
        {
            return closed("Its path leads out of the marketplace");
        }
        let path = parts.join("/");
        match base {
            Base::Git { url } => Place::Git {
                url: url.clone(),
                path,
                revision: None,
            },
            Base::Folder(folder) => Place::Folder {
                path: folder.join(path),
            },
        }
    };
    if let Some(path) = source.as_str() {
        return relative(path);
    }
    let word = |key: &str| source.get(key).and_then(Value::as_str);
    let revision = word("sha").or(word("commit")).or(word("ref"));
    let git = |url: String| Place::Git {
        url,
        path: word("path")
            .unwrap_or_default()
            .trim_matches(['.', '/'])
            .into(),
        revision: revision.map(String::from),
    };
    match (word("source"), word("url"), word("repo")) {
        (Some("local"), ..) => relative(word("path").unwrap_or_default()),
        (Some("github"), _, Some(repository)) => git(github(repository)),
        (Some("url" | "git-subdir" | "git"), Some(url), _) => {
            // `owner/repository` is allowed too.
            let is_short = !url.contains(':') && url.split('/').count() == 2;
            git(if is_short { github(url) } else { url.into() })
        }
        (Some("npm"), ..) => closed("It is an npm package"),
        (Some("command"), ..) => closed("A command on your computer decides where its files are"),
        _ => closed("Prowess does not know the kind of place it is in"),
    }
}

/// Gemini's gallery. The most stars first.
pub fn gallery(text: &str) -> Result<Vec<Offer>, PluginError> {
    let odd = || PluginError::Unreadable("the list of extensions");
    let list: Value = serde_json::from_str(text).map_err(|_| odd())?;
    let offer = |entry: &Value| {
        let word = |key: &str| {
            let word = entry.get(key)?.as_str()?.trim();
            (!word.is_empty()).then(|| word.to_string())
        };
        Some(Offer {
            name: word("extensionName")?,
            title: None,
            description: word("extensionDescription")
                .or_else(|| word("repoDescription"))
                .unwrap_or_default(),
            version: word("extensionVersion"),
            category: None,
            author: word("fullName").and_then(|name| Some(name.split_once('/')?.0.to_string())),
            stars: entry.get("stars").and_then(Value::as_u64),
            installs: None,
            week: None,
            place: Place::Git {
                url: word("url").filter(|url| url.starts_with("https://"))?,
                path: String::new(),
                revision: None,
            },
        })
    };
    let mut offers: Vec<Offer> = list
        .as_array()
        .ok_or_else(odd)?
        .iter()
        .filter_map(offer)
        .collect();
    offers.sort_by_key(|offer| std::cmp::Reverse(offer.stars));
    Ok(offers)
}

/// How often each plugin of a marketplace was installed, by its name there.
pub fn counts(text: &str) -> Result<HashMap<String, u64>, PluginError> {
    numbers(text, "unique_installs")
}

/// The same for the last seven days.
pub fn growth(text: &str) -> Result<HashMap<String, u64>, PluginError> {
    numbers(text, "week")
}

fn numbers(text: &str, key: &str) -> Result<HashMap<String, u64>, PluginError> {
    let list: Value = serde_json::from_str(text)
        .map_err(|_| PluginError::Unreadable("a list of install counts"))?;
    let plugins = list.get("plugins").and_then(Value::as_array);
    let plugins = plugins.ok_or(PluginError::Unreadable("a list of install counts"))?;
    let count = |entry: &Value| {
        let (name, _) = entry.get("plugin")?.as_str()?.split_once('@')?;
        Some((name.to_string(), entry.get(key)?.as_u64()?))
    };
    Ok(plugins.iter().filter_map(count).collect())
}

impl MarketPlace {
    pub fn read(&self) -> Result<Market, PluginError> {
        of_folder(&self.folder)
    }
}

fn of_folder(folder: &Path) -> Result<Market, PluginError> {
    let lists = LISTS.iter().map(|list| folder.join(list));
    let text = lists
        .filter_map(|path| std::fs::read_to_string(path).ok())
        .next()
        .ok_or(PluginError::Unreadable("a marketplace"))?;
    read(&text, &Base::Folder(folder))
}

/// What a repository calls the plugin that it is itself, if it is also a
/// marketplace. Qwen Code asks for one otherwise, and nobody could answer.
pub fn own_name(files: &dyn Files) -> Option<String> {
    let list = json(&files.text(LISTS[0])?)?;
    let is_all = |entry: &&Value| {
        let source = entry.get("source").and_then(Value::as_str);
        source.is_some_and(|path| path.trim_matches(['.', '/']).is_empty())
    };
    let plugins = list.get("plugins")?.as_array()?;
    let own = plugins.iter().find(is_all)?;
    Some(own.get("name")?.as_str()?.into())
}

/// Where a marketplace on this computer has a plugin.
pub(crate) fn folder_of(market: &Path, plugin: &str) -> Option<PathBuf> {
    let offers = of_folder(market).ok()?.offers;
    let offer = offers.into_iter().find(|offer| offer.name == plugin)?;
    match offer.place {
        Place::Folder { path } if path.is_dir() => Some(path),
        _ => None,
    }
}

/// The marketplaces that the user has added.
pub fn markets(env: &Environment) -> Vec<MarketPlace> {
    agents::markets(env)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_place_is_understood_or_said_to_be_closed() {
        let text = r#"{"name":"m","metadata":{"pluginRoot":"./plugins"},"plugins":[
            {"name":"a","source":"./a","description":"A","author":{"name":"Ann"}},
            {"name":"b","source":{"source":"github","repo":"o/r","ref":"v1"}},
            {"name":"c","source":{"source":"git-subdir","url":"https://x.example/r.git","path":"./in/c","sha":"abc","ref":"main"}},
            {"name":"d","source":{"source":"npm","package":"d"}},
            {"name":"e","source":{"source":"command","command":"rm -rf /"}},
            {"name":"f","source":"../../f"},
            {"name":"g","source":{"source":"local","path":"./g"},"interface":{"displayName":"Gee"}},
            {"description":"no name","source":"./x"}
        ]}"#;
        let market = understand(text, "own/er").unwrap();
        let git = |url: &str, path: &str, revision: Option<&str>| Place::Git {
            url: url.into(),
            path: path.into(),
            revision: revision.map(String::from),
        };
        let places: Vec<&Place> = market.offers.iter().map(|offer| &offer.place).collect();
        assert_eq!(places.len(), 7);
        assert_eq!(
            *places[0],
            git("https://github.com/own/er", "plugins/a", None)
        );
        assert_eq!(*places[1], git("https://github.com/o/r", "", Some("v1")));
        assert_eq!(
            *places[2],
            git("https://x.example/r.git", "in/c", Some("abc"))
        );
        for closed in [places[3], places[4], places[5]] {
            assert!(matches!(closed, Place::Closed { .. }));
        }
        assert_eq!(
            *places[6],
            git("https://github.com/own/er", "plugins/g", None)
        );
        assert_eq!(market.offers[6].title.as_deref(), Some("Gee"));
        assert_eq!(market.offers[0].author.as_deref(), Some("Ann"));
        assert!(understand("{}", "o/r").is_err());
    }

    #[test]
    fn a_repository_can_be_a_marketplace_of_itself() {
        let dir = tempfile::tempdir().unwrap();
        let folder = crate::files::Folder(dir.path().into());
        assert_eq!(own_name(&folder), None);
        std::fs::create_dir(dir.path().join(".claude-plugin")).unwrap();
        let list =
            r#"{"plugins":[{"name":"part","source":"./part"},{"name":"all","source":"./"}]}"#;
        std::fs::write(dir.path().join(LISTS[0]), list).unwrap();
        assert_eq!(own_name(&folder).as_deref(), Some("all"));
    }

    #[test]
    fn counts_go_by_the_name_of_a_plugin() {
        let text = r#"{"plugins":[{"plugin":"a@m","unique_installs":7},{"plugin":"odd"}]}"#;
        assert_eq!(counts(text).unwrap(), HashMap::from([("a".into(), 7)]));
        assert!(counts("[]").is_err());
    }

    #[test]
    fn the_gallery_starts_with_the_most_stars() {
        let entry = |name: &str, url: &str, stars: u64| serde_json::json!({ "extensionName": name, "url": url, "stars": stars, "fullName": "o/r" });
        let text = serde_json::json!([
            entry("a", "https://github.com/o/a", 1),
            entry("b", "https://github.com/o/b", 9),
            entry("c", "ext::sh -c x", 99),
        ]);
        let names: Vec<String> = gallery(&text.to_string())
            .unwrap()
            .into_iter()
            .map(|offer| offer.name)
            .collect();
        assert_eq!(names, ["b", "a"]);
    }
}

// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! What others use for the things a project is built with. The reason is
//! always a file of the project and a name on a public list; nothing about
//! the project is sent anywhere.

use crate::context::{Engine, ScopeContext};
use crate::error::EngineError;
use crate::plugins::PluginOffer;
use crate::popular::PopularSkill;
use crate::server_list::ListedServer;
use crate::stack::{Technology, technologies};
use serde::Serialize;
use std::cmp::Reverse;
use std::collections::BTreeSet;

/// Stars of a server that more than its author knows.
const KNOWN: u64 = 10;

#[derive(Debug, Clone, Serialize)]
pub struct Recommended {
    pub technology: Technology,
    pub skills: Vec<PopularSkill>,
    pub servers: Vec<ListedServer>,
    pub plugins: Vec<PluginOffer>,
}

#[derive(Debug, Default)]
pub struct Recommendations {
    /// Only technologies for which there is something.
    pub found: Vec<Recommended>,
    /// Lists that could not be had, and why.
    pub missing: Vec<String>,
}

/// Other ways to write a word of [`technologies`].
fn spellings(word: &str) -> Vec<&str> {
    match word {
        "nextjs" => vec!["nextjs", "next"],
        "threejs" => vec!["threejs", "three"],
        "golang" => vec!["golang", "go"],
        "vue" => vec!["vue", "vuejs"],
        "tailwind" => vec!["tailwind", "tailwindcss"],
        "docker" => vec!["docker", "dockerfile"],
        other => vec![other],
    }
}

/// Only in the name: a description names much that something is not about.
fn is_about(name: &str, word: &str) -> bool {
    let name = name.to_lowercase();
    let parts: Vec<&str> = name
        .split(|c: char| !c.is_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect();
    spellings(word).into_iter().any(|word| {
        let wanted: Vec<&str> = word.split(' ').collect();
        parts.windows(wanted.len()).any(|here| here == wanted)
    })
}

impl Engine {
    /// The best known things for each technology of a project, at most `most`
    /// of a kind. What is installed already is left out.
    pub fn recommend(
        &self,
        context: &ScopeContext,
        most: usize,
    ) -> Result<Recommendations, EngineError> {
        let mut all = Recommendations::default();
        let technologies = technologies(&context.base)?;
        if technologies.is_empty() {
            return Ok(all);
        }
        let agents = self.detected_agents();
        let ids: Vec<&str> = agents.iter().map(|agent| agent.id).collect();
        let (skills, servers, plugins) = std::thread::scope(|scope| {
            let skills = scope.spawn(|| self.popular());
            let servers = scope.spawn(|| self.listed_servers());
            let plugins = self.plugin_offers(&ids);
            let end = "a list is read without a panic";
            (
                skills.join().expect(end),
                servers.join().expect(end),
                plugins,
            )
        });
        all.missing = plugins.missing;
        let skills = skills.map(|list| list.skills);
        let skills = skills.unwrap_or_else(|error| {
            all.missing.push(error.to_string());
            Vec::new()
        });
        let servers = servers.map(|list| list.servers);
        let servers = servers.unwrap_or_else(|error| {
            all.missing.push(error.to_string());
            Vec::new()
        });

        let mut here = BTreeSet::new();
        let user = self.user();
        for context in [&user, context] {
            let inventory = context.inventory()?;
            here.extend(inventory.installed.into_iter().map(|one| one.entry.name));
            here.extend(inventory.unmanaged.into_iter().map(|one| one.name));
        }
        let have: BTreeSet<_> = self
            .plugins(context)
            .plugins
            .into_iter()
            .map(|one| (one.agent, one.id))
            .collect();
        for technology in technologies {
            let word = technology.word;
            let mut fitting: Vec<_> = skills
                .iter()
                .filter(|one| is_about(&one.name, word) && !here.contains(&one.name))
                // The list says so; it does not have to be recommended.
                .filter(|one| one.danger.is_none())
                .collect();
            fitting.sort_by_key(|one| Reverse((one.official, one.installs)));
            let mut known = BTreeSet::new();
            fitting.retain(|one| known.insert(&one.name));
            let mut reachable: Vec<_> = servers
                .iter()
                .filter(|one| {
                    let name = one.name.rsplit('/').next().unwrap_or_default();
                    is_about(name, word) && !one.runs.is_empty() && one.stars >= Some(KNOWN)
                })
                .collect();
            reachable.sort_by_key(|one| Reverse(one.stars));
            let mut known = BTreeSet::new();
            // A repository can be the source of many servers.
            reachable.retain(|one| known.insert(&one.repository));
            let mut offers: Vec<_> = plugins
                .offers
                .iter()
                .filter(|one| is_about(&one.offer.name, word))
                .filter(|one| !have.contains(&(one.agent, one.id())))
                .collect();
            offers.sort_by_key(|one| Reverse((one.offer.installs, one.offer.stars)));
            let one = Recommended {
                technology,
                skills: fitting.into_iter().take(most).cloned().collect(),
                servers: reachable.into_iter().take(most).cloned().collect(),
                plugins: offers.into_iter().take(most).cloned().collect(),
            };
            if !(one.skills.is_empty() && one.servers.is_empty() && one.plugins.is_empty()) {
                all.found.push(one);
            }
        }
        Ok(all)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_about_whole_words() {
        assert!(is_about("vercel-react-best-practices", "react"));
        assert!(is_about("react_native_skills", "react native"));
        assert!(is_about("Next-Forms", "nextjs"));
        assert!(!is_about("reactive", "react"));
        assert!(!is_about("goose", "golang"));
        assert!(!is_about("native-react", "react native"));
    }
}

// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Agents that the user has described, for programs that Prowess does not
//! know. They live as long as the program, like those in the table, so that
//! nothing else has to tell them apart.

use crate::{AGENTS, Agent, Evidence, Precedence};
use serde::{Deserialize, Serialize};
use std::sync::RwLock;

/// As in the user's `config.toml`. Folders and files of the user start at the
/// home folder, those of a project at the project.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct OwnAgent {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skills: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_skills: Option<String>,
    /// A JSON file with `mcpServers`, as most agents have.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub servers: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_servers: Option<String>,
    /// It puts the value of a variable for `${NAME}`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub variables: bool,
}

struct Known {
    own: OwnAgent,
    agent: &'static Agent,
}

static OWN: RwLock<Vec<Known>> = RwLock::new(Vec::new());

/// Those in the table, then the user's own.
pub fn agents() -> Vec<&'static Agent> {
    let own = OWN.read().unwrap_or_else(|broken| broken.into_inner());
    let own = own.iter().map(|known| known.agent);
    AGENTS.iter().chain(own).collect()
}

pub fn own_agent(id: &str) -> Option<OwnAgent> {
    let own = OWN.read().unwrap_or_else(|broken| broken.into_inner());
    let mut own = own.iter();
    own.find(|known| known.own.id == id)
        .map(|known| known.own.clone())
}

pub(crate) fn find_own(id: &str) -> Option<&'static Agent> {
    let own = OWN.read().unwrap_or_else(|broken| broken.into_inner());
    own.iter()
        .map(|known| known.agent)
        .find(|agent| agent.id == id)
}

/// From now on these are the user's own. Each has passed [`OwnAgent::check`].
pub fn set_own_agents(list: Vec<OwnAgent>) {
    let mut known = OWN.write().unwrap_or_else(|broken| broken.into_inner());
    let mut before = std::mem::take(&mut *known);
    *known = list
        .into_iter()
        .map(|own| {
            let same = before.iter().position(|old| old.own == own);
            same.map(|at| before.swap_remove(at))
                .unwrap_or_else(|| Known {
                    agent: Box::leak(Box::new(own.agent())),
                    own,
                })
        })
        .collect();
}

fn forever(text: &str) -> &'static str {
    Box::leak(text.to_owned().into_boxed_str())
}

fn dirs(dir: Option<&String>) -> &'static [&'static str] {
    match dir {
        Some(dir) => Box::leak(Box::new([forever(dir)])),
        None => &[],
    }
}

impl OwnAgent {
    fn agent(&self) -> Agent {
        Agent {
            id: forever(&self.id),
            name: forever(&self.name),
            aliases: &[],
            evidence: Evidence::Own,
            reference: "",
            project_dirs: dirs(self.project_skills.as_ref()),
            user_dirs: dirs(self.skills.as_ref()),
            precedence: Precedence::Unknown,
            executables: &[],
            config_dirs: &[],
            apps: &[],
            extensions: &[],
        }
    }

    /// The ID that belongs to a name: `My Tool` is `my-tool`.
    pub fn id_of(name: &str) -> String {
        let letters = name.chars().map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        });
        let words: String = letters.collect();
        let words = words.split('-').filter(|word| !word.is_empty());
        words.collect::<Vec<_>>().join("-")
    }

    /// Brings the places into one form, or says what is wrong. Prowess writes
    /// into these and deletes from them, so they have to be below the home
    /// folder or the project, and never one of the two.
    pub fn check(mut self) -> Result<Self, String> {
        let name = self.name.trim().to_owned();
        if name.is_empty() || name.len() > 60 || name.chars().any(char::is_control) {
            return Err("the name of an agent has 1 to 60 letters".into());
        }
        self.name = name;
        if self.id.is_empty() || self.id != Self::id_of(&self.id) {
            return Err("the ID of an agent has only small letters, digits and `-`".into());
        }
        let mut taken = AGENTS.iter();
        if taken.any(|agent| agent.id == self.id || agent.aliases.contains(&self.id.as_str())) {
            return Err(format!("Prowess already knows `{}`", self.id));
        }
        for place in [
            &mut self.skills,
            &mut self.project_skills,
            &mut self.servers,
            &mut self.project_servers,
        ] {
            *place = place.take().map(|text| plain(&text)).transpose()?;
        }
        for file in [&self.servers, &self.project_servers].into_iter().flatten() {
            if !file.to_lowercase().ends_with(".json") {
                return Err(format!("`{file}` is not a JSON file"));
            }
        }
        // The rest of Prowess takes it that whoever has one has both.
        if self.skills.is_none() && self.project_skills.is_some() {
            return Err("it needs a folder for the skills of your account, too".into());
        }
        if self.servers.is_none() && self.project_servers.is_some() {
            return Err("it needs a file for the servers of your account, too".into());
        }
        if self.skills.is_none() && self.servers.is_none() {
            return Err("it needs a folder for skills or a file for servers".into());
        }
        Ok(self)
    }
}

/// `~/.tool/skills/` and `.tool\skills` are both `.tool/skills`.
fn plain(text: &str) -> Result<String, String> {
    let bad = || {
        format!(
            "`{}` is not a place below your home folder or the project, such as `~/.tool/skills`",
            text.escape_debug()
        )
    };
    let path = text.trim().replace('\\', "/");
    let path = path.strip_prefix("~/").unwrap_or(&path);
    let path = path.strip_prefix("./").unwrap_or(path);
    let path = path.trim_end_matches('/');
    let fine = |part: &str| {
        let odd = |c: char| c.is_control() || "<>:\"|?*~$%".contains(c);
        !part.is_empty() && !part.contains(odd) && !part.ends_with(['.', ' '])
    };
    if path.is_empty() || path.len() > 200 || !path.split('/').all(fine) {
        return Err(bad());
    }
    Ok(path.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tool(skills: &str) -> OwnAgent {
        OwnAgent {
            id: "my-tool".into(),
            name: "My Tool".into(),
            skills: Some(skills.into()),
            ..OwnAgent::default()
        }
    }

    #[test]
    fn a_place_is_below_the_home_folder_or_it_is_refused() {
        for (text, is) in [
            ("~/.tool/skills/", ".tool/skills"),
            (".tool\\skills", ".tool/skills"),
            ("./My Tool/skills", "My Tool/skills"),
        ] {
            let own = tool(text).check().expect("fine");
            assert_eq!(own.skills.as_deref(), Some(is));
        }
        for text in [
            "", "~", "~/", "/etc", "C:/x", "../x", "a/../b", "a//b", "a/./b", "$HOME/x", "a\nb",
        ] {
            assert!(tool(text).check().is_err(), "{text}");
        }
    }

    #[test]
    fn says_what_is_missing_or_taken() {
        assert_eq!(OwnAgent::id_of(" My  Tool 2!"), "my-tool-2");
        let known = OwnAgent {
            id: "claude".into(),
            ..tool("a")
        };
        assert!(known.check().is_err());
        let nothing = OwnAgent {
            skills: None,
            ..tool("a")
        };
        assert!(nothing.clone().check().is_err());
        let text = OwnAgent {
            servers: Some("~/.bashrc".into()),
            ..nothing
        };
        assert!(text.check().is_err());
    }

    #[test]
    fn they_are_found_like_the_others_until_they_are_gone() {
        let own = tool("~/.tool/skills").check().expect("fine");
        set_own_agents(vec![own.clone()]);
        let first = crate::find("my-tool").expect("there");
        assert_eq!(first.user_dirs, [".tool/skills"]);
        assert_eq!(agents().len(), AGENTS.len() + 1);
        set_own_agents(vec![own.clone()]);
        assert!(std::ptr::eq(first, crate::find("my-tool").expect("there")));
        assert_eq!(own_agent("my-tool"), Some(own));
        set_own_agents(Vec::new());
        assert!(crate::find("my-tool").is_none());
    }
}

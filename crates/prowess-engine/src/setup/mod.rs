// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Everything of a user account in a folder, for another computer.
//!
//! What can be fetched again is only named: skills by their exact commit,
//! servers and plugins by how they are reached. Skills that exist only here
//! are copied. Keys are never in it.

mod load;
mod save;

use crate::sets::Member;
use crate::wanted_plugins::{self, Listed};
use prowess_agents::find;
use prowess_core::is_valid_name;
use prowess_servers::{Link, is_server_name};
use std::collections::{BTreeMap, BTreeSet};
use toml_edit::{Array, ArrayOfTables, DocumentMut, Item, Table, TableLike, value};

pub use load::SetupPlan;
pub use save::{Missing, SavedSetup};

const FILE: &str = "prowess-setup.toml";
const LOCK: &str = "prowess.lock";
const SKILLS: &str = "skills";
const INSTRUCTIONS: &str = "instructions";
const HEADER: &str = "# Written by `prowess setup save`. `prowess setup load` reads it on another computer.\n# There are no keys in it. Look through it all the same before you share it.\n\n";

/// `prowess-setup.toml`.
#[derive(Debug, Default, PartialEq)]
struct Setup {
    /// One set, for somebody else: whoever loads it has other agents.
    shared: bool,
    agents: Vec<&'static str>,
    skills: Vec<OwnSkill>,
    servers: Vec<SavedServer>,
    plugins: Vec<Listed>,
    plugins_off: Vec<Listed>,
    /// The file as the agents know it, and where its text is in the setup.
    instructions: BTreeMap<String, String>,
    sets: Vec<(String, BTreeSet<Member>)>,
}

/// A skill whose files are in the setup.
#[derive(Debug, PartialEq)]
struct OwnSkill {
    name: String,
    agents: Vec<&'static str>,
    off: bool,
}

#[derive(Debug, PartialEq)]
struct SavedServer {
    name: String,
    agents: Vec<&'static str>,
    /// Those of the agents that have it turned off.
    off: Vec<&'static str>,
    link: Link,
}

impl Setup {
    fn render(&self) -> String {
        let list = |ids: &[&str]| value(ids.iter().copied().collect::<Array>());
        let mut document = DocumentMut::new();
        document.insert("version", value(1));
        if self.shared {
            document.insert("shared", value(true));
        } else {
            document.insert("agents", list(&self.agents));
        }
        let mut skills = ArrayOfTables::new();
        for skill in &self.skills {
            let mut table = Table::new();
            table.insert("name", value(&skill.name));
            table.insert("agents", list(&skill.agents));
            if skill.off {
                table.insert("off", value(true));
            }
            skills.push(table);
        }
        let mut servers = ArrayOfTables::new();
        for server in &self.servers {
            // Without a key in it there is always one.
            let Some(link) = server.link.to_toml() else {
                continue;
            };
            let mut table = Table::new();
            table.insert("name", value(&server.name));
            table.insert("server", link);
            table.insert("agents", list(&server.agents));
            if !server.off.is_empty() {
                table.insert("off", list(&server.off));
            }
            servers.push(table);
        }
        let mut sets = ArrayOfTables::new();
        for (name, members) in &self.sets {
            let mut table = Table::new();
            table.insert("name", value(name));
            let mut plugins = Vec::new();
            for (key, is) in [("skills", true), ("servers", false)] {
                let names = members.iter().filter_map(|member| match member {
                    Member::Skill { name } if is => Some(name),
                    Member::Server { name } if !is => Some(name),
                    _ => None,
                });
                let names: Array = names.collect();
                if !names.is_empty() {
                    table.insert(key, value(names));
                }
            }
            for member in members {
                if let Member::Plugin { name, agent } = member
                    && let Some(agent) = find(agent)
                {
                    plugins.push(Listed {
                        agent: agent.id,
                        id: name.clone(),
                    });
                }
            }
            if !plugins.is_empty() {
                table.insert("plugins", inline(&plugins));
            }
            sets.push(table);
        }
        for (key, all) in [("skills", skills), ("servers", servers), ("sets", sets)] {
            if !all.is_empty() {
                document.insert(key, Item::ArrayOfTables(all));
            }
        }
        let lists = [
            ("plugins", &self.plugins),
            ("plugins-off", &self.plugins_off),
        ];
        for (key, all) in lists.into_iter().filter(|(_, all)| !all.is_empty()) {
            document.insert(key, Item::Table(wanted_plugins::write(all)));
        }
        if !self.instructions.is_empty() {
            let pairs = self.instructions.iter();
            let table: Table = pairs.map(|(name, file)| (name, value(file))).collect();
            document.insert("instructions", Item::Table(table));
        }
        format!("{HEADER}{document}")
    }

    /// It may come from anywhere, so every name that becomes a path is checked.
    fn parse(text: &str) -> Result<Self, String> {
        let document: DocumentMut = text
            .parse()
            .map_err(|error: toml_edit::TomlError| error.message().to_string())?;
        match document.get("version").and_then(Item::as_integer) {
            Some(1) => {}
            Some(other) => {
                return Err(format!(
                    "it has version {other}, and this Prowess reads version 1"
                ));
            }
            None => return Err("it has no version".into()),
        }
        let mut setup = Self {
            shared: document
                .get("shared")
                .and_then(Item::as_bool)
                .unwrap_or(false),
            agents: agents(document.as_table(), "agents")?,
            ..Self::default()
        };
        for table in tables(&document, SKILLS)? {
            let name = name(table)?;
            if !is_valid_name(&name) {
                return Err(format!(
                    "`{}` is not the name of a skill",
                    name.escape_debug()
                ));
            }
            setup.skills.push(OwnSkill {
                name,
                agents: agents(table, "agents")?,
                off: table.get("off").and_then(Item::as_bool).unwrap_or(false),
            });
        }
        for table in tables(&document, "servers")? {
            let name = name(table)?;
            if !is_server_name(&name) {
                return Err(format!(
                    "`{}` is not the name of a server",
                    name.escape_debug()
                ));
            }
            let link = table.get("server").ok_or("a server has no address")?;
            setup.servers.push(SavedServer {
                link: Link::from_toml(link).map_err(|why| format!("server `{name}`: {why}"))?,
                name,
                agents: agents(table, "agents")?,
                off: agents(table, "off")?,
            });
        }
        for table in tables(&document, "sets")? {
            let mut members = BTreeSet::new();
            members.extend(
                texts(table, "skills")?
                    .into_iter()
                    .map(|name| Member::Skill { name }),
            );
            members.extend(
                texts(table, "servers")?
                    .into_iter()
                    .map(|name| Member::Server { name }),
            );
            members.extend(
                plugins(table, "plugins")?
                    .into_iter()
                    .map(|one| Member::Plugin {
                        name: one.id,
                        agent: one.agent.into(),
                    }),
            );
            setup.sets.push((name(table)?, members));
        }
        setup.plugins = plugins(document.as_table(), "plugins")?;
        setup.plugins_off = plugins(document.as_table(), "plugins-off")?;
        if let Some(item) = document.get(INSTRUCTIONS) {
            let table = item
                .as_table_like()
                .ok_or("`instructions` is not a table")?;
            for (name, file) in table.iter() {
                let file = file
                    .as_str()
                    .ok_or("`instructions` has something else than names")?;
                setup.instructions.insert(name.into(), file.into());
            }
        }
        Ok(setup)
    }
}

fn inline(plugins: &[Listed]) -> Item {
    value(wanted_plugins::write(plugins).into_inline_table())
}

fn tables<'a>(document: &'a DocumentMut, key: &str) -> Result<Vec<&'a Table>, String> {
    let Some(item) = document.get(key) else {
        return Ok(Vec::new());
    };
    let all = item.as_array_of_tables();
    let all = all.ok_or_else(|| format!("`{key}` is not a list of tables"))?;
    Ok(all.iter().collect())
}

fn name(table: &Table) -> Result<String, String> {
    let name = table.get("name").and_then(Item::as_str);
    name.map(String::from)
        .ok_or_else(|| "something in it has no name".into())
}

fn texts(table: &Table, key: &str) -> Result<Vec<String>, String> {
    let Some(item) = table.get(key) else {
        return Ok(Vec::new());
    };
    let all = item.as_array().and_then(|list| {
        let text = |one: &toml_edit::Value| one.as_str().map(String::from);
        list.iter().map(text).collect()
    });
    all.ok_or_else(|| format!("`{key}` is not a list of names"))
}

/// Those that this Prowess knows. A newer one can know more.
fn agents(table: &Table, key: &str) -> Result<Vec<&'static str>, String> {
    let ids = texts(table, key)?;
    Ok(ids.iter().filter_map(|id| Some(find(id)?.id)).collect())
}

fn plugins(table: &Table, key: &str) -> Result<Vec<Listed>, String> {
    let Some(item) = table.get(key) else {
        return Ok(Vec::new());
    };
    let table: &dyn TableLike = item
        .as_table_like()
        .ok_or_else(|| format!("`{key}` is not a table"))?;
    wanted_plugins::read(table)
}

#[cfg(test)]
mod tests {
    use super::*;
    use prowess_servers::Value;

    #[test]
    fn what_is_written_is_read_again() {
        let plugin = Listed {
            agent: "claude-code",
            id: "a@m".into(),
        };
        let setup = Setup {
            shared: false,
            agents: vec!["claude-code", "codex"],
            skills: vec![OwnSkill {
                name: "mine".into(),
                agents: vec!["codex"],
                off: true,
            }],
            servers: vec![SavedServer {
                name: "docs".into(),
                agents: vec!["claude-code", "codex"],
                off: vec!["codex"],
                link: Link::Http {
                    url: "https://a.example/mcp".into(),
                    headers: [("X".to_string(), Value::variable("KEY"))].into(),
                },
            }],
            plugins: vec![plugin.clone()],
            plugins_off: vec![plugin.clone()],
            instructions: [(
                ".claude/CLAUDE.md".to_string(),
                "instructions/1.md".to_string(),
            )]
            .into(),
            sets: vec![(
                "Work".into(),
                [
                    Member::Skill {
                        name: "mine".into(),
                    },
                    Member::Server {
                        name: "docs".into(),
                    },
                    Member::Plugin {
                        name: "a@m".into(),
                        agent: "claude-code".into(),
                    },
                ]
                .into(),
            )],
        };
        let text = setup.render();
        assert_eq!(Setup::parse(&text).unwrap(), setup, "{text}");
        let empty = Setup::default();
        assert_eq!(Setup::parse(&empty.render()).unwrap(), empty);
    }

    #[test]
    fn a_hostile_file_is_refused() {
        for bad in [
            "",
            "version = 2",
            "version = 1\n[[skills]]\nname = \"../x\"",
            "version = 1\n[[skills]]",
            "version = 1\nskills = 1",
            "version = 1\n[[servers]]\nname = \"a b\"\nserver = \"https://a.example\"",
            "version = 1\n[[servers]]\nname = \"a\"\nserver = \"ftp://a\"",
            "version = 1\n[plugins]\ncodex = [\"--x\"]",
        ] {
            assert!(Setup::parse(bad).is_err(), "{bad}");
        }
        let newer = Setup::parse("version = 1\nagents = [\"claude\", \"from-the-future\"]");
        assert_eq!(newer.unwrap().agents, ["claude-code"]);
    }
}

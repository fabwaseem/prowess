// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Everything installed as one list, for tools that keep track of what
//! software is made of. No folders and no commands: they would tell who made
//! the list, and may have a key in them.

use crate::context::{Engine, ScopeContext};
use crate::error::EngineError;
use prowess_agents::Scope;
use prowess_plugins::Reach;
use prowess_servers::{Index, Link, Release};
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PartOf {
    Skill,
    Server,
    Plugin,
}

/// One thing in the list. What is not known is left out, not guessed.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Component {
    pub kind: PartOf,
    pub name: String,
    pub version: Option<String>,
    /// <https://github.com/package-url/purl-spec>
    pub purl: Option<String>,
    /// Where it can be had.
    pub source: Option<String>,
    pub revision: Option<String>,
    /// Ours, over names and contents of all files. Not of an archive.
    pub checksum: Option<String>,
    /// The host of a server that runs elsewhere. The rest of an address can be
    /// a key.
    pub address: Option<String>,
    /// For plugins, whose it is.
    pub agent: Option<String>,
}

/// Everything but letters, digits and `-._~`, as purl wants it.
fn coded(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            out.push(byte.into());
        } else {
            out += &format!("%{byte:02X}");
        }
    }
    out
}

fn of_release(release: &Release) -> String {
    let kind = match release.index {
        Index::Npm => "npm",
        Index::Pypi => "pypi",
    };
    let name: Vec<String> = release.name.split('/').map(coded).collect();
    let version = release.version.as_deref();
    let version = version.map(|version| format!("@{}", coded(version)));
    format!(
        "pkg:{kind}/{}{}",
        name.join("/"),
        version.unwrap_or_default()
    )
}

/// Only for sources on GitHub: purl has no type for the others.
fn of_source(source: &str, revision: Option<&str>, path: &str) -> Option<String> {
    let repository = source.strip_prefix("github:")?.to_lowercase();
    let name: Vec<String> = repository.split('/').map(coded).collect();
    let revision = revision.map(|id| format!("@{}", coded(id)));
    let path: Vec<String> = path
        .split('/')
        .filter(|part| !part.is_empty())
        .map(coded)
        .collect();
    let path = if path.is_empty() {
        String::new()
    } else {
        format!("#{}", path.join("/"))
    };
    Some(format!(
        "pkg:github/{}{}{path}",
        name.join("/"),
        revision.unwrap_or_default()
    ))
}

/// Of a `path:` source nobody else can make anything.
fn address_of(source: &str) -> Option<String> {
    let (kind, rest) = source.split_once(':')?;
    match kind {
        "github" => Some(format!("https://github.com/{rest}")),
        "gitlab" => Some(format!("https://gitlab.com/{rest}")),
        "web" => Some(format!("https://{rest}")),
        "git" if rest.starts_with("https://") => Some(rest.into()),
        _ => None,
    }
}

fn host(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    let name = rest.split(['/', '?', '#', '\\']).next()?;
    let name = name.rsplit('@').next()?;
    let plain = |c: char| c.is_ascii_alphanumeric() || ".-:[]".contains(c);
    (!name.is_empty() && name.chars().all(plain)).then(|| format!("{scheme}://{name}"))
}

impl Engine {
    /// The skills, servers and plugins of one place, in a fixed order.
    pub fn parts_list(&self, context: &ScopeContext) -> Result<Vec<Component>, EngineError> {
        let mut all = BTreeSet::new();
        let nothing = |kind, name: String| Component {
            kind,
            name,
            version: None,
            purl: None,
            source: None,
            revision: None,
            checksum: None,
            address: None,
            agent: None,
        };
        let inventory = context.inventory()?;
        for skill in inventory.installed {
            let entry = skill.entry;
            all.insert(Component {
                version: entry.version,
                purl: of_source(&entry.source, entry.revision.as_deref(), &entry.path),
                source: address_of(&entry.source),
                revision: entry.revision,
                checksum: Some(entry.checksum),
                ..nothing(PartOf::Skill, entry.name)
            });
        }
        for skill in inventory.unmanaged {
            all.insert(nothing(PartOf::Skill, skill.name));
        }
        for copy in self.servers(context).servers {
            let mut one = nothing(PartOf::Server, copy.entry.name);
            if let Ok(link) = &copy.entry.link {
                match link {
                    Link::Local { .. } => {
                        if let Some(release) = link.release() {
                            one.purl = Some(of_release(&release));
                            one.version = release.version;
                        }
                    }
                    Link::Http { url, .. } | Link::Sse { url, .. } => one.address = host(url),
                }
            }
            all.insert(one);
        }
        let plugins = self.plugins(context).plugins.into_iter();
        for plugin in plugins.filter(|plugin| match context.scope {
            // What someone has for themselves is not part of the project.
            Scope::Project => plugin.reach == Reach::Project,
            Scope::User => plugin.reach == Reach::User,
        }) {
            all.insert(Component {
                version: plugin.version,
                agent: Some(plugin.agent.into()),
                ..nothing(PartOf::Plugin, plugin.id)
            });
        }
        Ok(all.into_iter().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn purls_are_as_the_specification_wants_them() {
        let release = Release {
            index: Index::Npm,
            name: "@playwright/mcp".into(),
            version: Some("1.2.3".into()),
        };
        assert_eq!(of_release(&release), "pkg:npm/%40playwright/mcp@1.2.3");
        assert_eq!(
            of_source("github:Anthropics/Skills", Some("abc"), "skills/my pdf").as_deref(),
            Some("pkg:github/anthropics/skills@abc#skills/my%20pdf")
        );
        assert_eq!(of_source("path:C:/Users/me/x", None, ""), None);
        assert_eq!(address_of("path:C:/Users/me/x"), None);
        let bare = host("https://me:pass@mcp.example.com:8080/s/a-key/mcp?key=x");
        assert_eq!(bare.as_deref(), Some("https://mcp.example.com:8080"));
        assert_eq!(host("https://${HOST}/mcp"), None);
    }
}

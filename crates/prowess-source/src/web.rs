// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Skills published by a website, following the Agent Skills discovery draft,
//! version 0.2.0: an index at a fixed address names one file or archive per
//! skill, with its SHA-256.
//!
//! The checksum shows that a file is the one the index means. It does not
//! show who wrote it: whoever controls the website controls both.

use crate::archive::{Unpack, unpack};
use crate::http::{Http, is_loopback};
use crate::{SourceError, Stop};
use prowess_core::{FileSet, Limits, SKILL_FILE, Skill, is_valid_name, sha256_hex};
use serde::Deserialize;
use std::time::Duration;

const INDEX: &str = "/.well-known/agent-skills/index.json";
pub(crate) const SCHEMA: &str = "https://schemas.agentskills.io/discovery/0.2.0/schema.json";
const MAX_INDEX_BYTES: u64 = 5 * 1024 * 1024;
const MAX_SKILLS: usize = 5_000;
const TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub(crate) struct Entry {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    digest: String,
}

#[derive(Deserialize)]
struct Index {
    #[serde(rename = "$schema")]
    schema: Option<String>,
    skills: Vec<Entry>,
}

/// One website's index, as it was when opened.
#[derive(Debug)]
pub(crate) struct Site {
    http: Http,
    /// Such as `https://example.com`.
    base: String,
    pub entries: Vec<Entry>,
    stop: Option<Stop>,
}

pub(crate) fn check_host(host: &str) -> Result<(), String> {
    let (name, port) = host.split_once(':').unwrap_or((host, "443"));
    let label = |label: &str| {
        let inside = label
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-');
        !label.is_empty() && inside && !label.starts_with('-') && !label.ends_with('-')
    };
    let named = name.split('.').all(label) && (name.contains('.') || is_loopback(name));
    if named && port.parse::<u16>().is_ok() {
        Ok(())
    } else {
        Err(format!(
            "`{}` is not the name of a website",
            host.escape_debug()
        ))
    }
}

impl Site {
    pub fn open(host: &str, stop: Option<Stop>) -> Result<Self, SourceError> {
        let local = is_loopback(host);
        let scheme = if local { "http" } else { "https" };
        let mut site = Self {
            http: Http::new(local, TIMEOUT),
            base: format!("{scheme}://{host}"),
            entries: Vec::new(),
            stop,
        };
        let bytes = site.get(&format!("{}{INDEX}", site.base), MAX_INDEX_BYTES)?;
        site.entries = read_index(&bytes).map_err(|detail| site.error(detail))?;
        Ok(site)
    }

    fn error(&self, detail: String) -> SourceError {
        SourceError::Web {
            site: self.base.clone(),
            detail,
        }
    }

    fn get(&self, url: &str, limit: u64) -> Result<Vec<u8>, SourceError> {
        self.http
            .get_until(url, limit, self.stop.as_ref())
            .map_err(|detail| self.error(detail))?
            .ok_or(SourceError::Stopped)
    }

    /// Downloads one skill, checks it against the index, and unpacks it.
    pub fn load(&self, name: &str, limits: &Limits) -> Result<FileSet, SourceError> {
        let entry = self.entries.iter().find(|entry| entry.name == name);
        let entry = entry.ok_or_else(|| SourceError::NoSkillAt(name.into()))?;
        let url = resolve(&self.base, &entry.url).map_err(|detail| self.error(detail))?;
        let bytes = self.get(&url, limits.max_total_bytes)?;
        if format!("sha256:{}", sha256_hex(&bytes)) != entry.digest {
            let detail = format!("{url} is not the file that the index describes");
            return Err(self.error(detail));
        }
        let files = match entry.kind.as_str() {
            "skill-md" => {
                let mut files = FileSet::new();
                files.insert(SKILL_FILE, bytes, false, limits)?;
                files
            }
            "archive" => unpack(&bytes, limits).map_err(|error| match error {
                Unpack::Files(error) => error.into(),
                Unpack::Archive(detail) => self.error(format!("cannot unpack {url}: {detail}")),
            })?,
            kind => {
                let kind = kind.escape_debug();
                return Err(self.error(format!("`{name}` has the unknown type `{kind}`")));
            }
        };
        let inside = files.get(SKILL_FILE).map(|file| Skill::parse(&file.bytes));
        match inside {
            None => Err(SourceError::NoSkillAt(name.into())),
            // Whoever chose a skill by its name in the index gets that one.
            Some(Ok(skill)) if skill.name != name => {
                let other = skill.name.escape_debug().to_string();
                Err(self.error(format!(
                    "`{name}` turned out to be a skill called `{other}`"
                )))
            }
            Some(_) => Ok(files),
        }
    }
}

pub(crate) fn read_index(bytes: &[u8]) -> Result<Vec<Entry>, String> {
    let index: Index = serde_json::from_slice(bytes)
        .map_err(|error| format!("its list of skills cannot be read: {error}"))?;
    match index.schema.as_deref() {
        Some(SCHEMA) => {}
        Some(other) => {
            let other = other.escape_debug();
            return Err(format!(
                "its list of skills has an unknown format, `{other}`"
            ));
        }
        None => {
            return Err("its list of skills has the old format, which has no checksums".into());
        }
    }
    if index.skills.len() > MAX_SKILLS {
        return Err(format!("it lists more than {MAX_SKILLS} skills"));
    }
    let mut entries = index.skills;
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    if let Some(bad) = entries.iter().find(|entry| !is_valid_name(&entry.name)) {
        let name = bad.name.escape_debug();
        return Err(format!("it lists a skill with the invalid name `{name}`"));
    }
    if let Some(twice) = entries.windows(2).find(|pair| pair[0].name == pair[1].name) {
        return Err(format!("it lists `{}` twice", twice[0].name));
    }
    Ok(entries)
}

/// The address of a file, given relative to the index.
fn resolve(base: &str, url: &str) -> Result<String, String> {
    let bad = |c: char| c.is_whitespace() || c.is_control() || c == '\\' || c == '@';
    if url.is_empty() || url.contains(bad) || url.split('/').any(|part| part == "..") {
        return Err(format!("`{}` is not a usable address", url.escape_debug()));
    }
    if url.starts_with("https://") || url.starts_with(&format!("{base}/")) {
        return Ok(url.into());
    }
    if url.contains("://") || url.starts_with("//") {
        return Err(format!("{url} does not use https"));
    }
    if url.starts_with('/') {
        return Ok(format!("{base}{url}"));
    }
    let folder = INDEX.trim_end_matches("index.json");
    Ok(format!("{base}{folder}{url}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn addresses() {
        let at = |url: &str| resolve("https://a.b", url);
        let folder = "https://a.b/.well-known/agent-skills/";
        assert_eq!(at("/x.md").unwrap(), "https://a.b/x.md");
        assert_eq!(at("x/SKILL.md").unwrap(), format!("{folder}x/SKILL.md"));
        assert_eq!(at("https://c.d/x").unwrap(), "https://c.d/x");
        for bad in [
            "",
            "//c.d/x",
            "http://c.d/x",
            "file:///x",
            "../x",
            "https://u@c.d/x",
        ] {
            assert!(at(bad).is_err(), "{bad}");
        }
        for good in ["example.com", "a-b.example.com:8443", "localhost:80"] {
            assert!(check_host(good).is_ok(), "{good}");
        }
        for bad in [
            "", "example", "a..b", "u@a.b", "a.b/c", "a.b:x", "-a.b", "a b.c",
        ] {
            assert!(check_host(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn indexes() {
        let index = |schema: &str, names: &[&str]| {
            let skills: Vec<_> = names
                .iter()
                .map(|name| serde_json::json!({ "name": name, "extra": 1 }))
                .collect();
            let index = serde_json::json!({ "$schema": schema, "skills": skills });
            read_index(index.to_string().as_bytes())
        };
        assert_eq!(index(SCHEMA, &["b", "a"]).unwrap()[0].name, "a");
        for (schema, names) in [
            ("https://x/0.3.0", &["a"][..]),
            (SCHEMA, &["a", "a"]),
            (SCHEMA, &["../a"]),
        ] {
            assert!(index(schema, names).is_err());
        }
        assert!(read_index(b"{\"skills\":[]}").unwrap_err().contains("old"));
        assert!(read_index(b"<html>").is_err());
    }
}

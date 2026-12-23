// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Dependencies between skills.
//!
//! A skill names what it needs in its `metadata`, under `prowess-requires`.
//! One name is one folder, so there is one version of each skill. The newest
//! version that suits everyone is taken; when there is none, the error names
//! who asked for what. Older versions of the skills that ask are not tried,
//! so the result is easy to predict.

use crate::context::{Engine, ScopeContext};
use crate::error::EngineError;
use crate::lockfile::{LockEntry, Lockfile};
use crate::ops::{Fetched, Selection, lock_source, usable, version_of};
use crate::plan::Planner;
use prowess_agents::{Agent, find, place};
use prowess_core::{Skill, is_valid_name};
use prowess_source::{Origin, Requested, SourceError, SourceSpec};
use semver::{Version, VersionReq};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;
use std::rc::Rc;

const FIELD: &str = "prowess-requires";
const MAX_REQUIREMENTS: usize = 50;
/// Each round settles one skill. Far more than any sensible project needs.
const MAX_ROUNDS: usize = 1_000;

/// One skill that another one needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Requirement {
    pub name: String,
    pub source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requested: Option<String>,
}

impl Requirement {
    fn request(&self) -> Result<Requested, String> {
        parse_request(self.requested.as_deref())
    }

    /// Requirements come from downloaded files, and from lockfiles that
    /// arrive with a cloned project.
    pub(crate) fn check(&self, needed_by: &LockEntry) -> Result<(), String> {
        if !is_valid_name(&self.name) {
            return Err("the name of a required skill is not valid".into());
        }
        let origin = Origin::from_id(&self.source, Path::new("")).map_err(|e| e.to_string())?;
        let local = origin.is_local();
        let trusted = Origin::from_id(&needed_by.source, Path::new(""));
        let trusted = trusted.is_ok_and(|origin| origin.is_local());
        if local && !trusted {
            return Err("a downloaded skill may not require one from this computer".into());
        }
        self.request().map(drop)
    }
}

pub(crate) fn parse_request(text: Option<&str>) -> Result<Requested, String> {
    text.map_or(Ok(Requested::Default), Requested::parse)
}

fn text_of(requested: &Requested) -> Option<String> {
    Some(requested.to_string()).filter(|text| !text.is_empty())
}

/// Reads what `skill`, installed as `entry`, needs. Each item is a source with
/// a skill (`owner/repo/skill@^1`), `skill=<git URL>#<version>`, or only the
/// name of another skill in the same source.
pub(crate) fn requirements(
    skill: &Skill,
    entry: &LockEntry,
) -> Result<Vec<Requirement>, EngineError> {
    let field = skill.fields.get("metadata").and_then(|map| map.get(FIELD));
    let Some(field) = field else {
        return Ok(Vec::new());
    };
    let fail = |item: &str, reason: String| EngineError::BadRequirement {
        name: entry.name.clone(),
        item: item.into(),
        reason,
    };
    let text = field
        .as_str()
        .ok_or_else(|| fail(FIELD, "it is not text".into()))?;
    let mut found: BTreeMap<String, Requirement> = BTreeMap::new();
    for item in text.split([',', ' ', '\t', '\r', '\n']) {
        if item.is_empty() {
            continue;
        }
        let requirement = parse_item(item, entry).map_err(|reason| fail(item, reason))?;
        requirement.check(entry).map_err(|why| fail(item, why))?;
        if requirement.name == entry.name {
            return Err(fail(item, "a skill cannot need itself".into()));
        }
        if found
            .insert(requirement.name.clone(), requirement)
            .is_some()
        {
            return Err(fail(item, "it is listed twice".into()));
        }
    }
    if found.len() > MAX_REQUIREMENTS {
        return Err(fail(
            FIELD,
            format!("it lists more than {MAX_REQUIREMENTS} skills"),
        ));
    }
    Ok(found.into_values().collect())
}

fn parse_item(item: &str, entry: &LockEntry) -> Result<Requirement, String> {
    if is_valid_name(item) {
        return Ok(Requirement {
            name: item.into(),
            source: entry.source.clone(),
            requested: entry.deciding().map(String::from),
        });
    }
    let (name, source) = match item.split_once('=') {
        Some((name, source)) if is_valid_name(name) => (Some(name.to_string()), source),
        _ => (None, item),
    };
    let spec = SourceSpec::parse(source).map_err(|error| error.reason)?;
    if matches!(spec.origin, Origin::Local(_)) {
        return Err("a path means nothing on other computers; name a repository".into());
    }
    let folder = spec
        .skill
        .as_deref()
        .and_then(|path| path.rsplit('/').next());
    let name = name
        .or_else(|| folder.map(String::from))
        .ok_or("it does not say which skill; use owner/repository/skill")?;
    Ok(Requirement {
        name,
        source: spec.origin.id(),
        requested: text_of(&spec.requested),
    })
}

/// One request that satisfies all of them. `None` if there is none.
fn combine(requests: &[Requested]) -> Option<Requested> {
    let mut ranges: Vec<&VersionReq> = Vec::new();
    let mut fixed: Option<&Requested> = None;
    for request in requests {
        match request {
            Requested::Default => {}
            Requested::Range(range) if ranges.contains(&range) => {}
            Requested::Range(range) => ranges.push(range),
            other if fixed.is_none_or(|fixed| fixed == other) => fixed = Some(other),
            _ => return None,
        }
    }
    match (fixed, ranges.as_slice()) {
        (None, []) => Some(Requested::Default),
        (Some(fixed), []) => Some(fixed.clone()),
        (Some(Requested::Ref(tag)), ranges) => {
            let version = tag_version(tag)?;
            let suits = ranges.iter().all(|range| range.matches(&version));
            suits.then(|| Requested::Ref(tag.clone()))
        }
        (Some(_), _) => None,
        (None, ranges) => {
            let mut comparators: Vec<_> = ranges
                .iter()
                .flat_map(|range| range.comparators.clone())
                .collect();
            // The order in which skills are found must not reach the lockfile.
            comparators.sort_by_key(ToString::to_string);
            comparators.dedup();
            Some(Requested::Range(VersionReq { comparators }))
        }
    }
}

pub(crate) fn tag_version(tag: &str) -> Option<Version> {
    Version::parse(tag.strip_prefix('v').unwrap_or(tag)).ok()
}

/// True if the installed revision is a right answer to `wanted`.
fn satisfies(entry: &LockEntry, wanted: &Requested) -> bool {
    let deciding = parse_request(entry.deciding()).unwrap_or_default();
    if *wanted == Requested::Default || deciding == *wanted {
        return true;
    }
    // Only a version that came from a tag counts, not the author's claim.
    let version = match &deciding {
        Requested::Range(_) => entry.version.as_deref().and_then(tag_version),
        Requested::Ref(tag) => tag_version(tag),
        _ => None,
    };
    match wanted {
        Requested::Commit(commit) => entry.revision.as_ref() == Some(commit),
        Requested::Range(range) => version.is_some_and(|version| range.matches(&version)),
        Requested::Ref(tag) => version.is_some() && version == tag_version(tag),
        Requested::Default => true,
    }
}

/// Who needs a skill, and how each of them is reached from a skill that was
/// asked for directly.
#[derive(Debug, Default)]
pub(crate) struct Graph<'a> {
    needs: BTreeMap<&'a str, Vec<(&'a LockEntry, &'a Requirement)>>,
    parent: BTreeMap<&'a str, &'a str>,
    reached: BTreeSet<&'a str>,
}

impl<'a> Graph<'a> {
    pub fn new(lock: &'a Lockfile) -> Self {
        let mut graph = Self::default();
        let direct = lock.skills.values().filter(|entry| !entry.dependency);
        let mut queue: VecDeque<&LockEntry> = direct.collect();
        graph
            .reached
            .extend(queue.iter().map(|entry| entry.name.as_str()));
        while let Some(entry) = queue.pop_front() {
            for requirement in &entry.requires {
                let name = requirement.name.as_str();
                graph
                    .needs
                    .entry(name)
                    .or_default()
                    .push((entry, requirement));
                if graph.reached.insert(name) {
                    graph.parent.insert(name, &entry.name);
                    queue.extend(lock.skills.get(name));
                }
            }
        }
        graph
    }

    /// The way to `name` from a skill that was asked for.
    fn path(&self, name: &str) -> Vec<String> {
        let mut path = vec![name];
        while let Some(parent) = path.last().and_then(|name| self.parent.get(name)) {
            path.push(parent);
        }
        path.iter().rev().map(ToString::to_string).collect()
    }

    pub fn needed_by(&self, name: &str) -> Vec<(&'a LockEntry, &'a Requirement)> {
        self.needs.get(name).cloned().unwrap_or_default()
    }

    /// Everyone who wants a skill, with their source and version.
    fn asks(&self, name: &str, own: Option<&'a LockEntry>) -> Vec<Ask<'a>> {
        let own = own.filter(|entry| !entry.dependency).map(|entry| Ask {
            who: "you".into(),
            source: &entry.source,
            requested: entry.requested.as_deref(),
        });
        let others = self.needed_by(name).into_iter().map(|(entry, need)| Ask {
            who: self.path(&entry.name).join(" → "),
            source: &need.source,
            requested: need.requested.as_deref(),
        });
        own.into_iter().chain(others).collect()
    }

    /// The one request that suits everyone who wants a skill.
    fn wanted(&self, name: &str, own: Option<&'a LockEntry>) -> Result<Requested, EngineError> {
        let asks = self.asks(name, own);
        let requests = asks.iter().map(|ask| parse_request(ask.requested));
        let requests: Vec<Requested> =
            requests
                .collect::<Result<_, _>>()
                .map_err(|reason| EngineError::BadRequirement {
                    name: name.into(),
                    item: "its version".into(),
                    reason,
                })?;
        let one_source = asks.windows(2).all(|pair| pair[0].source == pair[1].source);
        combine(&requests)
            .filter(|_| one_source)
            .ok_or_else(|| no_common_version(name, &asks))
    }
}

struct Ask<'a> {
    who: String,
    source: &'a str,
    requested: Option<&'a str>,
}

fn no_common_version(name: &str, asks: &[Ask<'_>]) -> EngineError {
    let reason = |ask: &Ask<'_>| {
        let version = ask.requested.map(|text| format!(" {text}"));
        let version = version.unwrap_or_default();
        format!("{} wants{version} from {}", ask.who, ask.source)
    };
    EngineError::NoCommonVersion {
        name: name.into(),
        reasons: asks.iter().map(reason).collect(),
    }
}

/// One way from a skill the user asked for to one that is needed.
#[derive(Debug, Clone, Serialize)]
pub struct Reason {
    pub path: Vec<String>,
    pub requested: Option<String>,
}

impl Lockfile {
    /// Who needs a skill, one reason for each skill that names it.
    pub fn reasons(&self, name: &str) -> Vec<Reason> {
        let graph = Graph::new(self);
        let needed_by = graph.needed_by(name).into_iter();
        needed_by
            .map(|(entry, requirement)| Reason {
                path: graph.path(&entry.name),
                requested: requirement.requested.clone(),
            })
            .collect()
    }
}

/// What `update` should look for: the skill's own request and everyone else's.
pub(crate) fn effective<'a>(entry: &'a LockEntry, graph: &Graph<'a>) -> Result<Requested, String> {
    graph
        .wanted(&entry.name, Some(entry))
        .map_err(|error| error.to_string())
}

/// `names` and everything they need.
pub(crate) fn with_requirements(lock: &Lockfile, names: &[String]) -> Vec<String> {
    let mut all: BTreeSet<String> = names.iter().cloned().collect();
    let mut open: Vec<String> = names.to_vec();
    while let Some(name) = open.pop() {
        for requirement in lock.skills.get(&name).iter().flat_map(|e| &e.requires) {
            if lock.skills.contains_key(&requirement.name) && all.insert(requirement.name.clone()) {
                open.push(requirement.name.clone());
            }
        }
    }
    all.into_iter().collect()
}

/// Sources fetched while working on one plan.
#[derive(Default)]
pub(crate) struct Sources {
    fetched: BTreeMap<(String, String), Rc<Fetched>>,
}

impl Sources {
    pub fn get(
        &mut self,
        engine: &Engine,
        context: &ScopeContext,
        source: &str,
        requested: &Requested,
    ) -> Result<Rc<Fetched>, EngineError> {
        let key = (source.to_string(), requested.to_string());
        if let Some(found) = self.fetched.get(&key) {
            return Ok(found.clone());
        }
        let origin = Origin::from_id(source, &context.base)?;
        let spec = SourceSpec {
            origin,
            skill: None,
            requested: requested.clone(),
        };
        let fetched = Rc::new(engine.fetch(&spec, &context.base)?);
        self.fetched.insert(key, fetched.clone());
        Ok(fetched)
    }
}

impl Engine {
    /// Adds what is needed to the plan, adjusts versions until everyone is
    /// satisfied, and removes dependencies that nobody needs any more.
    pub(crate) fn complete(
        &self,
        context: &ScopeContext,
        planner: &mut Planner<'_>,
        sources: &mut Sources,
    ) -> Result<(), EngineError> {
        for _ in 0..MAX_ROUNDS {
            let lock = planner.after().clone();
            let graph = Graph::new(&lock);
            let Some((name, wanted)) = next(&lock, &graph)? else {
                let unused: Vec<&String> = lock
                    .skills
                    .iter()
                    .filter(|(name, entry)| {
                        entry.dependency && !graph.reached.contains(name.as_str())
                    })
                    .map(|(name, _)| name)
                    .collect();
                for name in unused {
                    planner.forget(name);
                    if planner.current(name).is_some() {
                        planner.remove(name)?;
                    }
                }
                return Ok(());
            };
            let old = lock.skills.get(name);
            let needed_by = graph.needed_by(name);
            let source = &needed_by[0].1.source;
            // Only the agents are missing: stay at the same revision.
            let fetch = match old.filter(|entry| satisfies(entry, &wanted)) {
                Some(LockEntry {
                    revision: Some(commit),
                    ..
                }) => Requested::Commit(commit.clone()),
                _ => wanted.clone(),
            };
            let fetched =
                sources
                    .get(self, context, source, &fetch)
                    .map_err(|error| match error {
                        EngineError::Source(SourceError::NoMatchingVersion { .. }) => {
                            no_common_version(name, &graph.asks(name, old))
                        }
                        other => other,
                    })?;
            let chosen = fetched.select(&Selection::Named(vec![name.into()]))?;
            let files = fetched.snapshot.load(&chosen[0].path)?;
            let skill = usable(&chosen[0].path, &files)?;
            if skill.name != name {
                return Err(EngineError::BadRequirement {
                    name: needed_by[0].0.name.clone(),
                    item: name.into(),
                    reason: format!("the skill at that place is called `{}`", skill.name),
                });
            }
            let agents: BTreeSet<&str> = needed_by
                .iter()
                .flat_map(|(entry, _)| &entry.agents)
                .chain(old.iter().flat_map(|entry| &entry.agents))
                .filter_map(|id| Some(find(id)?.id))
                .collect();
            let agents: Vec<&Agent> = agents.into_iter().filter_map(find).collect();
            let existing = old.map(|entry| entry.targets.clone()).unwrap_or_default();
            let disabled = old.map(|entry| entry.disabled.clone()).unwrap_or_default();
            let requested = old.and_then(|entry| entry.requested.clone());
            let stays = fetch != wanted;
            let mut entry = LockEntry {
                name: name.into(),
                source: lock_source(&fetched.origin, context),
                path: chosen[0].path.clone(),
                constraint: text_of(&wanted).filter(|text| Some(text) != requested.as_ref()),
                requested,
                revision: fetched.revision().map(String::from),
                version: match old {
                    Some(old) if stays => old.version.clone(),
                    _ => version_of(fetched.resolved.as_ref(), &skill),
                },
                checksum: files.checksum(),
                agents: agents.iter().map(|agent| agent.id.to_string()).collect(),
                targets: if disabled.is_empty() {
                    place(&agents, context.scope, &existing)
                } else {
                    Vec::new()
                },
                disabled,
                dependency: old.is_none_or(|entry| entry.dependency),
                requires: Vec::new(),
            };
            entry.requires = requirements(&skill, &entry)?;
            planner.put_all(entry, &files)?;
        }
        Err(EngineError::TooManyRounds)
    }
}

/// The first skill, by name, that is missing or not what everyone needs.
fn next<'a>(
    lock: &'a Lockfile,
    graph: &Graph<'a>,
) -> Result<Option<(&'a str, Requested)>, EngineError> {
    for (name, needed_by) in &graph.needs {
        let entry = lock.skills.get(*name);
        let wanted = graph.wanted(name, entry)?;
        let settled = entry.is_some_and(|entry| {
            // An unknown agent, from a newer Prowess, cannot be served here.
            let seen = |id: &String| find(id).is_none() || entry.agents.contains(id);
            let everywhere = needed_by.iter().all(|(by, _)| by.agents.iter().all(seen));
            satisfies(entry, &wanted) && everywhere && entry.source == needed_by[0].1.source
        });
        if !settled {
            return Ok(Some((name, wanted)));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn request(text: &str) -> Requested {
        parse_request(Some(text).filter(|text| !text.is_empty())).unwrap()
    }

    fn combined(texts: &[&str]) -> Option<String> {
        let requests: Vec<_> = texts.iter().map(|text| request(text)).collect();
        combine(&requests).map(|requested| requested.to_string())
    }

    #[test]
    fn combines_requests() {
        assert_eq!(combined(&["", "^1.2", ""]).unwrap(), "^1.2");
        assert_eq!(combined(&["^1.2", "<1.5"]), combined(&["<1.5", "^1.2"]));
        assert_eq!(combined(&["v1.3.0", "^1.2"]).unwrap(), "v1.3.0");
        assert_eq!(combined(&["v2.0.0", "^1.2"]), None);
        assert_eq!(combined(&["main", "next"]), None);
        assert_eq!(combined(&["main", "^1"]), None);
        assert_eq!(combined(&["main", "", "main"]).unwrap(), "main");
        // Written to the lockfile and read back.
        let both = combined(&["^1.2", "<1.5"]).unwrap();
        assert_eq!(request(&both).to_string(), both);
    }

    fn entry(name: &str, source: &str) -> LockEntry {
        LockEntry {
            name: name.into(),
            source: source.into(),
            ..LockEntry::default()
        }
    }

    fn needs(text: &str, source: &str) -> Result<Vec<(String, String, String)>, EngineError> {
        let file = format!(
            "---\nname: a\ndescription: d\nmetadata:\n  prowess-requires: \"{text}\"\n---\n"
        );
        let skill = Skill::parse(file.as_bytes()).unwrap();
        let found = requirements(&skill, &entry("a", source))?;
        Ok(found
            .into_iter()
            .map(|r| (r.name, r.source, r.requested.unwrap_or_default()))
            .collect())
    }

    #[test]
    fn reads_requirements_and_refuses_hostile_ones() {
        let found = needs("o/r/tools/b@^1, c d=https://x.y/z.git#v2", "github:me/mine").unwrap();
        let expected = [
            ("b", "github:o/r", "^1"),
            ("c", "github:me/mine", ""),
            ("d", "git:https://x.y/z.git", "v2"),
        ];
        let expected = expected.map(|(a, b, c)| (a.to_string(), b.to_string(), c.to_string()));
        assert_eq!(found, expected);
        for bad in [
            "a",
            "o/r",
            "b b",
            "../b",
            "C:/secret/b",
            "b=file:///home/me/private",
            "b=ext::sh",
            "web:localhost:8080/b",
            "o/r/b@--upload-pack=x",
            "o/r/../b",
        ] {
            assert!(needs(bad, "github:me/mine").is_err(), "{bad}");
        }
        assert!(needs("b=file:///x", "git:file:///y").is_ok());
    }

    proptest! {
        #[test]
        fn a_combined_range_suits_everyone(
            low in 0u64..4, high in 0u64..6, minor in 0u64..4,
            major in 0u64..6, small in 0u64..4,
        ) {
            let texts = [format!(">={low}.{minor}"), format!("<{high}"), format!("^{low}")];
            let requests: Vec<_> = texts.iter().map(|text| request(text)).collect();
            let Some(Requested::Range(all)) = combine(&requests) else {
                panic!("ranges always combine");
            };
            let version = Version::new(major, small, 0);
            let each = requests.iter().all(|one| match one {
                Requested::Range(range) => range.matches(&version),
                _ => true,
            });
            prop_assert_eq!(all.matches(&version), each);
        }
    }
}

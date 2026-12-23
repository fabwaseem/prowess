// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! The commands that change or check installed skills.

use crate::context::{Engine, ScopeContext};
use crate::error::EngineError;
use crate::links;
use crate::lockfile::LockEntry;
use crate::plan::{Plan, Planner, Problem, ProblemKind};
use crate::resolve::{Graph, Sources, effective, requirements, with_requirements};
use crate::transaction;
use prowess_agents::{Agent, Scope, detect, find, place};
use prowess_core::{FileSet, Limits, SKILL_FILE, Skill, is_valid_name};
use prowess_source::{
    Candidate, Origin, RemoteRefs, Requested, Resolved, Snapshot, SourceError, SourceSpec,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const WORKERS: usize = 8;

/// A source at one fixed commit.
#[derive(Debug)]
pub struct Fetched {
    pub origin: Origin,
    pub requested: Requested,
    pub resolved: Option<Resolved>,
    pub snapshot: Snapshot,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selection {
    /// Fine if the source has exactly one skill.
    Only,
    Named(Vec<String>),
    All,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "state")]
pub enum UpdateState {
    Current,
    Available {
        revision: Option<String>,
        version: Option<String>,
    },
    /// Fixed to a tag or commit, so never updated on its own.
    Pinned {
        newer: Option<String>,
    },
    TagMoved {
        tag: String,
        revision: String,
    },
    GoneUpstream,
    Failed {
        error: String,
    },
}

/// The new lockfile entry and the content that goes with it.
type Update = (LockEntry, FileSet);

#[derive(Debug, Serialize)]
pub struct UpdateCheck {
    pub name: String,
    pub source: String,
    pub current: Option<String>,
    #[serde(flatten)]
    pub state: UpdateState,
    #[serde(skip)]
    fetched: Option<Update>,
}

impl Fetched {
    pub fn revision(&self) -> Option<&str> {
        self.snapshot.revision.as_deref()
    }

    /// The files of one skill, without installing it.
    pub fn load(&self, candidate: &Candidate) -> Result<FileSet, EngineError> {
        Ok(self.snapshot.load(&candidate.path)?)
    }

    /// Published skills, or the hidden ones if there is nothing else.
    pub fn offered(&self) -> Vec<&Candidate> {
        let all = &self.snapshot.candidates;
        let visible: Vec<_> = all.iter().filter(|c| !c.hidden).collect();
        if visible.is_empty() {
            all.iter().collect()
        } else {
            visible
        }
    }

    pub fn select(&self, selection: &Selection) -> Result<Vec<&Candidate>, EngineError> {
        let offered = self.offered();
        let id = self.origin.id();
        if offered.is_empty() {
            return Err(EngineError::NoSkills(id));
        }
        let names = || {
            offered
                .iter()
                .filter_map(|c| c.name())
                .map(String::from)
                .collect()
        };
        let chosen = match selection {
            Selection::Only if offered.len() == 1 => offered,
            Selection::Only => {
                return Err(EngineError::ChoiceNeeded {
                    source_id: id,
                    available: names(),
                });
            }
            // One broken skill should not stop the rest of a collection.
            Selection::All => offered.into_iter().filter(|c| c.parsed.is_ok()).collect(),
            Selection::Named(wanted) => {
                let mut chosen: Vec<&Candidate> = Vec::new();
                for name in wanted {
                    let found = self.find(name)?.ok_or_else(|| EngineError::NoSuchSkill {
                        source_id: id.clone(),
                        wanted: name.clone(),
                        available: names(),
                    })?;
                    if !chosen.contains(&found) {
                        chosen.push(found);
                    }
                }
                chosen
            }
        };
        let mut seen: BTreeMap<&str, &Candidate> = BTreeMap::new();
        for candidate in &chosen {
            if let Some(other) = candidate
                .name()
                .and_then(|name| seen.insert(name, candidate))
            {
                return Err(EngineError::Ambiguous {
                    source_id: id,
                    name: candidate.name().unwrap_or_default().into(),
                    paths: vec![other.path.clone(), candidate.path.clone()],
                });
            }
        }
        Ok(chosen)
    }

    /// By exact path, then by skill name, then by folder name.
    fn find(&self, wanted: &str) -> Result<Option<&Candidate>, EngineError> {
        let all = &self.snapshot.candidates;
        let by_path = |c: &&Candidate| c.path == wanted || c.also_at.iter().any(|p| p == wanted);
        if let Some(found) = all.iter().find(by_path) {
            return Ok(Some(found));
        }
        let folder = |c: &Candidate| c.path.rsplit('/').next() == Some(wanted);
        let tests: [&dyn Fn(&Candidate) -> bool; 2] = [&|c| c.name() == Some(wanted), &folder];
        for test in tests {
            let mut found: Vec<_> = all.iter().filter(|c| test(c)).collect();
            if found.iter().any(|c| !c.hidden) {
                found.retain(|c| !c.hidden);
            }
            match found.as_slice() {
                [] => {}
                [one] => return Ok(Some(one)),
                many => {
                    return Err(EngineError::Ambiguous {
                        source_id: self.origin.id(),
                        name: wanted.into(),
                        paths: many.iter().map(|c| c.path.clone()).collect(),
                    });
                }
            }
        }
        Ok(None)
    }
}

/// Which copies of a skill are meant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Copies {
    /// Only what Prowess has put there.
    Managed,
    /// Also what other tools or the user have put in the agents' folders.
    All,
}

impl Engine {
    /// Resolves and downloads a source. Local paths are relative to `cwd`.
    pub fn fetch(&self, spec: &SourceSpec, cwd: &Path) -> Result<Fetched, EngineError> {
        let origin = match &spec.origin {
            Origin::Local(path) => Origin::Local(cwd.join(path)),
            other => other.clone(),
        };
        let resolved = match &origin {
            Origin::Web(_) | Origin::Local(_) => None,
            Origin::Git { url, .. } => Some(
                self.git
                    .refs_for(url, std::iter::once(&spec.requested))?
                    .resolve(&spec.requested)?,
            ),
        };
        self.open(origin, spec.requested.clone(), resolved)
    }

    fn open(
        &self,
        origin: Origin,
        requested: Requested,
        resolved: Option<Resolved>,
    ) -> Result<Fetched, EngineError> {
        let revision = resolved.as_ref().map(|r| r.revision.as_str());
        let snapshot = Snapshot::open(&self.git, &origin, revision)?;
        Ok(Fetched {
            origin,
            requested,
            resolved,
            snapshot,
        })
    }

    /// Agents found on this computer.
    pub fn detected_agents(&self) -> Vec<&'static Agent> {
        detect(&self.env)
            .into_iter()
            .filter(|d| d.found())
            .map(|d| d.agent)
            .collect()
    }

    pub fn plan_install(
        &self,
        context: &ScopeContext,
        fetched: &Fetched,
        chosen: &[&Candidate],
        agents: &[&'static Agent],
        force: bool,
    ) -> Result<Plan, EngineError> {
        let agents = with_folders(agents)?;
        let names: Vec<&str> = chosen.iter().filter_map(|c| c.name()).collect();
        let mut planner = Planner::new(context, format!("install {}", names.join(" ")), force)?;
        let paths = chosen.iter().map(|candidate| candidate.path.as_str());
        fetched.snapshot.prefetch(paths)?;
        for candidate in chosen {
            let files = fetched.snapshot.load(&candidate.path)?;
            let skill = usable(&candidate.path, &files)?;

            let current = planner.current(&skill.name);
            let mut all: BTreeSet<&str> = agents.iter().map(|agent| agent.id).collect();
            all.extend(
                current
                    .iter()
                    .flat_map(|e| &e.agents)
                    .filter_map(|id| Some(find(id)?.id)),
            );
            let all: Vec<&Agent> = all.into_iter().filter_map(find).collect();
            let existing = current
                .map(|entry| entry.targets.clone())
                .unwrap_or_default();

            let mut entry = new_entry(fetched, &candidate.path, &skill, &files, context);
            entry.agents = all.iter().map(|agent| agent.id.to_string()).collect();
            entry.targets = place(&all, context.scope, &existing);
            entry.requires = requirements(&skill, &entry)?;
            planner.put(entry, &files)?;
        }
        self.complete(context, &mut planner, &mut Sources::default())?;
        planner.finish_strict()
    }

    /// Reproduces the lockfile exactly, or fails.
    pub fn plan_restore(&self, context: &ScopeContext, force: bool) -> Result<Plan, EngineError> {
        // Disabled skills are left out, so that nothing is downloaded for them.
        let entries = context.lockfile()?.skills.into_values();
        let entries = entries.filter(|entry| entry.disabled.is_empty()).collect();
        let command = "install from the lockfile".into();
        self.restore(context, command, entries, force)
    }

    pub fn plan_disable(
        &self,
        context: &ScopeContext,
        names: &[String],
        force: bool,
    ) -> Result<Plan, EngineError> {
        let mut planner = Planner::new(context, format!("disable {}", names.join(" ")), force)?;
        for name in names.iter().collect::<BTreeSet<_>>() {
            planner.disable(name)?;
        }
        planner.finish_strict()
    }

    /// Puts disabled skills back as the lockfile describes them.
    pub fn plan_enable(
        &self,
        context: &ScopeContext,
        names: &[String],
        force: bool,
    ) -> Result<Plan, EngineError> {
        let lock = context.lockfile()?;
        let mut entries = Vec::new();
        for name in names.iter().collect::<BTreeSet<_>>() {
            let entry = lock.skills.get(name);
            let mut entry = entry
                .cloned()
                .ok_or_else(|| EngineError::NotInstalled(name.clone()))?;
            if !entry.disabled.is_empty() {
                entry.targets = std::mem::take(&mut entry.disabled);
                entries.push(entry);
            }
        }
        self.restore(
            context,
            format!("enable {}", names.join(" ")),
            entries,
            force,
        )
    }

    fn restore(
        &self,
        context: &ScopeContext,
        command: String,
        entries: Vec<LockEntry>,
        force: bool,
    ) -> Result<Plan, EngineError> {
        let mut planner = Planner::new(context, command, force)?;
        self.restore_into(context, &mut planner, entries)?;
        planner.finish_strict()
    }

    pub(crate) fn restore_into(
        &self,
        context: &ScopeContext,
        planner: &mut Planner<'_>,
        entries: Vec<LockEntry>,
    ) -> Result<(), EngineError> {
        let snapshots = self.snapshots(context, &entries);
        for entry in entries {
            let snapshot = snapshots[&source_key(&entry)]
                .as_ref()
                .map_err(|error| failed(&entry, error))?;
            let files = snapshot.load(&entry.path)?;
            let actual = files.checksum();
            if actual != entry.checksum {
                return Err(EngineError::ChecksumMismatch {
                    name: entry.name,
                    expected: entry.checksum,
                    actual,
                });
            }
            planner.put(entry, &files)?;
        }
        Ok(())
    }

    /// Opens each distinct source and commit once, several at a time.
    fn snapshots(
        &self,
        context: &ScopeContext,
        entries: &[LockEntry],
    ) -> BTreeMap<(String, Option<String>), Result<Snapshot, String>> {
        let keys: BTreeSet<_> = entries.iter().map(source_key).collect();
        parallel(
            keys.into_iter().collect(),
            |key: &(String, Option<String>)| {
                Origin::from_id(&key.0, &context.base)
                    .map_err(|error| error.to_string())
                    .and_then(|origin| {
                        let wanted = entries.iter().filter(|entry| source_key(entry) == *key);
                        Snapshot::open(&self.git, &origin, key.1.as_deref())
                            .and_then(|snapshot| {
                                snapshot.prefetch(wanted.map(|entry| entry.path.as_str()))?;
                                Ok(snapshot)
                            })
                            .map_err(|error| error.to_string())
                    })
            },
        )
        .into_iter()
        .collect()
    }

    /// Asks each source whether the installed skills are out of date.
    /// `names` limits the check; empty means all. Failures are part of the
    /// result, so one unreachable server does not hide the others.
    pub fn check_updates(
        &self,
        context: &ScopeContext,
        names: &[String],
    ) -> Result<Vec<UpdateCheck>, EngineError> {
        let lock = context.lockfile()?;
        if let Some(missing) = names.iter().find(|name| !lock.skills.contains_key(*name)) {
            return Err(EngineError::NotInstalled(missing.clone()));
        }
        let names = with_requirements(&lock, names);
        let graph = Graph::new(&lock);
        let entries: Vec<(LockEntry, Result<Requested, String>)> = lock
            .skills
            .values()
            .filter(|entry| names.is_empty() || names.contains(&entry.name))
            .map(|entry| (entry.clone(), effective(entry, &graph)))
            .collect();

        let origins: BTreeSet<String> = entries.iter().map(|(e, _)| e.source.clone()).collect();
        let remotes: BTreeMap<String, Result<(Origin, Option<RemoteRefs>), String>> =
            parallel(origins.into_iter().collect(), |id: &String| {
                let origin = Origin::from_id(id, &context.base).map_err(|e| e.to_string())?;
                let refs = match &origin {
                    Origin::Web(_) | Origin::Local(_) => None,
                    Origin::Git { url, .. } => {
                        let mut wanted = Vec::new();
                        for (_, request) in entries.iter().filter(|(e, _)| e.source == *id) {
                            wanted.extend(request.clone().ok());
                        }
                        let refs = self.git.refs_for(url, wanted.iter());
                        Some(refs.map_err(|e| e.to_string())?)
                    }
                };
                Ok((origin, refs))
            })
            .into_iter()
            .collect();

        let mut paths: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (entry, _) in &entries {
            let list = paths.entry(entry.source.clone()).or_default();
            list.push(entry.path.clone());
        }

        Ok(parallel(entries, |(entry, request)| {
            let remote = remotes[&entry.source].as_ref().map_err(Clone::clone);
            remote.and_then(|(origin, refs)| {
                self.check_one(
                    entry,
                    request.clone()?,
                    origin,
                    refs.as_ref(),
                    &paths[&entry.source],
                )
            })
        })
        .into_iter()
        .map(|((entry, _), result)| {
            let (state, files) =
                result.unwrap_or_else(|error| (UpdateState::Failed { error }, None));
            UpdateCheck {
                name: entry.name.clone(),
                source: entry.source.clone(),
                current: entry.version.clone().or_else(|| entry.revision.clone()),
                state,
                fetched: files,
            }
        })
        .collect())
    }

    fn check_one(
        &self,
        entry: &LockEntry,
        requested: Requested,
        origin: &Origin,
        refs: Option<&RemoteRefs>,
        paths: &[String],
    ) -> Result<(UpdateState, Option<Update>), String> {
        let newer = || {
            let latest = refs?.latest_version()?;
            let current = semver::Version::parse(entry.version.as_deref()?).ok()?;
            (latest > current).then(|| latest.to_string())
        };
        if requested.is_immutable() {
            return Ok((UpdateState::Pinned { newer: newer() }, None));
        }
        // Nobody keeps a downloaded archive, and it had only this version.
        if let Origin::Local(path) = origin
            && origin.is_archive()
            && !path.exists()
        {
            return Ok((UpdateState::Pinned { newer: None }, None));
        }
        let resolved = match refs {
            Some(refs) => Some(
                refs.resolve(&requested)
                    .map_err(|error| error.to_string())?,
            ),
            None => None,
        };
        let same = resolved
            .as_ref()
            .is_some_and(|r| Some(&r.revision) == entry.revision.as_ref());
        let fixed_tag = matches!(requested, Requested::Ref(_))
            && resolved
                .as_ref()
                .is_some_and(|resolved| !resolved.is_branch);
        if fixed_tag && same {
            return Ok((UpdateState::Pinned { newer: newer() }, None));
        }
        if same {
            return Ok((UpdateState::Current, None));
        }

        let text = |error: EngineError| error.to_string();
        let fetched = self
            .open(origin.clone(), requested.clone(), resolved)
            .map_err(text)?;
        // The first check of a source downloads what all of them need.
        fetched
            .snapshot
            .prefetch(paths.iter().map(String::as_str))
            .map_err(|error| error.to_string())?;
        let candidates = &fetched.snapshot.candidates;
        let same_name = || {
            let mut found = candidates
                .iter()
                .filter(|c| c.name() == Some(entry.name.as_str()));
            found.next().filter(|_| found.next().is_none())
        };
        // Skills move between folders; the name is enough if it is unique.
        let in_place = candidates
            .iter()
            .find(|c| c.path == entry.path || c.also_at.contains(&entry.path));
        let Some(candidate) = in_place.or_else(same_name) else {
            return Ok((UpdateState::GoneUpstream, None));
        };
        let path = if in_place.is_some() {
            &entry.path
        } else {
            &candidate.path
        };
        let files = fetched
            .snapshot
            .load(path)
            .map_err(|error| error.to_string())?;
        let skill = usable(path, &files).map_err(text)?;
        if skill.name != entry.name {
            return Ok((UpdateState::GoneUpstream, None));
        }
        let checksum = files.checksum();
        // The repository moved on, but this skill did not.
        if checksum == entry.checksum && !fixed_tag {
            return Ok((UpdateState::Current, None));
        }
        let constraint = Some(requested.to_string()).filter(|text| !text.is_empty());
        let mut updated = LockEntry {
            constraint: constraint.filter(|text| Some(text) != entry.requested.as_ref()),
            path: path.clone(),
            revision: fetched.revision().map(String::from),
            version: version_of(fetched.resolved.as_ref(), &skill),
            checksum,
            ..entry.clone()
        };
        updated.requires = requirements(&skill, &updated).map_err(text)?;
        let state = if fixed_tag {
            UpdateState::TagMoved {
                tag: entry.deciding().unwrap_or_default().into(),
                revision: updated.revision.clone().unwrap_or_default(),
            }
        } else {
            UpdateState::Available {
                revision: updated.revision.clone(),
                version: updated.version.clone(),
            }
        };
        Ok((state, Some((updated, files))))
    }

    pub fn plan_update(
        &self,
        context: &ScopeContext,
        checks: &[UpdateCheck],
        force: bool,
    ) -> Result<Plan, EngineError> {
        let names: Vec<&str> = checks
            .iter()
            .filter(|check| check.fetched.is_some())
            .map(|check| check.name.as_str())
            .collect();
        let mut planner = Planner::new(context, format!("update {}", names.join(" ")), force)?;
        for check in checks {
            let problem = |kind, detail| Problem {
                name: check.name.clone(),
                kind,
                path: None,
                detail,
            };
            match (&check.state, &check.fetched) {
                (UpdateState::GoneUpstream, _) => {
                    planner.skip(problem(ProblemKind::GoneUpstream, check.source.clone()));
                }
                (UpdateState::TagMoved { tag, .. }, _) if !force => {
                    let detail = format!("the tag {tag} now points at different content");
                    planner.skip(problem(ProblemKind::TagMoved, detail));
                }
                (_, Some((entry, files))) => planner.put(entry.clone(), files)?,
                _ => {}
            }
        }
        self.complete(context, &mut planner, &mut Sources::default())?;
        Ok(planner.finish())
    }

    pub fn plan_remove(
        &self,
        context: &ScopeContext,
        names: &[String],
        copies: Copies,
        force: bool,
    ) -> Result<Plan, EngineError> {
        let mut planner = Planner::new(context, format!("remove {}", names.join(" ")), force)?;
        // Without these skills, does anything that stays still need one?
        let mut rest = context.lockfile()?;
        rest.skills.retain(|name, _| !names.contains(name));
        for name in names.iter().collect::<BTreeSet<_>>() {
            let mut reasons = rest.reasons(name);
            if !reasons.is_empty() {
                return Err(EngineError::Needed {
                    name: name.clone(),
                    by: reasons.iter_mut().filter_map(|r| r.path.pop()).collect(),
                });
            }
            let managed = planner.current(name).is_some();
            if copies == Copies::Managed || managed {
                planner.remove(name)?;
            }
            if copies == Copies::All {
                if !managed && links::copies(context, name).is_empty() {
                    return Err(EngineError::NotInstalled(name.clone()));
                }
                planner.remove_others(name)?;
            }
        }
        self.complete(context, &mut planner, &mut Sources::default())?;
        planner.finish_strict()
    }

    /// Undoes change `id`, or the latest one.
    pub fn plan_rollback(
        &self,
        context: &ScopeContext,
        id: Option<u64>,
        force: bool,
    ) -> Result<Plan, EngineError> {
        let mut history = context.history()?.into_iter();
        let record = match id {
            None => history.next().ok_or(EngineError::NoHistory)?,
            Some(id) => history
                .find(|r| r.id == id)
                .ok_or(EngineError::NoSuchChange(id))?,
        };
        let mut planner =
            Planner::new(context, format!("rollback of change {}", record.id), force)?;
        for (name, after) in &record.after {
            if planner.current(name) != after.as_ref() {
                return Err(EngineError::ChangedSince {
                    id: record.id,
                    name: name.clone(),
                });
            }
        }
        for item in &record.items {
            let files = match &item.backup {
                None => None,
                Some(backup) => {
                    let path = transaction::backup_path(context, record.id, backup);
                    let files = FileSet::from_dir(&path, &Limits::default());
                    Some(files.map_err(|source| EngineError::Files {
                        name: item.name.clone(),
                        source,
                    })?)
                }
            };
            planner.revert(&item.name, &item.dir, files, item.checksum.as_deref())?;
        }
        planner.restore_links(record.id);
        for (name, before) in record.before {
            planner.revert_entry(&name, before)?;
        }
        planner.finish_strict()
    }

    /// Repairs an interrupted change. Returns whether there was one.
    pub fn recover(&self, context: &ScopeContext) -> Result<bool, EngineError> {
        if !context.is_interrupted() {
            return Ok(false);
        }
        let _guard = context.acquire()?;
        transaction::recover(context)
    }

    /// Drops all but the newest `keep` history entries.
    pub fn prune_history(&self, context: &ScopeContext, keep: usize) -> Result<usize, EngineError> {
        if !context.state.exists() {
            return Ok(0);
        }
        let _guard = context.acquire()?;
        transaction::recover(context)?;
        transaction::prune(context, keep)
    }

    /// Deletes downloaded repositories. They are fetched again when needed.
    pub fn clear_cache(&self) -> Result<(), EngineError> {
        crate::fsx::remove_tree(&self.cache_path())
    }
}

pub(crate) fn usable(path: &str, files: &FileSet) -> Result<Skill, EngineError> {
    let invalid = |reason: String| EngineError::InvalidSkill {
        path: path.into(),
        reason,
    };
    let bytes = files
        .get(SKILL_FILE)
        .map(|entry| entry.bytes.as_slice())
        .unwrap_or_default();
    let skill = Skill::parse(bytes).map_err(|error| invalid(error.to_string()))?;
    if !is_valid_name(&skill.name) {
        return Err(invalid(format!(
            "its name `{}` cannot be used as a folder",
            skill.name
        )));
    }
    Ok(skill)
}

/// A lockfile entry for a skill the user asked for. Agents, folders and
/// requirements are for the caller to add.
pub(crate) fn new_entry(
    fetched: &Fetched,
    path: &str,
    skill: &Skill,
    files: &FileSet,
    context: &ScopeContext,
) -> LockEntry {
    LockEntry {
        name: skill.name.clone(),
        source: lock_source(&fetched.origin, context),
        path: path.into(),
        requested: Some(fetched.requested.to_string()).filter(|text| !text.is_empty()),
        revision: fetched.revision().map(String::from),
        version: version_of(fetched.resolved.as_ref(), skill),
        checksum: files.checksum(),
        ..LockEntry::default()
    }
}

pub(crate) fn version_of(resolved: Option<&Resolved>, skill: &Skill) -> Option<String> {
    resolved
        .and_then(|resolved| resolved.version.as_ref())
        .map(ToString::to_string)
        .or_else(|| skill.version())
}

/// Local folders inside a project are stored relative to it, so the lockfile
/// works on other computers.
pub(crate) fn lock_source(origin: &Origin, context: &ScopeContext) -> String {
    let Origin::Local(path) = origin else {
        return origin.id();
    };
    let real = std::fs::canonicalize(path).unwrap_or_else(|_| path.clone());
    match real.strip_prefix(&context.base) {
        Ok(inside) if context.scope == Scope::Project => {
            Origin::Local(Path::new(".").join(inside)).id()
        }
        _ => Origin::Local(PathBuf::from(crate::plan::display_path(&real))).id(),
    }
}

fn source_key(entry: &LockEntry) -> (String, Option<String>) {
    (entry.source.clone(), entry.revision.clone())
}

fn failed(entry: &LockEntry, error: &str) -> EngineError {
    EngineError::Source(SourceError::Git {
        action: format!("get `{}` from {}", entry.name, entry.source),
        detail: error.into(),
    })
}

/// Those that skills on this computer can reach.
fn with_folders(agents: &[&'static Agent]) -> Result<Vec<&'static Agent>, EngineError> {
    let takers = agents.iter().copied().filter(|agent| agent.takes_skills());
    let takers: Vec<_> = takers.collect();
    match agents.first() {
        None => Err(EngineError::NoAgents),
        Some(agent) if takers.is_empty() => Err(EngineError::NoSkillFolder(agent.name)),
        Some(_) => Ok(takers),
    }
}

/// Runs `work` on every item with a fixed number of threads, keeping order.
pub(crate) fn parallel<T: Send + Sync, R: Send>(
    items: Vec<T>,
    work: impl Fn(&T) -> R + Sync,
) -> Vec<(T, R)> {
    let next = Mutex::new(0..items.len());
    let results: Mutex<Vec<(usize, R)>> = Mutex::new(Vec::with_capacity(items.len()));
    let lock_failed = "a worker panicked";
    std::thread::scope(|scope| {
        for _ in 0..WORKERS.min(items.len()) {
            scope.spawn(|| {
                loop {
                    let Some(index) = next.lock().expect(lock_failed).next() else {
                        break;
                    };
                    let result = work(&items[index]);
                    results.lock().expect(lock_failed).push((index, result));
                }
            });
        }
    });
    let mut results = results.into_inner().expect(lock_failed);
    results.sort_by_key(|(index, _)| *index);
    items
        .into_iter()
        .zip(results.into_iter().map(|(_, result)| result))
        .collect()
}

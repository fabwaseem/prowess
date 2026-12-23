// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Taking over skills that `npx skills` or `gh skill` installed.
//!
//! The first keeps lockfiles that say where each skill came from; the second
//! writes that into the `SKILL.md` itself. A skill is adopted when its files
//! match that source, so nothing but `gh`'s own notes can change. The other
//! tools' lockfiles are only read.

use crate::context::{Engine, ScopeContext};
use crate::error::{EngineError, IoContext};
use crate::inventory::Unmanaged;
use crate::ops::{Fetched, new_entry, parallel, usable};
use crate::plan::{Folder, Plan, Planner, Problem, ProblemKind, read_folder};
use crate::resolve::requirements;
use prowess_agents::{Scope, agents};
use prowess_core::{FileSet, Limits, SKILL_FILE, Skill, check_relative_path};
use prowess_source::{Origin, Requested, Snapshot, SourceError, SourceSpec};
use serde::Deserialize;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;
use std::path::PathBuf;

const GH_PREFIX: &str = "github-";
/// Commits searched for the installed version. Downloading more is slow.
const HISTORY: usize = 100;
const DEEP_HISTORY: usize = 5_000;

#[derive(Debug, Default, Deserialize)]
struct ForeignLock {
    #[serde(default)]
    skills: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ForeignEntry {
    source: String,
    source_type: String,
    source_url: Option<String>,
    #[serde(rename = "ref")]
    reference: Option<String>,
    commit: Option<String>,
    skill_path: Option<String>,
    skill_folder_hash: Option<String>,
}

/// Where the other tool says a skill came from. Checked, but not trusted.
#[derive(Debug, Clone)]
struct Claim {
    spec: SourceSpec,
    path: String,
    /// Recorded by the other tool, or found in the history.
    commit: Option<String>,
    /// Git's ID for the content of the folder.
    tree: Option<String>,
    /// Why the history could not be searched.
    trouble: Option<String>,
}

impl Claim {
    fn request(&self, commit: Option<String>) -> Request {
        (
            self.spec.origin.id(),
            self.spec.requested.to_string(),
            commit,
        )
    }
}

/// What [`Engine::adopt_exact`] did.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Adopted {
    pub taken: Vec<String>,
    /// Those that stay as they are, and why.
    pub left: Vec<(String, String)>,
}

type Claims = BTreeMap<String, Result<Claim, String>>;
type Installed = BTreeMap<String, Vec<Option<FileSet>>>;
type Folders = BTreeMap<String, Vec<Unmanaged>>;
type Sources = BTreeMap<Request, Result<Fetched, String>>;

/// What is asked of the network: a source, and the commit if one is known.
type Request = (String, String, Option<String>);

impl Engine {
    /// `names` limits the plan; empty means every skill that can be adopted.
    /// `deep` looks much further back for the installed versions.
    pub fn plan_adopt(
        &self,
        context: &ScopeContext,
        names: &[String],
        force: bool,
        deep: bool,
    ) -> Result<Plan, EngineError> {
        self.plan_adoption(context, names, Claims::new(), force, deep)
    }

    /// Takes over every skill whose files are exactly what its source has, so
    /// that nothing is written but Prowess's own list. A skill that no tool
    /// recorded is looked for among the popular ones; the same name is only a
    /// guess, and the files decide.
    ///
    /// A project is left alone unless it uses Prowess already, because that
    /// list would be a new file in it.
    pub fn adopt_exact(&self, context: &ScopeContext) -> Result<Adopted, EngineError> {
        let mut adopted = Adopted::default();
        if context.scope == Scope::Project
            && !context.lock_path.exists()
            && context.manifest()?.is_none()
        {
            return Ok(adopted);
        }
        let unmanaged = context.inventory()?.unmanaged.into_iter();
        let names: BTreeSet<String> = unmanaged
            .filter(|found| !found.link)
            .map(|found| found.name)
            .collect();
        if names.is_empty() {
            return Ok(adopted);
        }
        let names: Vec<String> = names.into_iter().collect();
        // Without the list there are fewer guesses, and nothing else is lost.
        let popular = self.popular().map(|list| list.skills).unwrap_or_default();
        let mut guesses = Claims::new();
        for skill in popular {
            if names.contains(&skill.name)
                && let Ok(origin) = Origin::from_id(&skill.source, &context.base)
            {
                // The first is the most popular.
                guesses.entry(skill.name).or_insert(Ok(Claim {
                    spec: SourceSpec {
                        origin,
                        skill: None,
                        requested: Requested::Default,
                    },
                    path: skill.path,
                    commit: None,
                    tree: None,
                    trouble: None,
                }));
            }
        }
        let mut plan = self.plan_adoption(context, &names, guesses, false, false)?;
        let mut left: BTreeMap<String, String> = plan
            .skipped
            .iter()
            .map(|problem| (problem.name.clone(), problem.to_string()))
            .collect();
        for name in plan.critical() {
            left.insert(name, "it has a critical danger sign".into());
        }
        for violation in plan.refused() {
            left.insert(violation.subject.name().into(), violation.to_string());
        }
        for item in &plan.items {
            if item.targets.iter().any(|target| target.writes) {
                left.entry(item.name.clone())
                    .or_insert_with(|| "its files would change a little".into());
            }
        }
        for name in left.keys() {
            plan.leave_out(name);
        }
        adopted.taken = plan.items.iter().map(|item| item.name.clone()).collect();
        adopted.left = left.into_iter().collect();
        if !plan.is_empty() {
            plan.apply(context, false)?;
        }
        Ok(adopted)
    }

    fn plan_adoption(
        &self,
        context: &ScopeContext,
        names: &[String],
        guesses: Claims,
        force: bool,
        deep: bool,
    ) -> Result<Plan, EngineError> {
        let mut claims = guesses;
        claims.extend(read_claims(context)?);
        let mut folders: Folders = BTreeMap::new();
        for found in context.inventory()?.unmanaged {
            // Links lead to one of the real folders and stay as they are.
            if !found.link {
                folders.entry(found.name.clone()).or_default().push(found);
            }
        }
        if let Some(missing) = names.iter().find(|name| !folders.contains_key(*name)) {
            return Err(EngineError::NotInstalled(missing.clone()));
        }
        for (name, found) in &folders {
            // What the skill itself says is newer than any lockfile.
            if let Some(claim) = found.iter().find_map(read_marks) {
                claims.insert(name.clone(), claim);
            }
        }
        folders.retain(|name, _| match names {
            [] => claims.contains_key(name),
            _ => names.contains(name),
        });

        let mut sources = self.fetch_heads(context, &folders, &claims);
        let installed: Installed = folders
            .iter()
            .map(|(name, found)| (name.clone(), read_all(found)))
            .collect();
        let depth = if deep { DEEP_HISTORY } else { HISTORY };
        self.search_history(&installed, &sources, &mut claims, depth);
        sources.extend(self.fetch_commits(&folders, &claims));

        let mut planner = Planner::new(context, "adopt".into(), force)?;
        for (name, found) in folders {
            let problem = |kind, detail: String| Problem {
                name: name.clone(),
                kind,
                path: None,
                detail,
            };
            let claim = match claims.get(&name) {
                Some(Ok(claim)) => claim,
                Some(Err(why)) => {
                    planner.skip(problem(ProblemKind::UnknownOrigin, why.clone()));
                    continue;
                }
                None => {
                    planner.skip(problem(
                        ProblemKind::UnknownOrigin,
                        "no other tool recorded it".into(),
                    ));
                    continue;
                }
            };
            match find_match(&name, claim, &installed[&name], &sources, force) {
                Ok((fetched, files)) => {
                    let skill = usable(&claim.path, &files)?;
                    let targets: Vec<String> = found.iter().map(|f| f.dir.clone()).collect();
                    let mut entry = new_entry(fetched, &claim.path, &skill, &files, context);
                    entry.requested =
                        Some(claim.spec.requested.to_string()).filter(|text| !text.is_empty());
                    entry.agents = readers(context.scope, &targets);
                    entry.targets = targets;
                    entry.requires = requirements(&skill, &entry)?;
                    for copy in installed[&entry.name].iter().flatten() {
                        if is_copy(copy, &files) {
                            planner.vouch(copy.checksum());
                        }
                    }
                    planner.put(entry, &files)?;
                }
                Err((kind, why)) => planner.skip(problem(kind, why)),
            }
        }
        Ok(planner.finish())
    }

    /// The version each source offers now.
    fn fetch_heads(&self, context: &ScopeContext, folders: &Folders, claims: &Claims) -> Sources {
        let claims_of = claims;
        let wanted: BTreeMap<Request, Vec<&Claim>> =
            group(folders, claims, |claim| Some(claim.request(None)));
        parallel(wanted.into_iter().collect(), |(_, claims)| {
            let fetched = self.fetch(&claims[0].spec, &context.base);
            let fetched = fetched.map_err(|error| error.to_string())?;
            let source = claims[0].spec.origin.id();
            let local = folders.iter().filter(|(name, _)| {
                matches!(claims_of.get(*name), Some(Ok(claim)) if claim.spec.origin.id() == source)
            });
            let mut files = Vec::new();
            for place in local.flat_map(|(_, found)| found) {
                if let Folder::Files(set) = read_folder(&place.path) {
                    files.extend(set.iter().map(|(name, _)| place.path.join(name)));
                }
            }
            let ready = fetched.snapshot.seed(&files).and_then(|()| {
                let paths = claims.iter().map(|claim| claim.path.as_str());
                fetched.snapshot.prefetch(paths)
            });
            ready.map_err(|error| error.to_string())?;
            Ok(fetched)
        })
        .into_iter()
        .map(|((request, _), result)| (request, result))
        .collect()
    }

    /// Finds the commit of skills that are not up to date. The other tool
    /// records the git tree ID of a skill, so its history can be searched.
    fn search_history(
        &self,
        installed: &Installed,
        sources: &Sources,
        claims: &mut Claims,
        depth: usize,
    ) {
        let mut open: BTreeMap<Request, Vec<(String, String, String)>> = BTreeMap::new();
        for (name, copies) in installed {
            let Some(Ok(claim)) = claims.get(name) else {
                continue;
            };
            let request = claim.request(None);
            let (Some(tree), None, Some(Ok(head))) =
                (&claim.tree, &claim.commit, sources.get(&request))
            else {
                continue;
            };
            let current = head.snapshot.load(&claim.path).ok();
            let is_current =
                |copy: &FileSet| current.as_ref().is_some_and(|files| is_copy(copy, files));
            // A folder that cannot be read, often because it is too large,
            // could not be adopted at any version.
            if copies.iter().all(Option::is_some) && !copies.iter().flatten().all(is_current) {
                let item = (name.clone(), claim.path.clone(), tree.clone());
                open.entry(request).or_default().push(item);
            }
        }
        let results = parallel(open.into_iter().collect(), |(request, items)| {
            let Some(Ok(head)) = sources.get(request) else {
                return Ok(Vec::new());
            };
            let (Origin::Git { url, .. }, Some(revision)) = (&head.origin, head.revision()) else {
                return Ok(Vec::new());
            };
            let wanted: Vec<_> = items
                .iter()
                .map(|(_, path, tree)| (path.as_str(), tree.as_str()))
                .collect();
            self.git.find_versions(url, revision, depth, &wanted)
        });
        for ((_, items), result) in results {
            let (found, trouble) = match result {
                Ok(found) => (found, None),
                Err(error) => (Vec::new(), Some(error.to_string())),
            };
            for (index, (name, ..)) in items.iter().enumerate() {
                if let Some(Ok(claim)) = claims.get_mut(name) {
                    claim.commit = found.get(index).cloned().flatten();
                    claim.trouble.clone_from(&trouble);
                }
            }
        }
    }

    /// The versions that were recorded or found in the history.
    fn fetch_commits(&self, folders: &Folders, claims: &Claims) -> Sources {
        let wanted = group(folders, claims, |claim| {
            claim
                .commit
                .clone()
                .map(|commit| claim.request(Some(commit)))
        });
        parallel(wanted.into_iter().collect(), |((_, _, commit), claims)| {
            let origin = claims[0].spec.origin.clone();
            let open = || {
                let snapshot = Snapshot::open_unlisted(&self.git, &origin, commit.as_deref())?;
                snapshot.prefetch(claims.iter().map(|claim| claim.path.as_str()))?;
                Ok(snapshot)
            };
            let snapshot = open().map_err(|error: SourceError| error.to_string())?;
            Ok(Fetched {
                origin: origin.clone(),
                requested: claims[0].spec.requested.clone(),
                resolved: None,
                snapshot,
            })
        })
        .into_iter()
        .map(|((request, _), result)| (request, result))
        .collect()
    }
}

/// Claims about installed skills, by what has to be asked for them.
fn group<'a>(
    folders: &Folders,
    claims: &'a Claims,
    request: impl Fn(&Claim) -> Option<Request>,
) -> BTreeMap<Request, Vec<&'a Claim>> {
    let mut groups: BTreeMap<Request, Vec<&Claim>> = BTreeMap::new();
    for name in folders.keys() {
        if let Some(Ok(claim)) = claims.get(name)
            && let Some(request) = request(claim)
        {
            groups.entry(request).or_default().push(claim);
        }
    }
    groups
}

fn read_all(found: &[Unmanaged]) -> Vec<Option<FileSet>> {
    found
        .iter()
        .map(|place| match read_folder(&place.path) {
            Folder::Files(files) => Some(files),
            _ => None,
        })
        .collect()
}

/// True if `copy` is `source`, apart from the notes that `gh` adds.
fn is_copy(copy: &FileSet, source: &FileSet) -> bool {
    if copy.checksum() == source.checksum() {
        return true;
    }
    let rest = |files: &FileSet| {
        let mut rest = FileSet::new();
        for (path, file) in files.iter().filter(|(path, _)| *path != SKILL_FILE) {
            let added = rest.insert(path, file.bytes.clone(), false, &Limits::default());
            added.ok()?;
        }
        Some(rest.checksum())
    };
    let text = |files: &FileSet| {
        let mut skill = Skill::parse(&files.get(SKILL_FILE)?.bytes).ok()?;
        let marked = strip_marks(&mut skill.fields);
        let body = skill.body.replace("\r\n", "\n");
        Some((marked, skill.fields, body.trim_matches('\n').to_string()))
    };
    match (text(copy), text(source)) {
        (Some((true, fields, body)), Some((_, original, text))) => {
            fields == original && body == text && rest(copy) == rest(source)
        }
        _ => false,
    }
}

/// Removes the fields that `gh` adds. True if there were any.
fn strip_marks(fields: &mut Map<String, Value>) -> bool {
    let Some(Value::Object(metadata)) = fields.get_mut("metadata") else {
        return false;
    };
    let before = metadata.len();
    metadata.retain(|key, _| !key.starts_with(GH_PREFIX));
    let marked = metadata.len() < before;
    if metadata.is_empty() {
        fields.remove("metadata");
    }
    marked
}

/// Where `gh` says it got this skill, if it did.
fn read_marks(place: &Unmanaged) -> Option<Result<Claim, String>> {
    let bytes = std::fs::read(place.path.join(SKILL_FILE)).ok()?;
    let skill = Skill::parse(&bytes).ok()?;
    let metadata = skill.fields.get("metadata")?;
    let mark = |key: &str| {
        Some(
            metadata
                .get(format!("{GH_PREFIX}{key}"))?
                .as_str()?
                .to_string(),
        )
    };
    let url = mark("repo")?;
    Some(to_claim(ForeignEntry {
        source: String::new(),
        source_type: "git".into(),
        source_url: Some(url),
        reference: mark("pinned"),
        commit: None,
        skill_path: mark("path"),
        skill_folder_hash: mark("tree-sha"),
    }))
}

/// The version of the skill whose files are what is installed. With `force`,
/// the newest one if none matches.
fn find_match<'a>(
    name: &str,
    claim: &Claim,
    installed: &[Option<FileSet>],
    sources: &'a Sources,
    force: bool,
) -> Result<(&'a Fetched, FileSet), (ProblemKind, String)> {
    let (id, requested) = (claim.spec.origin.id(), claim.spec.requested.to_string());
    let mut newest = None;
    let mut reason = (ProblemKind::GoneUpstream, id.clone());
    let commits = std::iter::once(None).chain(claim.commit.clone().map(Some));
    for commit in commits {
        let Some(result) = sources.get(&(id.clone(), requested.clone(), commit)) else {
            continue;
        };
        let loaded = match result {
            Ok(fetched) => fetched
                .snapshot
                .load(&claim.path)
                .map(|files| (fetched, files)),
            Err(error) => {
                reason = (ProblemKind::SourceFailed, error.clone());
                continue;
            }
        };
        let (fetched, files) = match loaded {
            Ok(loaded) => loaded,
            // Normal at one commit; the other may still have it.
            Err(SourceError::NoSkillAt(_)) => continue,
            Err(error) => {
                reason = (ProblemKind::SourceFailed, error.to_string());
                continue;
            }
        };
        if usable(&claim.path, &files).map_or(true, |skill| skill.name != name) {
            continue;
        }
        let same = |copy: &Option<FileSet>| copy.as_ref().is_some_and(|copy| is_copy(copy, &files));
        if installed.iter().all(same) {
            return Ok((fetched, files));
        }
        newest.get_or_insert((fetched, files));
    }
    match newest {
        Some(newest) if force => Ok(newest),
        Some(_) => Err(match &claim.trouble {
            Some(trouble) => (ProblemKind::SourceFailed, trouble.clone()),
            None => (ProblemKind::Differs, id),
        }),
        None => Err(reason),
    }
}

fn readers(scope: Scope, targets: &[String]) -> Vec<String> {
    agents()
        .into_iter()
        .filter(|agent| {
            agent
                .dirs(scope)
                .iter()
                .any(|dir| targets.iter().any(|t| t == dir))
        })
        .map(|agent| agent.id.to_string())
        .collect()
}

fn foreign_lock_path(context: &ScopeContext) -> PathBuf {
    match context.scope {
        Scope::Project => context.base.join("skills-lock.json"),
        Scope::User => context.base.join(".agents").join(".skill-lock.json"),
    }
}

fn read_claims(context: &ScopeContext) -> Result<Claims, EngineError> {
    let path = foreign_lock_path(context);
    let text = match std::fs::read(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(error) => return Err(error).at("read", &path),
    };
    let lock: ForeignLock = serde_json::from_slice(&text)
        .map_err(std::io::Error::from)
        .at("understand", &path)?;
    // One entry in an unknown form must not stop the others.
    Ok(lock
        .skills
        .into_iter()
        .map(|(name, value)| {
            let claim = serde_json::from_value(value)
                .map_err(|_| "its entry in the other lockfile is not understood".to_string())
                .and_then(to_claim);
            (name, claim)
        })
        .collect())
}

fn to_claim(entry: ForeignEntry) -> Result<Claim, String> {
    let source = match (entry.source_type.as_str(), entry.source_url) {
        ("github", _) => format!("github:{}", entry.source),
        ("gitlab" | "git", Some(url)) => url,
        (kind, _) => {
            return Err(format!(
                "its source has the type `{kind}`, which is not supported"
            ));
        }
    };
    let mut spec = SourceSpec::parse(&source).map_err(|error| error.to_string())?;
    if spec.skill.take().is_some() || !matches!(spec.origin, Origin::Git { .. }) {
        return Err("its source is not a repository".into());
    }
    if let Some(reference) = entry.reference {
        spec.requested = Requested::parse(&reference)?;
    }
    let file = entry
        .skill_path
        .ok_or("the other lockfile does not say where it is in its source")?;
    let path = file
        .strip_suffix(SKILL_FILE)
        .unwrap_or(&file)
        .trim_end_matches('/');
    if !path.is_empty() {
        check_relative_path(path).map_err(|error| error.to_string())?;
    }
    let full = |id: &String| matches!(Requested::parse(id), Ok(Requested::Commit(_)));
    Ok(Claim {
        spec,
        path: path.into(),
        commit: entry.commit.filter(full),
        tree: entry.skill_folder_hash.filter(full),
        trouble: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn claim(json: &str) -> Result<Claim, String> {
        to_claim(serde_json::from_str(json).unwrap())
    }

    #[test]
    fn reads_entries_and_refuses_hostile_ones() {
        let good = claim(
            r#"{"source":"o/r","sourceType":"github","skillPath":"skills/a/SKILL.md","skillFolderHash":"x"}"#,
        )
        .unwrap();
        assert_eq!(
            (good.spec.origin.id().as_str(), good.path.as_str()),
            ("github:o/r", "skills/a")
        );
        let root = claim(r#"{"source":"o/r","sourceType":"github","skillPath":"SKILL.md"}"#);
        assert_eq!(root.unwrap().path, "");
        for bad in [
            r#"{"source":"o/r","sourceType":"github","skillPath":"../../x/SKILL.md"}"#,
            r#"{"source":"o/r","sourceType":"github","skillPath":"a/SKILL.md","ref":"--upload-pack=x"}"#,
            r#"{"source":"-x/r","sourceType":"github","skillPath":"a/SKILL.md"}"#,
            r#"{"source":"x","sourceType":"git","sourceUrl":"ext::sh -c x","skillPath":"a/SKILL.md"}"#,
            r#"{"source":"x","sourceType":"git","sourceUrl":"./local","skillPath":"a/SKILL.md"}"#,
            r#"{"source":"x","sourceType":"well-known","skillPath":"a/SKILL.md"}"#,
            r#"{"source":"o/r","sourceType":"github"}"#,
        ] {
            assert!(claim(bad).is_err(), "{bad}");
        }
    }
}

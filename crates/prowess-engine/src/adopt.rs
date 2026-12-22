//! Taking over skills that `npx skills` installed.
//!
//! Its lockfiles say where each skill came from. A skill is adopted when its
//! files match that source exactly, so adopting changes our lockfile and
//! nothing else. The other tool's files are only read.

use crate::context::{Engine, ScopeContext};
use crate::error::{EngineError, IoContext};
use crate::inventory::Unmanaged;
use crate::lockfile::LockEntry;
use crate::ops::{Fetched, lock_source, parallel, usable, version_of};
use crate::plan::{Folder, Plan, Planner, Problem, ProblemKind, read_folder};
use prowess_agents::{AGENTS, Scope};
use prowess_core::{FileSet, SKILL_FILE, check_relative_path};
use prowess_source::{Origin, Requested, SourceError, SourceSpec};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;
use std::path::PathBuf;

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
}

/// Where the other tool says a skill came from. Checked, but not trusted.
#[derive(Debug, Clone)]
struct Claim {
    spec: SourceSpec,
    path: String,
    commit: Option<String>,
}

/// What is asked of the network: a source, and the commit if one is known.
type Request = (String, String, Option<String>);

impl Engine {
    /// `names` limits the plan; empty means every skill that can be adopted.
    pub fn plan_adopt(
        &self,
        context: &ScopeContext,
        names: &[String],
        force: bool,
    ) -> Result<Plan, EngineError> {
        let claims = read_claims(context)?;
        let mut folders: BTreeMap<String, Vec<Unmanaged>> = BTreeMap::new();
        for found in context.inventory()?.unmanaged {
            // Links lead to one of the real folders and stay as they are.
            if !found.link {
                folders.entry(found.name.clone()).or_default().push(found);
            }
        }
        if let Some(missing) = names.iter().find(|name| !folders.contains_key(*name)) {
            return Err(EngineError::NotInstalled(missing.clone()));
        }
        folders.retain(|name, _| match names {
            [] => claims.contains_key(name),
            _ => names.contains(name),
        });

        let requests: BTreeSet<Request> = folders
            .keys()
            .filter_map(|name| claims.get(name)?.as_ref().ok())
            .flat_map(|claim| {
                let request = |commit| {
                    (
                        claim.spec.origin.id(),
                        claim.spec.requested.to_string(),
                        commit,
                    )
                };
                [
                    Some(request(None)),
                    claim.commit.clone().map(|commit| request(Some(commit))),
                ]
            })
            .flatten()
            .collect();
        let specs: BTreeMap<String, &SourceSpec> = claims
            .values()
            .flatten()
            .map(|claim| (claim.spec.origin.id(), &claim.spec))
            .collect();
        let sources: BTreeMap<Request, Result<Fetched, String>> = parallel(
            requests.into_iter().collect(),
            |(id, requested, commit): &Request| {
                let requested = match (commit, requested.as_str()) {
                    (Some(commit), _) => Requested::parse(commit)?,
                    (None, "") => Requested::Default,
                    (None, text) => Requested::parse(text)?,
                };
                let spec = SourceSpec {
                    requested,
                    ..specs[id].clone()
                };
                let fetched = self
                    .fetch(&spec, &context.base)
                    .map_err(|error| error.to_string())?;
                let paths = folders
                    .keys()
                    .filter_map(|name| claims.get(name)?.as_ref().ok())
                    .filter(|claim| claim.spec.origin.id() == *id)
                    .map(|claim| claim.path.as_str());
                fetched
                    .snapshot
                    .prefetch(paths)
                    .map_err(|error| error.to_string())?;
                Ok(fetched)
            },
        )
        .into_iter()
        .collect();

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
            match find_match(&name, claim, &found, &sources, force) {
                Ok((fetched, files)) => {
                    let skill = usable(&claim.path, &files)?;
                    let targets: Vec<String> = found.iter().map(|f| f.dir.clone()).collect();
                    let entry = LockEntry {
                        name,
                        source: lock_source(&fetched.origin, context),
                        path: claim.path.clone(),
                        requested: Some(claim.spec.requested.to_string())
                            .filter(|text| !text.is_empty()),
                        revision: fetched.revision().map(String::from),
                        version: version_of(fetched.resolved.as_ref(), &skill),
                        checksum: files.checksum(),
                        agents: readers(context.scope, &targets),
                        targets,
                    };
                    planner.put(entry, &files)?;
                }
                Err((kind, why)) => planner.skip(problem(kind, why)),
            }
        }
        Ok(planner.finish())
    }
}

/// The version of the skill whose files are what is installed. With `force`,
/// the newest one if none matches.
fn find_match<'a>(
    name: &str,
    claim: &Claim,
    found: &[Unmanaged],
    sources: &'a BTreeMap<Request, Result<Fetched, String>>,
    force: bool,
) -> Result<(&'a Fetched, FileSet), (ProblemKind, String)> {
    let installed: Vec<Option<String>> = found
        .iter()
        .map(|place| match read_folder(&place.path) {
            Folder::Files(files) => Some(files.checksum()),
            _ => None,
        })
        .collect();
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
        let checksum = files.checksum();
        if installed.iter().all(|sum| sum.as_ref() == Some(&checksum)) {
            return Ok((fetched, files));
        }
        newest.get_or_insert((fetched, files));
    }
    match newest {
        Some(newest) if force => Ok(newest),
        Some(_) => Err((ProblemKind::Differs, id)),
        None => Err(reason),
    }
}

fn readers(scope: Scope, targets: &[String]) -> Vec<String> {
    AGENTS
        .iter()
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

fn read_claims(
    context: &ScopeContext,
) -> Result<BTreeMap<String, Result<Claim, String>>, EngineError> {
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
    if spec.skill.take().is_some() || matches!(spec.origin, Origin::Local(_)) {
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
    let commit = entry
        .commit
        .filter(|commit| matches!(Requested::parse(commit), Ok(Requested::Commit(_))));
    Ok(Claim {
        spec,
        path: path.into(),
        commit,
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

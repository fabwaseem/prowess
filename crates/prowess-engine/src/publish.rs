// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! A new version of the skills in a repository: they are checked, what is new
//! is written down, and git gets a tag. Others get it by that tag.

use crate::author::faults;
use crate::context::Engine;
use crate::error::EngineError;
use prowess_core::{FileSet, IssueLevel, validate};
use prowess_source::{Origin, Requested, SourceSpec, run};
use semver::Version;
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const LOCAL: Duration = Duration::from_secs(60);
const REMOTE: Duration = Duration::from_secs(300);
/// Titles of changes in the notes of one skill.
const MOST_TITLES: usize = 20;

/// Which number the new version gets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NewVersion {
    Patch,
    Minor,
    Major,
    Exact(Version),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Change {
    New,
    Changed,
    Removed,
}

/// What would be published.
#[derive(Debug, Clone, Serialize)]
pub struct Release {
    pub root: PathBuf,
    pub tag: String,
    /// The version before.
    pub last: Option<String>,
    /// The skills, and what happened to them since then.
    pub changes: BTreeMap<String, Change>,
    pub skills: usize,
    pub notes: String,
    /// What could be better, and does not stop it.
    pub warnings: Vec<String>,
    /// Where others get it from, if there is such a place.
    pub remote: Option<String>,
    commit: String,
}

fn failed(why: impl Into<String>) -> EngineError {
    EngineError::Publish(why.into())
}

/// The user's own git, with their own settings: it is their repository.
fn git(root: &Path, args: &[&str], wait: Duration) -> Result<String, EngineError> {
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(root)
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("LC_ALL", "C");
    let ran = run(&mut command, None, wait).map_err(|error| failed(format!("git: {error}")))?;
    if ran.status.success() {
        return Ok(String::from_utf8_lossy(&ran.stdout).trim_end().into());
    }
    let error = String::from_utf8_lossy(&ran.stderr);
    let line = error.lines().rfind(|line| !line.trim().is_empty());
    Err(failed(format!("git: {}", line.unwrap_or("it failed"))))
}

fn version_of(tag: &str) -> Option<Version> {
    Version::parse(tag.strip_prefix('v')?).ok()
}

fn next(last: Option<&Version>, wanted: &NewVersion) -> Result<Version, EngineError> {
    let Some(last) = last else {
        return Ok(match wanted {
            NewVersion::Exact(version) => version.clone(),
            NewVersion::Major => Version::new(1, 0, 0),
            NewVersion::Minor | NewVersion::Patch => Version::new(0, 1, 0),
        });
    };
    let version = match wanted {
        NewVersion::Patch if !last.pre.is_empty() => {
            Version::new(last.major, last.minor, last.patch)
        }
        NewVersion::Patch => Version::new(last.major, last.minor, last.patch + 1),
        NewVersion::Minor => Version::new(last.major, last.minor + 1, 0),
        NewVersion::Major => Version::new(last.major + 1, 0, 0),
        NewVersion::Exact(version) => version.clone(),
    };
    if version <= *last {
        return Err(failed(format!("v{last} is already out, which is newer")));
    }
    Ok(version)
}

/// The names of the skills in a commit are those of their folders.
fn skills_at(root: &Path, commit: &str) -> Result<BTreeMap<String, String>, EngineError> {
    let files = git(root, &["ls-tree", "-r", "-z", "--name-only", commit], LOCAL)?;
    let folders = files
        .split('\0')
        .filter_map(|path| path.strip_suffix("SKILL.md"))
        .filter(|folder| folder.is_empty() || folder.ends_with('/'))
        .map(|folder| folder.trim_end_matches('/'));
    let mut found = BTreeMap::new();
    for folder in folders {
        let object = format!("{commit}:{folder}");
        let tree = git(root, &["rev-parse", &object], LOCAL)?;
        found.insert(folder.into(), tree);
    }
    Ok(found)
}

impl Engine {
    /// Checks everything and changes nothing.
    pub fn plan_release(&self, folder: &Path, wanted: &NewVersion) -> Result<Release, EngineError> {
        let root = git(folder, &["rev-parse", "--show-toplevel"], LOCAL)
            .map_err(|_| failed("this folder is in no git repository"))?;
        let root = PathBuf::from(root);
        let state = git(&root, &["status", "--porcelain"], LOCAL)?;
        if !state.is_empty() {
            return Err(failed(format!(
                "{} changed files are not committed yet",
                state.lines().count()
            )));
        }
        let commit = git(&root, &["rev-parse", "--verify", "HEAD^{commit}"], LOCAL)
            .map_err(|_| failed("there is no commit yet"))?;

        let spec = SourceSpec {
            origin: Origin::Local(root.clone()),
            skill: None,
            requested: Requested::Default,
        };
        let fetched = self.fetch(&spec, Path::new(""))?;
        let offered = fetched.offered();
        if offered.is_empty() {
            return Err(EngineError::NoSkills(root.display().to_string()));
        }
        let mut problems = Vec::new();
        let mut warnings = Vec::new();
        let mut names: BTreeMap<String, String> = BTreeMap::new();
        for candidate in &offered {
            let (name, _) = match &candidate.parsed {
                Ok(parsed) => parsed,
                Err(error) => {
                    problems.push(format!("{}: {error}", candidate.path));
                    continue;
                }
            };
            let files: FileSet = fetched.load(candidate)?;
            let own = candidate.path.rsplit('/').next();
            let own = own.filter(|name| !name.is_empty());
            problems.extend(faults(&files, own).map(|fault| format!("{name}: {fault}")));
            let small = validate(&files, own).into_iter();
            let small = small.filter(|issue| issue.level != IssueLevel::Error);
            warnings.extend(small.map(|issue| format!("{name}: {}", issue.message)));
            if names.values().any(|known| known == name) {
                problems.push(format!("{name}: there are two skills with this name"));
            }
            names.insert(candidate.path.clone(), name.clone());
        }
        if !problems.is_empty() {
            return Err(EngineError::NotReady(problems));
        }

        let tags = git(&root, &["tag", "--merged", &commit], LOCAL)?;
        let last = tags.lines().filter_map(version_of).max();
        let version = next(last.as_ref(), wanted)?;
        let tag = format!("v{version}");
        if !git(&root, &["tag", "--list", &tag], LOCAL)?.is_empty() {
            return Err(failed(format!("there is already a tag {tag}")));
        }
        let last = last.map(|version| format!("v{version}"));

        let now = skills_at(&root, &commit)?;
        let before = match &last {
            Some(last) => skills_at(&root, last)?,
            None => BTreeMap::new(),
        };
        let called = |folder: &str| {
            let own = names.get(folder).cloned();
            own.unwrap_or_else(|| folder.rsplit('/').next().unwrap_or_default().into())
        };
        let mut changes = BTreeMap::new();
        let mut notes = String::new();
        for folder in names.keys() {
            let change = match before.get(folder) {
                None => Change::New,
                Some(tree) if now.get(folder) != Some(tree) => Change::Changed,
                Some(_) => continue,
            };
            let name = called(folder);
            match (change, &last) {
                (Change::Changed, Some(last)) => {
                    notes += &format!("{name}:\n");
                    let most = format!("--max-count={MOST_TITLES}");
                    let range = format!("{last}..{commit}");
                    let place = format!(":(literal){folder}");
                    let mut args = vec!["log", "--no-merges", "--format=%s", &most, &range, "--"];
                    if !folder.is_empty() {
                        args.push(&place);
                    }
                    for title in git(&root, &args, LOCAL)?.lines() {
                        notes += &format!("- {title}\n");
                    }
                }
                _ => notes += &format!("{name}: new\n"),
            }
            changes.insert(name, change);
        }
        for folder in before.keys().filter(|folder| !now.contains_key(*folder)) {
            let name = called(folder);
            // It may only have moved.
            if !names.values().any(|known| *known == name) {
                notes += &format!("{name}: removed\n");
                changes.insert(name, Change::Removed);
            }
        }
        if changes.is_empty() {
            return Err(failed(format!(
                "no skill has changed since {}",
                last.unwrap_or_default()
            )));
        }
        let remotes = git(&root, &["remote"], LOCAL)?;
        let mut remotes = remotes.lines();
        let remote = match (
            remotes.clone().find(|name| *name == "origin"),
            remotes.next(),
        ) {
            (Some(origin), _) => Some(origin),
            (None, first) => first,
        };
        Ok(Release {
            remote: remote.map(String::from),
            skills: names.len(),
            root,
            tag,
            last,
            changes,
            notes,
            warnings,
            commit,
        })
    }

    /// Writes the tag, and sends it and its commit to the remote if `push`.
    pub fn publish(&self, release: &Release, push: bool) -> Result<(), EngineError> {
        let Release { root, tag, .. } = release;
        let text = format!("{tag}\n\n{}", release.notes);
        let args = ["tag", "-a", "--cleanup=verbatim", tag, "-m", &text];
        git(root, &[&args[..], &[&release.commit]].concat(), LOCAL)?;
        let (true, Some(remote)) = (push, &release.remote) else {
            return Ok(());
        };
        // Only the tag: a branch may have rules of its own.
        let name = format!("refs/tags/{tag}");
        git(root, &["push", remote, &name], REMOTE)
            .map(drop)
            .map_err(|error| {
                failed(format!(
                    "the tag {tag} is written, but could not be sent: {error}"
                ))
            })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a panic is how a test fails")]
    use super::*;

    #[test]
    fn versions_go_up() {
        let last = Version::new(1, 4, 2);
        let after = |wanted| next(Some(&last), &wanted).unwrap().to_string();
        assert_eq!(after(NewVersion::Patch), "1.4.3");
        assert_eq!(after(NewVersion::Minor), "1.5.0");
        assert_eq!(after(NewVersion::Major), "2.0.0");
        let old = NewVersion::Exact(Version::new(1, 4, 2));
        assert!(next(Some(&last), &old).is_err());
        assert_eq!(next(None, &NewVersion::Patch).unwrap().to_string(), "0.1.0");
        let early = Version::parse("2.0.0-beta.1").unwrap();
        assert_eq!(
            next(Some(&early), &NewVersion::Patch).unwrap().to_string(),
            "2.0.0"
        );
    }
}

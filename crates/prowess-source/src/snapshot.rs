// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! One fixed state of a source, and the skills found in it.

use crate::archive::{Unpack, unpack};
use crate::git::{Git, TreeEntry};
use crate::web::{Entry, Site};
use crate::{Origin, SourceError};
use prowess_core::{FileSet, FileSetError, Limits, SKILL_FILE, Skill, is_ignored_component};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

/// Deep enough for monorepos, shallow enough to stay quick.
const MAX_DEPTH: usize = 8;
const MAX_FOLDERS: usize = 20_000;

/// A folder with a `SKILL.md`. Broken ones are kept so they can be reported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    /// `/`-separated, empty for the root of the source.
    pub path: String,
    pub parsed: Result<(String, String), String>,
    /// Below a folder such as `.claude`: usually tools for working on the
    /// source itself, not something it publishes.
    pub hidden: bool,
    /// Other places in the source with exactly the same content.
    pub also_at: Vec<String>,
}

impl Candidate {
    pub fn name(&self) -> Option<&str> {
        self.parsed.as_ref().ok().map(|(name, _)| name.as_str())
    }

    pub fn description(&self) -> Option<&str> {
        self.parsed
            .as_ref()
            .ok()
            .map(|(_, description)| description.as_str())
    }
}

#[derive(Debug)]
pub struct Snapshot {
    pub candidates: Vec<Candidate>,
    /// The commit, for git sources.
    pub revision: Option<String>,
    limits: Limits,
    place: Place,
}

#[derive(Debug)]
enum Place {
    Git {
        git: Git,
        repo: PathBuf,
        entries: Vec<TreeEntry>,
    },
    Web(Site),
    Local(PathBuf),
    Archive(FileSet),
}

/// Path, SKILL.md content or why it is unreadable, identity of the folder.
type Found = (String, Result<Vec<u8>, String>, Option<String>);

impl Snapshot {
    /// `revision` is required for git and ignored for anything else.
    pub fn open(git: &Git, origin: &Origin, revision: Option<&str>) -> Result<Self, SourceError> {
        let mut snapshot = Self::open_unlisted(git, origin, revision)?;
        snapshot.candidates = snapshot.discover()?;
        Ok(snapshot)
    }

    /// Like `open`, but leaves `candidates` empty. Needs less from the network
    /// when the path of a skill is already known.
    pub fn open_unlisted(
        git: &Git,
        origin: &Origin,
        revision: Option<&str>,
    ) -> Result<Self, SourceError> {
        let (place, revision) = match (origin, revision) {
            (Origin::Local(path), _) if path.is_file() => (
                Place::Archive(read_archive(path, &Limits::default())?),
                None,
            ),
            (Origin::Local(path), _) => {
                if !path.is_dir() {
                    return Err(SourceError::NothingHere(path.clone()));
                }
                (Place::Local(path.clone()), None)
            }
            (Origin::Web(host), _) => (Place::Web(Site::open(host, git.stop.clone())?), None),
            (Origin::Git { url, .. }, Some(revision)) => {
                let repo = git.fetch(url, revision)?;
                let entries = git.list_tree(&repo, revision)?;
                (
                    Place::Git {
                        git: git.clone(),
                        repo,
                        entries,
                    },
                    Some(revision.to_string()),
                )
            }
            (Origin::Git { url, .. }, None) => return Err(SourceError::Empty(url.clone())),
        };
        Ok(Self {
            candidates: Vec::new(),
            revision,
            limits: Limits::default(),
            place,
        })
    }

    fn discover(&self) -> Result<Vec<Candidate>, SourceError> {
        let mut found: Vec<Found> = Vec::new();
        match &self.place {
            // The list has all that is needed; nothing is downloaded yet.
            Place::Web(site) => {
                let candidate = |entry: &Entry| Candidate {
                    path: entry.name.clone(),
                    parsed: Ok((entry.name.clone(), entry.description.clone())),
                    hidden: false,
                    also_at: Vec::new(),
                };
                return Ok(site.entries.iter().map(candidate).collect());
            }
            Place::Local(root) => {
                for path in local_skill_folders(root)? {
                    let file = root.join(&path).join(SKILL_FILE);
                    found.push((
                        path,
                        fs::read(file).map_err(|error| error.to_string()),
                        None,
                    ));
                }
            }
            Place::Archive(files) => {
                for (path, file) in files.iter() {
                    if let Some(folder) = skill_folder(path).filter(|folder| is_searched(folder)) {
                        found.push((folder.into(), Ok(file.bytes.clone()), None));
                    }
                }
            }
            Place::Git { git, repo, entries } => {
                let folders: BTreeMap<&str, &str> = entries
                    .iter()
                    .filter(|entry| entry.mode == "040000")
                    .map(|entry| (entry.path.as_str(), entry.oid.as_str()))
                    .collect();
                let mut files: Vec<(&str, &TreeEntry)> = entries
                    .iter()
                    .filter(|entry| entry.mode.starts_with("100"))
                    .filter_map(|entry| Some((skill_folder(&entry.path)?, entry)))
                    .filter(|(folder, _)| is_searched(folder))
                    .collect();
                let sizes = self.download(git, repo, files.iter().map(|(_, entry)| *entry))?;
                files.retain(|(_, entry)| sizes[&entry.oid] <= self.limits.max_file_bytes);
                let oids: Vec<&str> = files.iter().map(|(_, entry)| entry.oid.as_str()).collect();
                for ((folder, _), bytes) in files.iter().zip(git.read_blobs(repo, &oids)?) {
                    let identity = folders.get(folder).map(|oid| oid.to_string());
                    found.push((folder.to_string(), Ok(bytes), identity));
                }
            }
        }
        found.sort_by(|a, b| a.0.cmp(&b.0));

        // A SKILL.md below another skill is part of that skill. The root is an
        // exception, or a root skill would hide the rest of its repository.
        let folders: Vec<String> = found.iter().map(|(path, ..)| path.clone()).collect();
        found.retain(|(path, ..)| {
            !folders
                .iter()
                .any(|outer| !outer.is_empty() && path.starts_with(&format!("{outer}/")))
        });

        let mut candidates: Vec<(Candidate, Option<String>)> = Vec::new();
        for (path, content, identity) in found {
            let hidden = path.split('/').any(|part| part.starts_with('.'));
            let parsed = content.and_then(|bytes| {
                Skill::parse(&bytes)
                    .map(|skill| (skill.name, skill.description))
                    .map_err(|error| error.to_string())
            });
            let twin = identity.is_some().then(|| {
                candidates
                    .iter_mut()
                    .find(|(other, id)| *id == identity && other.parsed == parsed)
            });
            match twin.flatten() {
                // Prefer the published copy over a hidden one.
                Some((other, _)) if other.hidden && !hidden => {
                    other.also_at.push(std::mem::replace(&mut other.path, path));
                    other.hidden = false;
                }
                Some((other, _)) => other.also_at.push(path),
                None => candidates.push((
                    Candidate {
                        path,
                        parsed,
                        hidden,
                        also_at: Vec::new(),
                    },
                    identity,
                )),
            }
        }
        Ok(candidates
            .into_iter()
            .map(|(candidate, _)| candidate)
            .collect())
    }

    fn download<'a>(
        &self,
        git: &Git,
        repo: &Path,
        entries: impl Iterator<Item = &'a TreeEntry>,
    ) -> Result<HashMap<String, u64>, SourceError> {
        let oids: Vec<&str> = entries.map(|entry| entry.oid.as_str()).collect();
        git.ensure_blobs(repo, self.revision.as_deref().unwrap_or_default(), &oids)
    }

    /// Offers local copies of files, so that identical ones are not downloaded.
    pub fn seed(&self, files: &[PathBuf]) -> Result<(), SourceError> {
        match &self.place {
            Place::Git { git, repo, .. } => git.seed(repo, files),
            Place::Web(_) | Place::Local(_) | Place::Archive(_) => Ok(()),
        }
    }

    /// Downloads several skills in one request, so that loading them needs no
    /// more network. Paths that do not exist or hold
    /// too many files are left for `load` to report.
    pub fn prefetch<'a>(
        &self,
        paths: impl IntoIterator<Item = &'a str>,
    ) -> Result<(), SourceError> {
        let Place::Git { git, repo, entries } = &self.place else {
            return Ok(());
        };
        let mut files = Vec::new();
        for folder in paths {
            let inside: Vec<&TreeEntry> = entries
                .iter()
                .filter(|entry| entry.is_file())
                .filter(|entry| {
                    folder.is_empty()
                        || entry
                            .path
                            .strip_prefix(folder)
                            .is_some_and(|rest| rest.starts_with('/'))
                })
                .collect();
            // `load` refuses a skill with too many files; do not download it.
            if inside.len() <= self.limits.max_files {
                files.extend(inside);
            }
        }
        self.download(git, repo, files.into_iter()).map(drop)
    }

    /// Loads all files of the skill at `path`, applying every safety check.
    pub fn load(&self, path: &str) -> Result<FileSet, SourceError> {
        if let Place::Git { entries, .. } = &self.place {
            let file = if path.is_empty() {
                SKILL_FILE.to_string()
            } else {
                format!("{path}/{SKILL_FILE}")
            };
            if !entries.iter().any(|entry| entry.path == file) {
                return Err(SourceError::NoSkillAt(path.into()));
            }
        }
        self.load_folder(path)
    }

    /// Like `load`, for a folder that need not be a skill.
    pub fn load_folder(&self, path: &str) -> Result<FileSet, SourceError> {
        let (git, repo, entries) = match &self.place {
            Place::Local(root) => return Ok(FileSet::from_dir(&root.join(path), &self.limits)?),
            Place::Web(site) => return site.load(path, &self.limits),
            Place::Archive(files) => return part_of(files, path, &self.limits),
            Place::Git { git, repo, entries } => (git, repo, entries),
        };
        let prefix = if path.is_empty() {
            String::new()
        } else {
            format!("{path}/")
        };
        let inside: BTreeMap<&str, &TreeEntry> = entries
            .iter()
            .filter(|entry| entry.mode != "040000")
            .filter_map(|entry| Some((entry.path.strip_prefix(&prefix)?, entry)))
            .filter(|(rel, _)| !rel.split('/').any(is_ignored_component))
            .collect();
        if inside.is_empty() {
            return Err(SourceError::NothingAt(path.into()));
        }
        // Checked before any content is downloaded or read, as far as possible:
        // a server does not say how large a file is before sending it.
        if inside.len() > self.limits.max_files {
            return Err(FileSetError::TooManyFiles(self.limits.max_files).into());
        }
        let regular = inside.values().filter(|entry| entry.mode != "160000");
        let sizes = self.download(git, repo, regular.copied())?;
        if sizes.values().sum::<u64>() > self.limits.max_total_bytes {
            return Err(FileSetError::TooLarge(self.limits.max_total_bytes).into());
        }

        let links: Vec<&str> = inside
            .values()
            .filter(|e| e.mode == "120000")
            .map(|e| e.oid.as_str())
            .collect();
        let mut targets = git.read_blobs(repo, &links)?.into_iter();
        let mut sources: Vec<(&str, &TreeEntry)> = Vec::with_capacity(inside.len());
        for (rel, entry) in &inside {
            match entry.mode.as_str() {
                "100644" | "100755" | "100664" => sources.push((rel, entry)),
                "120000" => {
                    let target = targets.next().unwrap_or_default();
                    let target = String::from_utf8_lossy(&target).into_owned();
                    let real = resolve_link(rel, &target)
                        .and_then(|path| inside.get(path.as_str()).copied())
                        .filter(|entry| entry.mode.starts_with("100"));
                    match real {
                        Some(real) => sources.push((rel, real)),
                        None => {
                            return Err(FileSetError::UnsafeLink {
                                path: rel.to_string(),
                                target,
                            }
                            .into());
                        }
                    }
                }
                // A submodule, whose content is in another repository.
                _ => return Err(FileSetError::SpecialFile(rel.to_string()).into()),
            }
        }
        let oids: Vec<&str> = sources
            .iter()
            .map(|(_, entry)| entry.oid.as_str())
            .collect();
        let mut files = FileSet::new();
        for ((rel, entry), bytes) in sources.iter().zip(git.read_blobs(repo, &oids)?) {
            files.insert(rel, bytes, entry.mode == "100755", &self.limits)?;
        }
        Ok(files)
    }
}

fn read_archive(path: &Path, limits: &Limits) -> Result<FileSet, SourceError> {
    let failed = |source| SourceError::Io {
        path: path.into(),
        source,
    };
    let size = fs::metadata(path).map_err(failed)?.len();
    if size > limits.max_total_bytes {
        return Err(FileSetError::TooLarge(limits.max_total_bytes).into());
    }
    let bytes = fs::read(path).map_err(failed)?;
    unpack(&bytes, limits).map_err(|error| match error {
        Unpack::Files(error) => error.into(),
        Unpack::Archive(detail) => SourceError::Archive {
            path: path.into(),
            detail,
        },
    })
}

fn part_of(files: &FileSet, folder: &str, limits: &Limits) -> Result<FileSet, SourceError> {
    let mut part = FileSet::new();
    for (path, file) in files.iter() {
        let inside = match folder {
            "" => Some(path),
            _ => path
                .strip_prefix(folder)
                .and_then(|rest| rest.strip_prefix('/')),
        };
        if let Some(inside) = inside {
            part.insert(inside, file.bytes.clone(), file.executable, limits)?;
        }
    }
    if part.is_empty() {
        return Err(SourceError::NothingAt(folder.into()));
    }
    Ok(part)
}

fn skill_folder(path: &str) -> Option<&str> {
    if path == SKILL_FILE {
        return Some("");
    }
    path.strip_suffix(SKILL_FILE)?.strip_suffix('/')
}

fn is_searched(folder: &str) -> bool {
    folder.split('/').count() <= MAX_DEPTH
        && !folder
            .split('/')
            .any(|part| part == "node_modules" || is_ignored_component(part))
}

/// `None` if the link points outside the skill.
fn resolve_link(link: &str, target: &str) -> Option<String> {
    if target.starts_with('/') || target.contains('\\') {
        return None;
    }
    let mut parts: Vec<&str> = link.split('/').collect();
    parts.pop();
    for part in target.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            _ => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

fn local_skill_folders(root: &Path) -> Result<Vec<String>, SourceError> {
    let mut found = Vec::new();
    let mut pending = vec![String::new()];
    let mut visited = 0;
    while let Some(rel) = pending.pop() {
        visited += 1;
        if visited > MAX_FOLDERS {
            break;
        }
        let dir = root.join(&rel);
        if dir.join(SKILL_FILE).is_file() {
            found.push(rel.clone());
            if !rel.is_empty() {
                continue;
            }
        }
        let read = fs::read_dir(&dir).map_err(|source| SourceError::Io {
            path: dir.clone(),
            source,
        })?;
        for entry in read.flatten() {
            // `file_type` does not follow links, so loops are impossible.
            if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                continue;
            }
            if let Some(name) = entry.file_name().to_str() {
                let child = if rel.is_empty() {
                    name.into()
                } else {
                    format!("{rel}/{name}")
                };
                if is_searched(&child) {
                    pending.push(child);
                }
            }
        }
    }
    Ok(found)
}

// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! For people who write skills: starting one, and preparing a folder of them
//! for a website.

use crate::context::Engine;
use crate::error::{EngineError, IoContext};
use crate::fsx::write_atomic;
use prowess_audit::{Severity, audit};
use prowess_core::{FileSet, IssueLevel, SKILL_FILE, is_valid_name, validate};
use prowess_source::{Archive, Origin, PUBLISH_FOLDER, Requested, SourceSpec, index, is_index};
use serde::Serialize;
use std::collections::BTreeSet;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

const BODY: &str = "\
## When to use this

Say which requests this is for, and which it is not for.

## Steps

1. Write each step as you would for a colleague on their first day.
2. Give the exact command or file where there is one.

## Check the result

Say how to tell that it worked.
";

#[derive(Debug, Serialize)]
pub struct Packed {
    pub folder: PathBuf,
    pub skills: Vec<String>,
}

/// Starts a skill in a new folder below `parent`. Never touches one that is
/// already there.
pub fn create_skill(parent: &Path, name: &str, description: &str) -> Result<PathBuf, EngineError> {
    if !is_valid_name(name) {
        return Err(EngineError::BadName(name.into()));
    }
    let folder = parent.join(name);
    fs::create_dir_all(parent).at("create", parent)?;
    match fs::create_dir(&folder) {
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
            return Err(EngineError::Exists(folder));
        }
        result => result.at("create", &folder)?,
    }
    // A JSON string is also a YAML string, whatever is in it.
    let description = serde_json::Value::from(description.trim());
    let text = format!("---\nname: {name}\ndescription: {description}\n---\n\n# {name}\n\n{BODY}");
    let file = folder.join(SKILL_FILE);
    fs::File::create_new(&file)
        .and_then(|mut file| file.write_all(text.as_bytes()))
        .at("write", &file)?;
    Ok(folder)
}

impl Engine {
    /// Writes what a website has to serve to offer the skills in `folder`.
    /// Nothing is written unless every one of them is fit to be published.
    pub fn pack(&self, folder: &Path, out: &Path) -> Result<Packed, EngineError> {
        let spec = SourceSpec {
            origin: Origin::Local(folder.into()),
            skill: None,
            requested: Requested::Default,
        };
        let fetched = self.fetch(&spec, Path::new(""))?;
        let offered = fetched.offered();
        if offered.is_empty() {
            return Err(EngineError::NoSkills(folder.display().to_string()));
        }
        let mut problems = Vec::new();
        let mut names = BTreeSet::new();
        let mut archives = Vec::new();
        for candidate in offered {
            let (name, description) = match &candidate.parsed {
                Ok(parsed) => parsed,
                Err(error) => {
                    problems.push(format!("{}: {error}", candidate.path));
                    continue;
                }
            };
            let files = fetched.load(candidate)?;
            // Only a skill in a folder of its own has a folder name to match.
            let own = candidate.path.rsplit('/').next();
            problems.extend(
                faults(&files, own.filter(|name| !name.is_empty()))
                    .map(|fault| format!("{name}: {fault}")),
            );
            if !names.insert(name) {
                problems.push(format!("{name}: there are two skills with this name"));
            }
            archives.push(Archive::new(name, description, &files).at("pack", folder)?);
        }
        if !problems.is_empty() {
            return Err(EngineError::NotReady(problems));
        }
        archives.sort_by(|a, b| a.name.cmp(&b.name));

        let target = out.join(PUBLISH_FOLDER);
        let list = target.join("index.json");
        refuse_others(&target, &list)?;
        fs::create_dir_all(&target).at("create", &target)?;
        for archive in &archives {
            write_atomic(&target.join(archive.file_name()), &archive.bytes)?;
        }
        // Last, so that it never names an archive that is not there yet.
        write_atomic(&list, index(&archives).as_bytes())?;
        Ok(Packed {
            folder: target,
            skills: archives.into_iter().map(|archive| archive.name).collect(),
        })
    }
}

pub(crate) fn faults(files: &FileSet, folder: Option<&str>) -> impl Iterator<Item = String> {
    let broken = validate(files, folder)
        .into_iter()
        .filter(|issue| issue.level == IssueLevel::Error)
        .map(|issue| issue.message);
    let critical = audit(files)
        .into_iter()
        .filter(|finding| finding.severity == Severity::Critical)
        .map(|finding| format!("critical finding in {}: {}", finding.file, finding.title));
    broken.chain(critical)
}

/// A folder with files, but without an index of ours, is someone else's.
fn refuse_others(target: &Path, list: &Path) -> Result<(), EngineError> {
    let empty = match fs::read_dir(target) {
        Ok(mut entries) => entries.next().is_none(),
        Err(error) if error.kind() == ErrorKind::NotFound => true,
        Err(error) => return Err(error).at("read", target),
    };
    if empty || fs::read(list).is_ok_and(|bytes| is_index(&bytes)) {
        return Ok(());
    }
    Err(EngineError::NotOurs(target.into()))
}

// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Writing the instructions of one's own skills. One that comes from somebody
//! else is not changed here: the next update would undo it.

use crate::context::{Engine, ScopeContext};
use crate::cost::tokens;
use crate::error::{EngineError, IoContext};
use crate::fsx::write_atomic;
use prowess_audit::{Finding, audit};
use prowess_core::{
    FileSet, Issue, Limits, Listed, SKILL_FILE, Trait, quality, sha256_hex, validate,
};
use prowess_source::Origin;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

/// The instructions of a skill, where they are written.
#[derive(Debug, Clone, Serialize)]
pub struct OwnText {
    pub path: PathBuf,
    pub text: String,
    pub checksum: String,
    /// It was installed from this folder, so the agents have a copy that has to
    /// be updated.
    pub copied: bool,
    /// What it said before Prowess changed it last.
    pub earlier: Option<String>,
}

/// What can be said about a skill with a new text. Sizes are in tokens.
#[derive(Debug, Clone, Serialize)]
pub struct CheckedText {
    pub issues: Vec<Issue>,
    pub findings: Vec<Finding>,
    pub quality: Vec<Trait>,
    /// At the start of every conversation.
    pub start: usize,
    /// Once an agent uses it.
    pub whole: usize,
}

fn earlier(context: &ScopeContext, name: &str) -> PathBuf {
    let folder = context.state.join("earlier-skills");
    folder.join(format!("{name}.md"))
}

fn read(path: &Path) -> Result<String, EngineError> {
    fs::read_to_string(path).at("read", path)
}

impl Engine {
    /// The folder where a skill is written, and whether agents have a copy.
    fn own_folder(
        &self,
        context: &ScopeContext,
        name: &str,
    ) -> Result<(PathBuf, bool), EngineError> {
        let lock = context.lockfile()?;
        let Some(entry) = lock.skills.get(name) else {
            let inventory = context.inventory()?;
            let mut others = inventory.unmanaged.into_iter();
            let own = others.find(|one| one.name == name);
            let own = own.ok_or_else(|| EngineError::NotInstalled(name.into()))?;
            return Ok((own.path, false));
        };
        match Origin::from_id(&entry.source, &context.base) {
            Ok(Origin::Local(folder)) if folder.is_dir() => Ok((folder.join(&entry.path), true)),
            _ => Err(EngineError::NotYours(name.into(), entry.source.clone())),
        }
    }

    pub fn own_text(&self, context: &ScopeContext, name: &str) -> Result<OwnText, EngineError> {
        let (folder, copied) = self.own_folder(context, name)?;
        let path = folder.join(SKILL_FILE);
        let text = read(&path)?;
        let before = fs::read_to_string(earlier(context, name)).ok();
        Ok(OwnText {
            checksum: sha256_hex(text.as_bytes()),
            earlier: before.filter(|before| *before != text),
            path,
            text,
            copied,
        })
    }

    /// Looks at the skill as if it had this text. Writes nothing.
    pub fn check_text(
        &self,
        context: &ScopeContext,
        name: &str,
        text: &str,
    ) -> Result<CheckedText, EngineError> {
        let (folder, _) = self.own_folder(context, name)?;
        let bad = |source| EngineError::Files {
            name: name.into(),
            source,
        };
        let limits = Limits::default();
        let old = FileSet::from_dir(&folder, &limits).map_err(bad)?;
        let mut files = FileSet::new();
        for (path, entry) in old.iter().filter(|(path, _)| *path != SKILL_FILE) {
            files
                .insert(path, entry.bytes.clone(), entry.executable, &limits)
                .map_err(bad)?;
        }
        files
            .insert(SKILL_FILE, text.into(), false, &limits)
            .map_err(bad)?;
        let listed = Listed::read(text.as_bytes(), name);
        let start = if listed.hidden {
            0
        } else {
            listed.name.chars().count() + listed.described
        };
        Ok(CheckedText {
            issues: validate(&files, Some(name)),
            findings: audit(&files),
            quality: quality(&files, Some(name)),
            start: tokens(start),
            whole: tokens(listed.size),
        })
    }

    /// `seen` is the checksum of the text that was changed. If it is another
    /// one by now, nothing is written.
    pub fn save_text(
        &self,
        context: &ScopeContext,
        name: &str,
        text: &str,
        seen: &str,
    ) -> Result<OwnText, EngineError> {
        let own = self.own_text(context, name)?;
        let _guard = context.acquire()?;
        let before = read(&own.path)?;
        if sha256_hex(before.as_bytes()) != seen {
            return Err(EngineError::InstructionsChanged(format!(
                "{SKILL_FILE} of {name}"
            )));
        }
        // An editor in a window knows only one kind of line end.
        let text = if before.contains("\r\n") && !text.contains("\r\n") {
            text.replace('\n', "\r\n")
        } else {
            text.into()
        };
        if text == before {
            return Ok(own);
        }
        let kept = earlier(context, name);
        if let Some(folder) = kept.parent() {
            fs::create_dir_all(folder).at("create", folder)?;
        }
        write_atomic(&kept, before.as_bytes())?;
        // A link stays one.
        let real = fs::canonicalize(&own.path).at("read", &own.path)?;
        write_atomic(&real, text.as_bytes())?;
        Ok(OwnText {
            checksum: sha256_hex(text.as_bytes()),
            text,
            earlier: Some(before),
            ..own
        })
    }
}

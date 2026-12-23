// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! The parts of Prowess that know what a skill *is*, and nothing about
//! agents, git or installation.

mod files;
mod path;
mod quality;
mod skill;
mod validate;

pub use files::{FileEntry, FileSet, FileSetError, Limits, is_ignored_component, sha256_hex};
pub use path::{PathError, check_relative_path};
pub use quality::{Trait, quality};
pub use skill::{Listed, SKILL_FILE, Skill, SkillError};
pub use validate::{Issue, IssueLevel, is_valid_name, validate};

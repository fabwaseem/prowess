// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Where skills come from: parsing what the user typed, fetching it, and
//! finding the skills inside. Decides nothing about installation.

mod archive;
mod git;
mod http;
mod process;
mod publish;
mod snapshot;
mod spec;
mod stop;
mod web;

pub use git::{Git, RemoteRefs, Resolved};
pub use http::{Http, PostError, Reply, is_loopback};
pub use process::{Ran, RunError, end_all, hide, run};
pub use publish::{Archive, PUBLISH_FOLDER, index, is_index};
pub use snapshot::{Candidate, Snapshot};
pub use spec::{Origin, Requested, SourceSpec, SpecError};
pub use stop::Stop;

use prowess_core::FileSetError;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SourceError {
    #[error("`git` was not found; install it from https://git-scm.com and try again")]
    GitMissing,
    #[error("git could not {action}: {detail}")]
    Git { action: String, detail: String },
    #[error("git took longer than {0} seconds to {1}")]
    Timeout(u64, String),
    #[error("stopped")]
    Stopped,
    #[error("unexpected output from git while trying to {0}")]
    GitOutput(String),
    #[error("`{reference}` does not exist in {url}")]
    NoSuchRef { url: String, reference: String },
    #[error("no version tag in {url} matches `{range}`")]
    NoMatchingVersion { url: String, range: String },
    #[error("{0} has no commits")]
    Empty(String),
    #[error("there is no folder or archive at {}", .0.display())]
    NothingHere(PathBuf),
    #[error("cannot unpack {}: {detail}", path.display())]
    Archive { path: PathBuf, detail: String },
    #[error("{site}: {detail}")]
    Web { site: String, detail: String },
    #[error("there is no skill at `{0}`")]
    NoSkillAt(String),
    #[error("there is nothing at `{0}`")]
    NothingAt(String),
    #[error(transparent)]
    Files(#[from] FileSetError),
    #[error("could not access {}: {source}", path.display())]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
}

// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Looking at one skill whose place is known, without waiting for the rest of
//! its source.

use crate::context::Engine;
use crate::error::EngineError;
use crate::ops::Selection;
use prowess_core::{FileSet, SKILL_FILE};
use prowess_source::{Http, Origin, Requested, Snapshot, SourceError, SourceSpec};
use std::path::Path;
use std::sync::OnceLock;
use std::time::Duration;

const GITHUB_FILES: &str = "https://raw.githubusercontent.com";
const LARGEST: u64 = 1024 * 1024;
const WAIT: Duration = Duration::from_secs(8);

/// The files of one skill.
#[derive(Debug)]
pub struct Looked {
    pub files: FileSet,
    /// The commit, for git sources.
    pub revision: Option<String>,
}

impl Engine {
    /// The files of the skill at `path`, or with that name if there is no such
    /// path. `known` is the newest commit, if the caller has asked before.
    pub fn look(
        &self,
        spec: &SourceSpec,
        path: &str,
        known: Option<&str>,
    ) -> Result<Looked, EngineError> {
        if let Origin::Git { url, .. } = &spec.origin {
            let revision = match known {
                Some(known) => known.to_string(),
                None => {
                    let asked = std::iter::once(&spec.requested);
                    let refs = self.git.refs_for(url, asked)?;
                    refs.resolve(&spec.requested)?.revision
                }
            };
            let snapshot = Snapshot::open_unlisted(&self.git, &spec.origin, Some(&revision))?;
            match snapshot.load(path) {
                Err(SourceError::NoSkillAt(_)) => {}
                files => {
                    return Ok(Looked {
                        files: files?,
                        revision: Some(revision),
                    });
                }
            }
        }
        // Not a path, so every skill has to be asked for its name.
        let fetched = self.fetch(spec, Path::new(""))?;
        let chosen = fetched.select(&Selection::Named(vec![path.into()]))?;
        Ok(Looked {
            files: fetched.load(chosen[0])?,
            revision: fetched.revision().map(String::from),
        })
    }

    /// The instructions alone, in one short request, where the host allows
    /// that. For showing them early; [`Engine::look`] has the last word.
    pub fn glance(&self, spec: &SourceSpec, path: &str) -> Option<Vec<u8>> {
        static HTTP: OnceLock<Http> = OnceLock::new();
        let address = address(GITHUB_FILES, spec, path)?;
        let http = HTTP.get_or_init(|| Http::new(false, WAIT));
        http.get(&address, LARGEST).ok()
    }
}

fn address(host: &str, spec: &SourceSpec, path: &str) -> Option<String> {
    let Origin::Git {
        shorthand: Some(shorthand),
        ..
    } = &spec.origin
    else {
        return None;
    };
    let repository = shorthand.strip_prefix("github:")?;
    let plain = |text: &str| {
        text.chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_./".contains(c))
            && !text.split('/').any(|part| part == "..")
    };
    if spec.requested != Requested::Default || !plain(repository) || !plain(path) {
        return None;
    }
    let folder = if path.is_empty() {
        String::new()
    } else {
        format!("{path}/")
    };
    Some(format!("{host}/{repository}/HEAD/{folder}{SKILL_FILE}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plain_places_on_github_are_asked_directly() {
        let at = |source: &str, path: &str| {
            address("https://x", &SourceSpec::parse(source).unwrap(), path)
        };
        assert_eq!(
            at("o/r", "skills/a").as_deref(),
            Some("https://x/o/r/HEAD/skills/a/SKILL.md")
        );
        assert_eq!(
            at("o/r", "").as_deref(),
            Some("https://x/o/r/HEAD/SKILL.md")
        );
        for (source, path) in [
            ("gitlab:o/r", "a"),
            ("web:example.com", "a"),
            ("o/r@v1", "a"),
            ("o/r", "a?b"),
            ("o/r", "a b"),
            ("o/r", "../../p/q"),
        ] {
            assert_eq!(at(source, path), None, "{source} {path}");
        }
    }
}

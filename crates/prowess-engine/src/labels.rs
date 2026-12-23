// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! What the user says about their things: favourites, tags and a note. It
//! stays in Prowess's own folder and changes nothing for an agent.

use crate::context::Engine;
use crate::error::{EngineError, IoContext};
use crate::fsx::write_atomic;
use crate::sets::Member;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::PathBuf;

const LONGEST_TAG: usize = 30;
const MOST_TAGS: usize = 12;
const LONGEST_NOTE: usize = 2000;

/// Belongs to a name, so it is the same in every project.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Label {
    #[serde(default)]
    pub favourite: bool,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub note: String,
}

impl Label {
    pub fn is_empty(&self) -> bool {
        !self.favourite && self.tags.is_empty() && self.note.is_empty()
    }

    /// As it is kept: in lower case, in order and each tag once.
    fn tidy(self) -> Result<Self, EngineError> {
        let bad = |reason: String| Err(EngineError::BadLabel(reason));
        let tags = self.tags.iter().map(|tag| tag.trim().to_lowercase());
        let mut tags: Vec<String> = tags.filter(|tag| !tag.is_empty()).collect();
        tags.sort();
        tags.dedup();
        if tags.len() > MOST_TAGS {
            return bad(format!("no more than {MOST_TAGS} tags for one thing"));
        }
        let wrong = |tag: &&String| {
            tag.chars().count() > LONGEST_TAG || tag.contains(|c: char| c == ',' || c.is_control())
        };
        if let Some(tag) = tags.iter().find(wrong) {
            return bad(format!(
                "`{}` is not a tag; use up to {LONGEST_TAG} characters without a comma",
                tag.escape_debug()
            ));
        }
        let note = self.note.trim().to_string();
        if note.chars().count() > LONGEST_NOTE {
            return bad(format!("a note has up to {LONGEST_NOTE} characters"));
        }
        Ok(Self {
            favourite: self.favourite,
            tags,
            note,
        })
    }
}

pub type Labels = BTreeMap<Member, Label>;

#[derive(Serialize, Deserialize)]
struct Labelled {
    #[serde(flatten)]
    member: Member,
    #[serde(flatten)]
    label: Label,
}

#[derive(Serialize, Deserialize)]
struct Kept {
    version: u32,
    labels: Vec<Labelled>,
}

impl Engine {
    fn labels_path(&self) -> PathBuf {
        self.home.join("labels.json")
    }

    pub fn labels(&self) -> Result<Labels, EngineError> {
        let path = self.labels_path();
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Labels::new()),
            Err(error) => return Err(error).at("read", &path),
        };
        let bad = |reason: String| EngineError::Settings {
            path: path.clone(),
            reason,
        };
        let kept: Kept = serde_json::from_slice(&bytes).map_err(|error| bad(error.to_string()))?;
        if kept.version != 1 {
            return Err(bad("it is from a newer version of Prowess".into()));
        }
        let labels = kept.labels.into_iter();
        Ok(labels.map(|one| (one.member, one.label)).collect())
    }

    /// Replaces what is said about one thing. An empty label is forgotten.
    pub fn set_label(&self, member: Member, label: Label) -> Result<Label, EngineError> {
        let label = label.tidy()?;
        let _guard = self.user().acquire()?;
        let mut labels = self.labels()?;
        if label.is_empty() {
            labels.remove(&member);
        } else {
            labels.insert(member, label.clone());
        }
        let labels = labels.into_iter();
        let labels = labels.map(|(member, label)| Labelled { member, label });
        let kept = Kept {
            version: 1,
            labels: labels.collect(),
        };
        let path = self.labels_path();
        let text = serde_json::to_vec_pretty(&kept);
        let text = text.map_err(std::io::Error::from).at("write", &path)?;
        write_atomic(&path, &text)?;
        Ok(label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use prowess_agents::Environment;

    #[test]
    fn a_label_is_tidied_kept_and_forgotten() {
        let dir = tempfile::tempdir().unwrap();
        let engine = Engine::new(dir.path().join("state"), Environment::default());
        let plugin = |agent: &str| Member::Plugin {
            name: "a".into(),
            agent: agent.into(),
        };
        let label = |tags: &[&str], note: &str| Label {
            favourite: false,
            tags: tags.iter().map(ToString::to_string).collect(),
            note: note.into(),
        };
        let kept = engine.set_label(plugin("codex"), label(&["Work ", "b", "work", ""], " x "));
        assert_eq!(kept.unwrap(), label(&["b", "work"], "x"));
        let labels = engine.labels().unwrap();
        assert!(labels.contains_key(&plugin("codex")) && !labels.contains_key(&plugin("grok")));

        assert!(
            engine
                .set_label(plugin("codex"), label(&["a,b"], ""))
                .is_err()
        );
        assert_eq!(
            engine.labels().unwrap(),
            labels,
            "a mistake changes nothing"
        );
        engine.set_label(plugin("codex"), Label::default()).unwrap();
        assert!(engine.labels().unwrap().is_empty());

        // What cannot be read is not thrown away.
        std::fs::write(engine.labels_path(), "{").unwrap();
        assert!(
            engine
                .set_label(plugin("codex"), label(&["a"], ""))
                .is_err()
        );
        assert_eq!(std::fs::read(engine.labels_path()).unwrap(), b"{");
    }
}

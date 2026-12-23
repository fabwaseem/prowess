// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Danger signs that the user has read and found harmless. Only what is shown
//! as a warning changes. Policies, and the question before something critical
//! is installed, do not look at this list.

use crate::context::Engine;
use crate::error::{EngineError, IoContext};
use crate::fsx::write_atomic;
use prowess_core::sha256_hex;
use std::collections::BTreeSet;
use std::io::ErrorKind;
use std::path::PathBuf;

/// Marks of what was accepted, made by [`mark`].
pub type Accepted = BTreeSet<String>;

/// Stands for one sign in one place. The parts say what was looked at, and
/// if one of them changes, the sign is a new one.
pub fn mark(parts: &[&str]) -> String {
    let text = serde_json::to_vec(parts).expect("text can always be written");
    sha256_hex(&text)
}

impl Engine {
    fn accepted_path(&self) -> PathBuf {
        self.home.join("accepted.json")
    }

    pub fn accepted(&self) -> Result<Accepted, EngineError> {
        let path = self.accepted_path();
        match std::fs::read(&path) {
            Ok(text) => serde_json::from_slice(&text)
                .map_err(std::io::Error::from)
                .at("understand", &path),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Accepted::new()),
            Err(error) => Err(error).at("read", &path),
        }
    }

    /// Notes that these signs are harmless, or that they are not after all.
    pub fn accept(&self, marks: &[String], harmless: bool) -> Result<(), EngineError> {
        let mut accepted = self.accepted()?;
        for mark in marks {
            if harmless {
                accepted.insert(mark.clone());
            } else {
                accepted.remove(mark);
            }
        }
        std::fs::create_dir_all(&self.home).at("create", &self.home)?;
        let text = serde_json::to_vec_pretty(&accepted).expect("text can always be written");
        write_atomic(&self.accepted_path(), &text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use prowess_agents::Environment;

    #[test]
    fn a_mark_is_kept_until_it_is_taken_back() {
        let dir = tempfile::tempdir().unwrap();
        let engine = Engine::new(dir.path().join("state"), Environment::default());
        let (a, b) = (mark(&["x", "yz"]), mark(&["xy", "z"]));
        assert_ne!(a, b);
        engine.accept(&[a.clone(), b.clone()], true).unwrap();
        engine.accept(std::slice::from_ref(&a), false).unwrap();
        assert_eq!(engine.accepted().unwrap(), Accepted::from([b]));

        // What cannot be read must not look as if nothing had been accepted.
        std::fs::write(engine.accepted_path(), "{").unwrap();
        assert!(engine.accept(&[a], true).is_err());
    }
}

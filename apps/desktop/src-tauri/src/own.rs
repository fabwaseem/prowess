// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Skills from this computer, and those that agents ask for.

use crate::desk::{Answer, Desk, display, offers, remote, say};
use crate::view::Offer;
use prowess_core::is_valid_name;
use prowess_engine::{EngineError, create_skill};
use prowess_source::{Origin, Requested, SourceSpec};
use std::path::{Path, PathBuf};

/// Checked before anyone has to choose a folder.
pub fn check_name(name: &str) -> Answer<()> {
    if is_valid_name(name) {
        Ok(())
    } else {
        Err(say(EngineError::BadName(name.into())))
    }
}

fn local(folder: &Path) -> SourceSpec {
    SourceSpec {
        origin: Origin::Local(folder.into()),
        skill: None,
        requested: Requested::Default,
    }
}

impl Desk {
    /// A source as the window names it: an address, or a folder the user has
    /// chosen before.
    pub(crate) fn spec(&self, source: &str) -> Answer<SourceSpec> {
        if !self.state().folders.contains(source) {
            return remote(source);
        }
        let origin = Origin::from_id(source, Path::new("")).map_err(say)?;
        Ok(SourceSpec {
            origin,
            skill: None,
            requested: Requested::Default,
        })
    }

    /// The skills in a folder or archive that the user has chosen.
    pub fn look_in(&self, folder: &Path) -> Answer<Vec<Offer>> {
        // As the lockfile will write it.
        let real = std::fs::canonicalize(folder)
            .map_err(|error| format!("could not open {}: {error}", display(folder)))?;
        let spec = local(Path::new(&display(&real)));
        let id = spec.origin.id();
        let fetched = self.engine.fetch(&spec, Path::new("")).map_err(say)?;
        let found = offers(&id, &fetched.offered());
        if found.is_empty() {
            return Err(say(EngineError::NoSkills(display(&real))));
        }
        self.state().folders.insert(id);
        Ok(found)
    }

    /// Returns the new folder and the skill in it, ready to be installed.
    pub fn create(
        &self,
        parent: &Path,
        name: &str,
        description: &str,
    ) -> Answer<(PathBuf, Vec<Offer>)> {
        let folder = create_skill(parent, name, description).map_err(say)?;
        let offers = self.look_in(&folder)?;
        Ok((folder, offers))
    }

    /// Goes to the place an agent made a suggestion for and says what it is.
    pub fn review(&self, id: &str) -> Answer<Offer> {
        let suggestion = self.engine.suggestion(id).map_err(say)?;
        if self.state().project != suggestion.project {
            self.open(suggestion.project.clone())?;
        }
        Ok(suggestion.into())
    }

    pub fn dismiss(&self, id: &str) -> Answer<()> {
        self.engine.dismiss(id).map_err(say)
    }
}

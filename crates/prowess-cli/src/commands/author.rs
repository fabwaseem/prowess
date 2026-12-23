// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Commands for people who write skills.

use super::App;
use crate::failure::{Failure, Outcome};
use crate::ui::{count, path};
use prowess_engine::create_skill;
use serde_json::json;
use std::path::Path;

impl App<'_> {
    pub fn create(&self, name: &str, description: &str, parent: &Path) -> Result<Outcome, Failure> {
        let folder = create_skill(&self.cwd.join(parent), name, description)?;
        self.ui.say(format!("Created {}.", path(&folder)));
        self.ui.say(format!(
            "Write SKILL.md, then try it with `prowess install \"{}\"`.",
            path(&folder)
        ));
        Outcome::ok(json!({ "name": name, "folder": folder }))
    }

    pub fn pack(&self, folder: &Path, out: &Path) -> Result<Outcome, Failure> {
        let packed = self
            .engine
            .pack(&self.cwd.join(folder), &self.cwd.join(out))?;
        self.ui.say(format!(
            "Packed {} into {}.",
            count(packed.skills.len(), "skill"),
            path(&packed.folder)
        ));
        self.ui.say(
            "Once your website serves that folder, others can run `prowess install web:<your website>`.",
        );
        Outcome::ok(packed)
    }
}

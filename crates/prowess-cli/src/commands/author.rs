// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Commands for people who write skills.

use super::App;
use crate::failure::{Failure, Outcome};
use crate::ui::{clean, count, path};
use prowess_engine::{Recipe, create_skill};
use serde_json::json;
use std::path::{Path, PathBuf};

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

    pub(super) fn make_plugin(
        &self,
        recipe: &Recipe,
        parent: &Path,
        global: bool,
    ) -> Result<Outcome, Failure> {
        let context = self.scope(global)?;
        let parent: PathBuf = self.cwd.join(parent).components().collect();
        let made = self.engine.make_plugin(&context, recipe, &parent)?;
        self.ui.say(format!(
            "Made {} with {} and {}.",
            path(&made.folder),
            count(made.skills.len(), "skill"),
            count(made.servers.len(), "MCP server")
        ));
        if !made.needs.is_empty() {
            let needs: Vec<&str> = made.needs.iter().map(String::as_str).collect();
            self.ui.say(format!(
                "Whoever installs it has to set {}. Say so in its description.",
                clean(&needs.join(", "))
            ));
        }
        for note in &made.notes {
            self.ui.warn(clean(note));
        }
        self.ui.say(format!(
            "Put the folder into a repository of its own. Others then run `claude plugin marketplace add <owner>/<repository>` and `claude plugin install {name}@{name}`.",
            name = recipe.name
        ));
        Outcome::ok(made)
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

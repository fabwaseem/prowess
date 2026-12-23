// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! What is new in an update, in the words of whoever made the changes.

use crate::context::Engine;
use crate::plan::{Action, PlanItem};
use prowess_source::Origin;
use std::path::Path;

/// As many changes as anyone reads.
const MOST: usize = 12;

impl Engine {
    /// The titles of the changes to this skill between the two versions, the
    /// newest first. Asks its source. Empty where nobody can tell.
    pub fn news(&self, item: &PlanItem) -> Vec<String> {
        let (Action::Update, Some(old), Some(new)) = (item.action, &item.before, &item.after)
        else {
            return Vec::new();
        };
        let (Some(from), Some(to)) = (&old.revision, &new.revision) else {
            return Vec::new();
        };
        if old.source != new.source || old.path != new.path {
            return Vec::new();
        }
        match Origin::from_id(&new.source, Path::new("")) {
            Ok(Origin::Git { url, .. }) => {
                let titles = self.git.titles(&url, from, to, &new.path, MOST);
                titles.unwrap_or_default()
            }
            _ => Vec::new(),
        }
    }
}

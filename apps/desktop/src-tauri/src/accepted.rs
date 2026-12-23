// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Danger signs, and which of them the user has marked as safe.

use crate::desk::{Answer, Desk, say};
use crate::view::FindingView;
use prowess_audit::audit;
use prowess_core::{FileSet, sha256_hex};
use prowess_engine::{Accepted, ServerCopy, mark};

impl FindingView {
    pub(crate) fn marked(mut self, id: String, accepted: &Accepted) -> Self {
        self.accepted = accepted.contains(&id);
        self.id = Some(id);
        self
    }
}

/// Checks an installed skill. A mark holds as long as the file with the sign
/// stays the same, so an update cannot hide behind it.
pub(crate) fn skill_findings(name: &str, files: &FileSet, accepted: &Accepted) -> Vec<FindingView> {
    let findings = audit(files);
    let view = |finding: &prowess_audit::Finding| {
        let file = files.get(&finding.file).map(|file| sha256_hex(&file.bytes));
        let id = mark(&[
            "skill",
            name,
            finding.rule,
            &finding.file,
            &finding.evidence,
            &file.unwrap_or_default(),
        ]);
        FindingView::from(finding).marked(id, accepted)
    };
    findings.iter().map(view).collect()
}

/// A mark holds as long as the server is started or reached in the same way.
pub(crate) fn server_findings(copy: &ServerCopy, accepted: &Accepted) -> Vec<FindingView> {
    let link = copy.entry.link.as_ref();
    // Keys are covered in it, so a new key does not make a new sign.
    let link = link.map_or_else(ToString::to_string, |link| {
        serde_json::to_string(link).unwrap_or_default()
    });
    let view = |finding: &prowess_servers::Finding| {
        let id = mark(&["server", &copy.entry.name, finding.rule, &link]);
        FindingView::from(finding).marked(id, accepted)
    };
    copy.findings.iter().map(view).collect()
}

impl Desk {
    pub(crate) fn accepted(&self) -> Answer<Accepted> {
        self.engine.accepted().map_err(say)
    }

    /// Marks signs as safe, or takes that back.
    pub fn mark_safe(&self, ids: &[String], safe: bool) -> Answer<()> {
        let _changing = self.no_changes();
        self.engine.accept(ids, safe).map_err(say)
    }
}

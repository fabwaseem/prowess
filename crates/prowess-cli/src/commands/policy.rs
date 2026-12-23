// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Checks what is installed against the policies.

use super::App;
use crate::failure::{Failure, Outcome, exit};
use crate::ui::{RED, YELLOW, clean, count, paint, path};
use prowess_audit::audit;
use prowess_core::{FileSet, Limits};
use prowess_engine::{ScopeContext, Violation};
use serde_json::json;
use std::collections::BTreeSet;

impl App<'_> {
    pub fn policy(&self, context: &ScopeContext) -> Result<Outcome, Failure> {
        let policies = context.policies()?;
        if policies.is_empty() {
            self.ui.say("No policy applies here.");
        }
        let lock = context.lockfile()?;
        let mut violations = Vec::new();
        let mut unread = Vec::new();
        for entry in lock.skills.values() {
            // What is on disk counts, not what was installed once.
            let mut findings = Vec::new();
            for target in &entry.targets {
                let dir = context.skills_dir(target)?.join(&entry.name);
                match FileSet::from_dir(&dir, &Limits::default()) {
                    Ok(files) => {
                        for finding in audit(&files) {
                            if !findings.contains(&finding) {
                                findings.push(finding);
                            }
                        }
                    }
                    Err(error) => unread.push(format!("{}: {error}", path(&dir))),
                }
            }
            violations.extend(policies.check(entry, &findings));
        }
        violations.extend(self.engine.server_violations(context)?);
        for problem in &unread {
            self.ui.warn(problem);
        }
        self.show_violations(&violations);
        let blocked = violations.iter().any(|violation| violation.enforced);
        if !policies.is_empty() && violations.is_empty() && unread.is_empty() {
            let skills = count(lock.skills.len(), "skill");
            let list = self.engine.servers(context).servers;
            let names: BTreeSet<_> = list.iter().map(|copy| &copy.entry.name).collect();
            let servers = count(names.len(), "MCP server");
            self.ui
                .say(format!("{skills} and {servers} checked, all allowed."));
        }
        let exit = match (unread.is_empty(), blocked) {
            (false, _) => exit::FAILED,
            (true, true) => exit::BLOCKED,
            (true, false) => 0,
        };
        Outcome::with(json!({ "violations": violations, "unread": unread }), exit)
    }

    pub fn show_violations(&self, violations: &[Violation]) {
        for violation in violations {
            let mark = if violation.enforced {
                paint(RED, "not allowed:")
            } else {
                paint(YELLOW, "policy warning:")
            };
            self.ui
                .say(format!("{mark} {}", clean(&violation.to_string())));
        }
    }
}

// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! What helps to understand a bug, without anything private: no names of
//! skills, servers or plugins, no folders, addresses or accounts.

use crate::{CheckLevel, Engine, ScopeContext};
use prowess_agents::Scope;
use std::collections::BTreeMap;
use std::env::consts::{ARCH, OS};
use std::fmt::Write;

impl Engine {
    /// `program` says which one is used, with its version.
    pub fn report(&self, contexts: &[ScopeContext], program: &str) -> String {
        let git = self.git.version();
        let git = git.unwrap_or_else(|_| "git was not found".into());
        let agents: Vec<_> = self.detected_agents().iter().map(|a| a.id).collect();
        let agents = if agents.is_empty() {
            "none".into()
        } else {
            agents.join(", ")
        };
        let mut text = format!("{program}\n{OS} {ARCH}, {git}\nAgents: {agents}\n");
        // In a project, those of the account are there as well.
        let mut plugins = 0;
        for context in contexts {
            let place = match context.scope {
                Scope::User => "Account",
                Scope::Project => "Project",
            };
            // One that cannot be read shows up below as a failed check.
            let managed = context.lockfile().map_or(0, |lock| lock.skills.len());
            let servers = self.servers(context).servers.len();
            plugins = plugins.max(self.plugins(context).plugins.len());
            // Writing to a string cannot fail.
            let _ = writeln!(
                text,
                "{place}: {managed} managed skills, {servers} server entries"
            );
        }
        let _ = writeln!(text, "Plugins: {plugins}");
        let mut found: BTreeMap<_, usize> = BTreeMap::new();
        for check in self.doctor(contexts) {
            if matches!(check.level, CheckLevel::Warning | CheckLevel::Error) {
                *found.entry(check.code).or_default() += 1;
            }
        }
        let found: Vec<_> = found
            .iter()
            .map(|(code, times)| format!("{code} ({times})"))
            .collect();
        let found = if found.is_empty() {
            "nothing".into()
        } else {
            found.join(", ")
        };
        let _ = writeln!(text, "Doctor found: {found}");
        text
    }
}

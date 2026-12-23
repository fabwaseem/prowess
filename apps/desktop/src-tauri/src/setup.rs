// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Moving everything to another computer, in the window.

use crate::desk::{Answer, Desk, display, remote, say};
use crate::look::visible;
use prowess_audit::Severity;
use prowess_engine::{SavedSetup, SetupPlan};
use prowess_source::{Origin, Requested, SourceSpec};
use serde::Serialize;
use std::path::{Path, PathBuf};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SetupSaved {
    pub path: String,
    pub skills: u32,
    pub servers: u32,
    pub plugins: u32,
    pub sets: u32,
    pub instructions: Vec<String>,
    /// Skills whose files are in it, because they exist only here.
    pub own: Vec<String>,
    /// The server, and the variable that needs its key again.
    pub keys: Vec<(String, String)>,
    /// What is not in it, and why.
    pub left: Vec<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SetupServer {
    pub name: String,
    /// The command it runs, or its address.
    pub shown: String,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SetupPlanView {
    pub id: u32,
    pub skills: Vec<String>,
    pub servers: Vec<SetupServer>,
    pub plugins: Vec<String>,
    pub instructions: Vec<String>,
    pub sets: Vec<String>,
    /// What stays turned off, as it was.
    pub off: Vec<String>,
    /// How much is here already.
    pub here: u32,
    /// Agents that only the other computer had.
    pub absent: Vec<String>,
    /// Variables that need a key.
    pub unset: Vec<String>,
    pub left: Vec<String>,
    /// What has critical danger signs, and which.
    pub critical: Vec<String>,
}

impl From<SavedSetup> for SetupSaved {
    fn from(saved: SavedSetup) -> Self {
        let keys = saved.keys.into_iter();
        Self {
            path: display(&saved.path),
            skills: saved.skills as u32,
            servers: saved.servers as u32,
            plugins: saved.plugins as u32,
            sets: saved.sets as u32,
            instructions: saved.instructions,
            own: saved.own,
            keys: keys.map(|key| (key.server, key.variable)).collect(),
            left: saved.left.iter().map(|line| visible(line)).collect(),
        }
    }
}

fn critical(plan: &SetupPlan) -> Vec<String> {
    let mut found = Vec::new();
    let mut add = |name: &str, severity: Severity, title: &str| {
        let line = format!("{name}: {title}");
        if severity == Severity::Critical && !found.contains(&line) {
            found.push(line);
        }
    };
    for item in &plan.skills.items {
        for finding in &item.findings {
            add(&item.name, finding.severity, finding.title);
        }
    }
    for server in &plan.servers {
        for finding in &server.findings {
            add(&server.name, finding.severity, finding.title);
        }
    }
    for plugin in &plan.plugins {
        for sign in &plugin.signs {
            add(&plugin.name, sign.severity, &sign.title);
        }
    }
    found
}

fn view(id: u32, plan: &SetupPlan) -> SetupPlanView {
    let absent = plan.absent.iter();
    let absent = absent.map(|id| prowess_agents::find(id).map_or(*id, |agent| agent.name));
    let items = plan.skills.items.iter();
    let servers = plan.servers.iter().map(|server| SetupServer {
        name: server.name.clone(),
        shown: server
            .link
            .as_ref()
            .map(|link| visible(&link.shown()))
            .unwrap_or_default(),
    });
    SetupPlanView {
        id,
        skills: items.map(|item| item.name.clone()).collect(),
        servers: servers.collect(),
        plugins: plan.plugins.iter().map(|one| one.name.clone()).collect(),
        instructions: plan.instructions.clone(),
        sets: plan.sets.iter().map(|name| visible(name)).collect(),
        off: plan.off.clone(),
        here: plan.here as u32,
        absent: absent.map(String::from).collect(),
        unset: plan.unset().into_iter().map(String::from).collect(),
        left: plan.left.iter().map(|line| visible(line)).collect(),
        critical: critical(plan),
    }
}

/// Without the ending it would be a folder. Not every system adds it.
pub fn with_ending(file: PathBuf) -> PathBuf {
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    let lower = name.to_lowercase();
    if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
        return file;
    }
    let short = if lower.ends_with(".gz") {
        &name[..name.len() - 3]
    } else {
        &name
    };
    file.with_file_name(format!("{short}.tar.gz"))
}

impl Desk {
    pub fn save_setup(&self, to: &Path) -> Answer<SetupSaved> {
        self.engine.save_setup(to).map(Into::into).map_err(say)
    }

    pub fn share_set(&self, name: &str, to: &Path) -> Answer<SetupSaved> {
        self.engine.share_set(name, to).map(Into::into).map_err(say)
    }

    /// From a file or folder that was chosen in a system dialog.
    pub fn plan_setup_from(&self, path: &Path) -> Answer<SetupPlanView> {
        self.plan_setup(&SourceSpec {
            origin: Origin::Local(path.into()),
            skill: None,
            requested: Requested::Default,
        })
    }

    pub fn plan_setup_at(&self, address: &str) -> Answer<SetupPlanView> {
        self.plan_setup(&remote(address)?)
    }

    fn plan_setup(&self, spec: &SourceSpec) -> Answer<SetupPlanView> {
        self.stoppable(|| {
            self.engine.recover(&self.engine.user()).map_err(say)?;
            let plan = self.engine.plan_setup(spec, Path::new("")).map_err(say)?;
            let mut state = self.state();
            state.last_id += 1;
            let view = view(state.last_id, &plan);
            state.pending_setup = Some((view.id, plan));
            Ok(view)
        })
    }

    pub fn load_setup(&self, id: u32, allow_critical: bool) -> Answer<()> {
        let pending = self
            .state()
            .pending_setup
            .take_if(|(pending, _)| *pending == id);
        let (_, plan) = pending.ok_or("this plan is no longer current; make a new one")?;
        let _changing = self.no_changes();
        let failed = self.engine.apply_setup(plan, allow_critical);
        let failed = failed.map_err(say)?;
        if failed.is_empty() {
            return Ok(());
        }
        Err(format!("Not everything worked. {}", failed.join(" ")))
    }
}

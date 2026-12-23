// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Moving everything to another computer.

use super::App;
use crate::args::{ApprovalArgs, SetupCommand};
use crate::failure::{Failure, Outcome, exit};
use crate::ui::{BOLD, DIM, GREEN, clean, paint, path};
use prowess_agents::find;
use prowess_engine::{EngineError, SavedSetup, SetupPlan};
use prowess_source::{Origin, Requested, SourceSpec};
use serde_json::{Value, json};
use std::path::Path;

impl App<'_> {
    pub fn setup(&self, command: SetupCommand) -> Result<Outcome, Failure> {
        match command {
            SetupCommand::Save { path } => self.save_setup(&self.cwd.join(path)),
            SetupCommand::Load {
                from,
                approval,
                allow_critical,
            } => self.load_setup(&from, &approval, allow_critical),
        }
    }

    fn save_setup(&self, to: &Path) -> Result<Outcome, Failure> {
        let saved = self.engine.save_setup(to)?;
        self.say_setup(saved)
    }

    pub(super) fn say_setup(&self, saved: SavedSetup) -> Result<Outcome, Failure> {
        self.ui.say(format!(
            "{} {} skills, {} MCP servers, {} plugins, {} sets and {} files with instructions in {}",
            paint(GREEN, "Saved"),
            saved.skills,
            saved.servers,
            saved.plugins,
            saved.sets,
            saved.instructions.len(),
            paint(BOLD, path(&saved.path))
        ));
        if !saved.own.is_empty() {
            self.ui.say(format!(
                "With all files, because they are only here: {}",
                clean(&saved.own.join(", "))
            ));
        }
        for key in &saved.keys {
            self.ui.say(format!(
                "{} needs a key again there. Set {} to it",
                clean(&key.server),
                paint(BOLD, clean(&key.variable))
            ));
        }
        for left in &saved.left {
            self.ui.warn(format!("not in it: {}", clean(left)));
        }
        self.ui.say(paint(
            DIM,
            "No keys of servers are in it. Your own skills and instructions are, as they are: look through them before you share it.",
        ));
        self.ui.say(format!(
            "On the other computer: {}",
            paint(BOLD, "prowess setup load <folder, file or repository>")
        ));
        Outcome::ok(saved)
    }

    fn load_setup(
        &self,
        from: &str,
        approval: &ApprovalArgs,
        allow_critical: bool,
    ) -> Result<Outcome, Failure> {
        // A name that is here is meant, before a repository of that name.
        let spec = if self.cwd.join(from).exists() {
            SourceSpec {
                origin: Origin::Local(from.into()),
                skill: None,
                requested: Requested::Default,
            }
        } else {
            SourceSpec::parse(from).map_err(EngineError::from)?
        };
        self.scope(true)?;
        self.ui.progress("Working out what is not here yet…");
        let plan = self.engine.plan_setup(&spec, &self.cwd)?;
        self.show_setup(&plan);
        let mut data = document(&plan);
        if plan.is_empty() {
            self.ui.say("Nothing to do.");
            return Outcome::ok(data);
        }
        let critical = if allow_critical {
            Vec::new()
        } else {
            plan.critical()
        };
        if approval.dry_run {
            self.ui.say("Dry run: nothing was changed.");
            let code = if critical.is_empty() {
                0
            } else {
                exit::BLOCKED
            };
            return Outcome::with(data, code);
        }
        if !critical.is_empty() {
            return Err(EngineError::Blocked(critical).into());
        }
        self.ui.confirm("Go ahead?", approval.yes)?;
        let failed = self.engine.apply_setup(plan, allow_critical)?;
        for reason in &failed {
            self.ui.warn(clean(reason));
        }
        data["applied"] = json!(true);
        data["failed"] = json!(failed);
        if failed.is_empty() {
            self.ui.say(format!(
                "{} {}",
                paint(GREEN, "Done."),
                paint(DIM, "Agents notice it at their next start.")
            ));
        }
        Outcome::with(data, u8::from(!failed.is_empty()))
    }

    fn show_setup(&self, plan: &SetupPlan) {
        if !plan.skills.is_empty() {
            self.show(&self.engine.user(), &plan.skills);
        }
        for server in &plan.servers {
            self.show_server_plan(server);
        }
        for plugin in &plan.plugins {
            self.show_plugin_plan(plugin);
        }
        for name in &plan.instructions {
            self.ui.say(format!("write {}", paint(BOLD, clean(name))));
        }
        for name in &plan.sets {
            self.ui
                .say(format!("add the set {}", paint(BOLD, clean(name))));
        }
        if !plan.off.is_empty() {
            let names = clean(&plan.off.join(", "));
            self.ui.say(format!("Stays turned off, as it was: {names}"));
        }
        if plan.here > 0 {
            let line = format!("{} more are here already", plan.here);
            self.ui.say(paint(DIM, line));
        }
        for left in &plan.left {
            self.ui.warn(format!("left out: {}", clean(left)));
        }
        if !plan.absent.is_empty() {
            let name = |id: &&'static str| find(id).map_or(*id, |agent| agent.name);
            let names: Vec<_> = plan.absent.iter().map(name).collect();
            let names = names.join(", ");
            self.ui.warn(format!(
                "not on this computer: {names}. Load it again once you have them"
            ));
        }
    }
}

fn document(plan: &SetupPlan) -> Value {
    let plugins = plan.plugins.iter();
    let plugins: Vec<_> = plugins
        .map(|plugin| json!({ "agent": plugin.agent, "id": plugin.id }))
        .collect();
    json!({
        "skills": plan.skills.items,
        "servers": plan.servers,
        "plugins": plugins,
        "instructions": plan.instructions,
        "sets": plan.sets,
        "off": plan.off,
        "here": plan.here,
        "absent": plan.absent,
        "unset": plan.unset(),
        "left_out": plan.left,
        "applied": false,
        "failed": [],
    })
}

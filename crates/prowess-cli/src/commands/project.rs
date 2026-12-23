// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Commands about a whole project: its manifest, who needs what, and
//! repositories with several projects in them.

use super::App;
use super::change::Also;
use crate::args::{ApprovalArgs, InstallArgs};
use crate::failure::{Failure, Outcome};
use crate::ui::{BOLD, DIM, clean, count, paint, path};
use prowess_engine::{
    EngineError, Lockfile, Plan, ScopeContext, WantedPlugins, WantedServers, find_projects,
};
use serde_json::{Value, json};

impl App<'_> {
    pub fn init(&self, agents: &[String], import: bool) -> Result<Outcome, Failure> {
        // Not the closest project: a subfolder may become one of its own.
        let context = self.engine.project(&self.cwd)?;
        let agents = if agents.is_empty() {
            Vec::new()
        } else {
            self.choose_agents(agents, &context)?
        };
        if import {
            self.ui.progress("Looking up what the files ask for…");
            let (file, found) = self.engine.import_manifest(&context, &agents)?;
            for problem in &found.left_out {
                self.ui.warn(format!("left out {}", clean(problem)));
            }
            self.ui.say(format!(
                "Wrote {} with {} and {} from {}. `prowess install` shows what it would do, then installs it.",
                path(&file),
                count(found.skills.len(), "skill"),
                count(found.servers.len(), "MCP server"),
                found.files.join(" and ")
            ));
            return Outcome::ok(json!({
                "manifest": file,
                "read": found.files,
                "skills": found.skills,
                "servers": found.servers.keys().collect::<Vec<_>>(),
                "left_out": found.left_out,
            }));
        }
        let (file, left_out) = self.engine.init_manifest(&context, &agents)?;
        if !left_out.is_empty() {
            self.ui.warn(format!(
                "not listed, because the file is shared and they hold a key or are not understood: {}",
                clean(&left_out.join(", "))
            ));
        }
        self.ui.say(format!("Wrote {}.", path(&file)));
        Outcome::ok(json!({ "manifest": file, "left_out": left_out }))
    }

    /// Installs what the manifest asks for, or else what the lockfile lists.
    pub fn install_project(
        &self,
        context: &ScopeContext,
        args: &InstallArgs,
    ) -> Result<Outcome, Failure> {
        let plan = self.project_plan(context, args)?;
        // The file describes a server completely, so this is also what
        // `--frozen` means.
        let servers = match context.manifest()? {
            Some(manifest) => {
                let prune = args.prune && !args.frozen;
                self.engine.plan_wanted_servers(context, &manifest, prune)?
            }
            None => WantedServers::default(),
        };
        for problem in &servers.left_out {
            self.ui
                .warn(format!("left out the MCP server {}", clean(problem)));
        }
        let plugins = match context.manifest()? {
            Some(manifest) if !manifest.plugins.is_empty() => {
                self.ui.progress("Looking for the plugins in prowess.toml…");
                self.engine.plan_wanted_plugins(context, &manifest)
            }
            _ => WantedPlugins::default(),
        };
        for problem in &plugins.left_out {
            self.ui
                .warn(format!("left out the plugin {}", clean(problem)));
        }
        let approved = args.change.yes || args.frozen;
        let also = Also::Install(&servers.plans);
        let mut done = self.carry_out_with(
            context,
            plan,
            also,
            &args.change,
            approved,
            args.allow_critical,
        )?;
        if plugins.plans.is_empty() {
            return Ok(done);
        }
        // Apart from the rest, because no rollback takes these back.
        let approval = ApprovalArgs {
            yes: approved,
            dry_run: args.change.dry_run,
        };
        let plans = &plugins.plans;
        let more = self.carry_out_plugins(context, plans, &approval, args.allow_critical)?;
        done.data["plugins"] = more.data;
        done.exit = done.exit.max(more.exit);
        Ok(done)
    }

    fn project_plan(&self, context: &ScopeContext, args: &InstallArgs) -> Result<Plan, Failure> {
        if args.frozen && !context.lock_path.exists() {
            return Err(Failure::new(
                "lockfile",
                "there is no prowess.lock to install from",
            ));
        }
        let force = args.change.force;
        let Some(manifest) = context.manifest()? else {
            if args.prune {
                return Err(Failure::usage("--prune needs a prowess.toml")
                    .hint("`prowess init` writes one"));
            }
            self.ui.progress("Fetching the skills in the lockfile…");
            return Ok(self.engine.plan_restore(context, force)?);
        };
        let drift = manifest.drift(&context.lockfile()?, context);
        if args.frozen {
            if !drift.changed.is_empty() {
                return Err(EngineError::OutOfDate(drift.changed).into());
            }
            self.ui.progress("Fetching the skills in the lockfile…");
            return Ok(self.engine.plan_restore(context, force)?);
        }
        if !drift.extra.is_empty() && !args.prune {
            self.ui.warn(format!(
                "not in prowess.toml: {}; --prune removes what is not listed",
                clean(&drift.extra.join(", "))
            ));
        }
        self.ui.progress("Fetching the skills in prowess.toml…");
        Ok(self
            .engine
            .plan_sync(context, &manifest, args.prune, force)?)
    }

    /// Runs `action` in every project at or below the current folder. One that
    /// fails does not stop the others.
    pub fn in_projects(
        &self,
        action: impl Fn(&ScopeContext) -> Result<Outcome, Failure>,
    ) -> Result<Outcome, Failure> {
        let found = find_projects(&self.cwd, &self.engine.environment().home)?;
        if found.is_empty() {
            return Err(Failure::new(
                "not-found",
                "there is no prowess.toml or prowess.lock at or below this folder",
            ));
        }
        let mut exit = 0;
        let mut projects = Vec::new();
        for root in found {
            self.ui.say(paint(BOLD, path(&root)));
            let result = self.project_at(&root).and_then(|context| action(&context));
            projects.push(match result {
                Ok(outcome) => {
                    exit = exit.max(outcome.exit);
                    json!({ "project": root, "ok": true, "data": outcome.data })
                }
                Err(failure) => {
                    self.ui
                        .warn(format!("{}: {}", path(&root), failure.message));
                    exit = exit.max(failure.exit);
                    json!({ "project": root, "ok": false, "error": failure.message })
                }
            });
        }
        Outcome::with(json!({ "projects": projects }), exit)
    }

    pub fn tree(&self, global: bool) -> Result<Outcome, Failure> {
        let context = self.scope(global)?;
        let lock = context.lockfile()?;
        let mut tree = Vec::new();
        for entry in lock.skills.values().filter(|entry| !entry.dependency) {
            tree.push(self.branch(&lock, &entry.name, None, &mut Vec::new()));
        }
        if tree.is_empty() {
            self.ui.say("No skills are installed here.");
        }
        Outcome::ok(json!({ "tree": tree }))
    }

    /// Prints a skill and what it needs, and returns the same as JSON.
    fn branch(
        &self,
        lock: &Lockfile,
        name: &str,
        wanted: Option<&str>,
        above: &mut Vec<String>,
    ) -> Value {
        let entry = lock.skills.get(name);
        let version = entry.and_then(|entry| {
            let revision = entry.revision.as_ref().map(|text| text[..7].to_string());
            entry.version.clone().or(revision)
        });
        // Skills may need each other; each is shown once on the way down.
        let repeated = above.iter().any(|other| other == name);
        let mut line = format!("{}{}", "  ".repeat(above.len()), clean(name));
        if let Some(version) = &version {
            line += &format!(" {}", clean(version));
        }
        let mut notes: Vec<String> = wanted
            .map(|text| format!("wants {text}"))
            .into_iter()
            .collect();
        if entry.is_none() {
            notes.push("not installed".into());
        }
        if repeated {
            notes.push("shown above".into());
        }
        if !notes.is_empty() {
            line += &format!(" {}", paint(DIM, format!("({})", clean(&notes.join(", ")))));
        }
        self.ui.data(line);
        let mut needs = Vec::new();
        if let Some(entry) = entry.filter(|_| !repeated) {
            above.push(name.into());
            for need in &entry.requires {
                needs.push(self.branch(lock, &need.name, need.requested.as_deref(), above));
            }
            above.pop();
        }
        json!({
            "name": name, "version": version, "wanted": wanted,
            "installed": entry.is_some(), "repeated": repeated, "requires": needs,
        })
    }

    pub fn why(&self, name: &str, global: bool) -> Result<Outcome, Failure> {
        let context = self.scope(global)?;
        let lock = context.lockfile()?;
        let Some(entry) = lock.skills.get(name) else {
            return Err(EngineError::NotInstalled(name.into()).into());
        };
        if !entry.dependency {
            self.ui.data(format!("You installed {}.", clean(name)));
        }
        let reasons = lock.reasons(name);
        for reason in &reasons {
            let wanted = reason.requested.as_deref();
            let wanted = wanted.map(|text| format!(" ({text})")).unwrap_or_default();
            let line = format!("{} → {name}{wanted}", reason.path.join(" → "));
            self.ui.data(clean(&line));
        }
        Outcome::ok(json!({ "name": name, "direct": !entry.dependency, "needed_by": reasons }))
    }
}

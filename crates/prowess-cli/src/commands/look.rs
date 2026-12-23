// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Commands that only show things: list, info, inspect, history, agents.

use super::App;
use super::change::finding_line;
use crate::args::AgentCommand;
use crate::failure::{Failure, Outcome};
use crate::ui::{BOLD, DIM, GREEN, YELLOW, clean, count, paint, path};
use prowess_agents::{Evidence, OwnAgent, detect};
use prowess_audit::audit;
use prowess_core::{SKILL_FILE, Skill, quality, validate};
use prowess_engine::{EngineError, Fetched, Selection};
use prowess_source::{Candidate, SourceSpec};
use serde_json::json;
use std::collections::BTreeSet;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

impl App<'_> {
    pub fn list(&self, global: bool) -> Result<Outcome, Failure> {
        let mut inventories = Vec::new();
        for context in self.scopes(global)? {
            let inventory = context.inventory()?;
            let total = inventory.installed.len() + inventory.unmanaged.len();
            self.ui.say(paint(
                BOLD,
                format!("{} ({})", capital(context.label()), path(&inventory.base)),
            ));
            if total == 0 {
                self.ui.say("  no skills");
            }
            let mut rows = Vec::new();
            for skill in &inventory.installed {
                let mut agents = skill.visible_to.join(", ");
                if !skill.missing.is_empty() {
                    agents = format!("missing from {}", skill.missing.join(", "));
                }
                if !skill.entry.disabled.is_empty() {
                    agents = paint(YELLOW, "disabled");
                }
                let version = skill.entry.version.as_deref().map(clean);
                let revision = skill.entry.revision.as_deref().map(|r| r[..7].to_string());
                rows.push(vec![
                    format!("  {}", skill.entry.name),
                    version.or(revision).unwrap_or_else(|| "local".into()),
                    clean(&skill.entry.source),
                    agents,
                ]);
            }
            for skill in &inventory.unmanaged {
                let kind = if skill.link { "link" } else { "folder" };
                rows.push(vec![
                    format!("  {}", clean(&skill.name)),
                    paint(DIM, "-"),
                    paint(DIM, format!("not managed ({kind})")),
                    paint(DIM, &skill.dir),
                ]);
            }
            self.ui.table(&rows);
            inventories.push(inventory);
        }
        // The other two have lists of their own, but nobody should miss them.
        let here = self.scopes(global)?.swap_remove(0);
        let servers = self.engine.servers(&here).servers;
        let servers: BTreeSet<_> = servers.iter().map(|copy| &copy.entry.name).collect();
        let plugins = self.engine.plugins(&here).plugins;
        for (many, what, command) in [
            (servers.len(), "MCP server", "server"),
            (plugins.len(), "plugin", "plugin"),
        ] {
            if many > 0 {
                let what = count(many, what);
                self.ui
                    .say(format!("Also {what}: see `prowess {command} list`."));
            }
        }
        Outcome::ok(json!({ "scopes": inventories }))
    }

    pub fn info(&self, name: &str, global: bool) -> Result<Outcome, Failure> {
        for context in self.scopes(global)? {
            let (place, files) = match context.installed_files(name) {
                Err(EngineError::NotInstalled(_)) => continue,
                other => other?,
            };
            let inventory = context.inventory()?;
            let managed = inventory
                .installed
                .into_iter()
                .find(|skill| skill.entry.name == name);
            let parsed = files.get(SKILL_FILE).map(|file| Skill::parse(&file.bytes));
            let skill = parsed.and_then(Result::ok);
            let findings = audit(&files);

            let mut rows = Vec::new();
            let mut row = |key: &str, value: Option<String>| {
                if let Some(value) = value {
                    rows.push(vec![paint(DIM, key), clean(&value)]);
                }
            };
            row("scope", Some(context.label().into()));
            row("folder", Some(path(&place)));
            if let Some(skill) = &managed {
                let entry = &skill.entry;
                row("source", Some(entry.source.clone()));
                row(
                    "path",
                    Some(entry.path.clone()).filter(|path| !path.is_empty()),
                );
                row("version", entry.version.clone());
                row("follows", entry.requested.clone());
                row("commit", entry.revision.clone());
                row("installed for", Some(entry.agents.join(", ")));
                row("visible to", Some(skill.visible_to.join(", ")));
                row("copies", Some(entry.targets.join(", ")));
            } else {
                row("managed", Some("no; Prowess did not install it".into()));
            }
            let field = |key: &str| skill.as_ref().and_then(|skill| skill.text_field(key));
            row("licence", field("license"));
            row("requires", field("compatibility"));
            row("allowed tools", field("allowed-tools"));
            row(
                "size",
                Some(format!(
                    "{}, {} KB",
                    count(files.len(), "file"),
                    files.total_bytes().div_ceil(1024)
                )),
            );
            row("audit", Some(count(findings.len(), "finding")));

            self.ui.data(paint(BOLD, clean(name)));
            if let Some(skill) = &skill {
                self.ui.data(clean(&skill.description));
            }
            self.ui.table(&rows);
            return Outcome::ok(json!({
                "name": name,
                "scope": context.scope,
                "path": place,
                "description": skill.as_ref().map(|skill| &skill.description),
                "managed": managed,
                "files": files.iter().map(|(path, file)| json!({ "path": path, "bytes": file.bytes.len() })).collect::<Vec<_>>(),
                "findings": findings,
            }));
        }
        Err(EngineError::NotInstalled(name.into()).into())
    }

    pub fn inspect(&self, source: &str) -> Result<Outcome, Failure> {
        let spec = SourceSpec::parse(source)?;
        self.ui.progress(format!("Fetching {}…", clean(source)));
        let fetched = self.engine.fetch(&spec, &self.cwd)?;
        let offered = fetched.offered();
        if let Some(name) = &spec.skill {
            let chosen = fetched.select(&Selection::Named(vec![name.clone()]))?;
            return self.inspect_one(&fetched, chosen[0]);
        }
        if let [only] = offered.as_slice() {
            return self.inspect_one(&fetched, only);
        }
        if offered.is_empty() {
            return Err(EngineError::NoSkills(fetched.origin.id()).into());
        }
        let mut rows = Vec::new();
        for candidate in &offered {
            rows.push(match &candidate.parsed {
                Ok((name, description)) => vec![clean(name), clean(description)],
                Err(error) => vec![
                    clean(&candidate.path),
                    format!("broken: {}", clean(&error.to_string())),
                ],
            });
        }
        self.ui.say(paint(
            BOLD,
            format!(
                "{}: {}",
                clean(&fetched.origin.id()),
                count(offered.len(), "skill")
            ),
        ));
        self.ui.table(&rows);
        let skills: Vec<_> = offered.iter().map(|c| summary(c)).collect();
        Outcome::ok(
            json!({ "source": fetched.origin.id(), "revision": fetched.revision(), "skills": skills }),
        )
    }

    fn inspect_one(&self, fetched: &Fetched, candidate: &Candidate) -> Result<Outcome, Failure> {
        let files = fetched
            .snapshot
            .load(&candidate.path)
            .map_err(EngineError::from)?;
        let findings = audit(&files);
        let folder = candidate.path.rsplit('/').next();
        let folder = folder.filter(|name| !name.is_empty());
        let issues = validate(&files, folder);
        self.ui.data(paint(
            BOLD,
            clean(candidate.name().unwrap_or(&candidate.path)),
        ));
        match &candidate.parsed {
            Ok((_, description)) => self.ui.data(clean(description)),
            Err(error) => self.ui.data(paint(
                YELLOW,
                format!("broken: {}", clean(&error.to_string())),
            )),
        }
        let source = fetched.origin.id();
        self.ui.data(paint(
            DIM,
            format!(
                "{} {}",
                clean(&source),
                fetched.revision().unwrap_or_default()
            ),
        ));
        for (file, entry) in files.iter() {
            self.ui
                .data(format!("  {:>8}  {}", entry.bytes.len(), clean(file)));
        }
        let made = quality(&files, folder);
        let good = made.iter().filter(|one| one.good).count();
        self.ui
            .data(format!("  made with care: {good} of {}", made.len()));
        for one in made.iter().filter(|one| !one.good) {
            self.ui.data(format!("    {}", one.text));
        }
        for issue in &issues {
            self.ui.data(format!(
                "  {} {}",
                paint(YELLOW, "note:"),
                clean(&issue.message)
            ));
        }
        for finding in &findings {
            self.ui.data(format!("  {}", finding_line(finding)));
        }
        let mut skill = summary(candidate);
        skill["files"] = files
            .iter()
            .map(|(path, file)| json!({ "path": path, "bytes": file.bytes.len() }))
            .collect::<Vec<_>>()
            .into();
        skill["checksum"] = json!(files.checksum());
        skill["findings"] = json!(findings);
        skill["issues"] = json!(issues);
        skill["quality"] = json!(made);
        Outcome::ok(json!({ "source": source, "revision": fetched.revision(), "skills": [skill] }))
    }

    pub fn history(&self, global: bool) -> Result<Outcome, Failure> {
        let context = self.scope(global)?;
        let records = context.history()?;
        if records.is_empty() {
            self.ui.say("No changes yet.");
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |time| time.as_secs());
        let rows: Vec<_> = records
            .iter()
            .map(|r| {
                vec![
                    r.id.to_string(),
                    ago(now.saturating_sub(r.time)),
                    clean(&r.command),
                ]
            })
            .collect();
        self.ui.table(&rows);
        let changes: Vec<_> = records
            .iter()
            .map(|r| json!({ "id": r.id, "time": r.time, "command": r.command, "skills": r.after.keys().collect::<Vec<_>>() }))
            .collect();
        Outcome::ok(json!({ "changes": changes }))
    }

    pub fn agents(&self, set: &[String], clear: bool, project: bool) -> Result<Outcome, Failure> {
        let context = self.scope(!project)?;
        if clear || !set.is_empty() {
            let agents = if clear {
                Vec::new()
            } else {
                self.choose_agents(set, &context)?
            };
            if project {
                context.choose_agents(&agents)?;
            } else {
                self.engine.choose_agents(&agents)?;
            }
        }
        let chosen = if project {
            context.manifest()?.and_then(|manifest| manifest.agents)
        } else {
            self.engine.chosen_agents()?
        };
        let detections = detect(self.engine.environment());
        let mut rows = Vec::new();
        for detection in &detections {
            let evidence = match detection.agent.evidence {
                Evidence::Tested => "tested",
                Evidence::Documented => "from its documentation",
                Evidence::Own => "described by you",
                Evidence::Reported => "from other tools, may be wrong",
            };
            let found = match (&detection.executable, &detection.config) {
                _ if detection.agent.evidence == Evidence::Own => paint(GREEN, "added"),
                (Some(_), _) => paint(GREEN, "installed"),
                (None, Some(_)) => paint(YELLOW, "only settings"),
                (None, None) => paint(DIM, "not found"),
            };
            rows.push(vec![
                detection.agent.id.into(),
                detection.agent.name.into(),
                found,
                evidence.into(),
            ]);
        }
        self.ui.table(&rows);
        let defaults: Option<Vec<&str>> =
            chosen.map(|agents| agents.iter().map(|agent| agent.id).collect());
        if let Some(defaults) = &defaults {
            self.ui.say(format!(
                "Installing for {} by default.",
                defaults.join(", ")
            ));
        }
        let agents: Vec<_> = detections
            .iter()
            .map(|d| json!({ "agent": d.agent, "found": d.found(), "executable": d.executable, "config": d.config }))
            .collect();
        Outcome::ok(json!({ "agents": agents, "default": defaults }))
    }
}

impl App<'_> {
    pub fn own_agent(&self, command: AgentCommand) -> Result<Outcome, Failure> {
        match command {
            AgentCommand::Add {
                name,
                skills,
                project_skills,
                servers,
                project_servers,
                variables,
            } => {
                let agent = self.engine.add_own_agent(OwnAgent {
                    id: OwnAgent::id_of(&name),
                    name,
                    skills: skills.map(|folder| self.below_home(folder)),
                    project_skills,
                    servers: servers.map(|file| self.below_home(file)),
                    project_servers,
                    variables,
                })?;
                self.ui.say(format!(
                    "Added {}. Use it with `--agent {}`; it also gets new installs.",
                    paint(BOLD, agent.name),
                    agent.id
                ));
                Outcome::ok(json!({ "agent": agent }))
            }
            AgentCommand::Remove { id } => {
                self.engine.remove_own_agent(&id)?;
                self.ui
                    .say(format!("Forgot {id}. Its files are as they were."));
                Outcome::ok(json!({ "removed": id }))
            }
        }
    }

    /// The shell has often put the real folder for `~` already.
    fn below_home(&self, place: String) -> String {
        let home = &self.engine.environment().home;
        match Path::new(&place).strip_prefix(home) {
            Ok(rest) => rest.to_string_lossy().into_owned(),
            Err(_) => place,
        }
    }
}

fn summary(candidate: &Candidate) -> serde_json::Value {
    json!({
        "name": candidate.name(),
        "description": candidate.description(),
        "path": candidate.path,
        "hidden": candidate.hidden,
        "also_at": candidate.also_at,
        "error": candidate.parsed.as_ref().err().map(ToString::to_string),
    })
}

fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

fn ago(seconds: u64) -> String {
    match seconds {
        0..60 => "just now".into(),
        60..3_600 => count((seconds / 60) as usize, "minute") + " ago",
        3_600..86_400 => count((seconds / 3_600) as usize, "hour") + " ago",
        _ => count((seconds / 86_400) as usize, "day") + " ago",
    }
}

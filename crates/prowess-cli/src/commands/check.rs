// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Commands that judge skills: outdated, status, audit, validate, doctor.

use super::App;
use super::change::{finding_line, global_flag};
use crate::failure::{Failure, Outcome, exit};
use crate::sarif::Sign;
use crate::ui::{BOLD, CYAN, DIM, GREEN, RED, YELLOW, clean, count, paint, path};
use prowess_audit::{Finding, Severity, audit};
use prowess_core::{
    FileSet, Issue, IssueLevel, Limits, SKILL_FILE, Skill, is_valid_name, validate,
};
use prowess_engine::{
    CheckLevel, EngineError, ScopeContext, Selection, ServerDrift, TargetState, UpdateState,
    find_project_root,
};
use prowess_source::SourceSpec;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[derive(PartialEq, Serialize)]
pub struct Audited {
    pub name: String,
    /// Where it was read from: a folder, or a path in the source.
    place: String,
    /// `None` if agents cannot read it.
    description: Option<String>,
    pub findings: Vec<Finding>,
}

#[derive(Serialize)]
pub struct AuditedServer {
    pub name: String,
    /// The file it is in.
    place: String,
    agents: Vec<&'static str>,
    pub findings: Vec<prowess_servers::Finding>,
}

#[derive(Serialize)]
struct Validated {
    path: PathBuf,
    valid: bool,
    issues: Vec<Issue>,
}

impl App<'_> {
    pub fn outdated(&self, names: &[String], global: bool) -> Result<Outcome, Failure> {
        let context = self.scope(global)?;
        self.ui.progress("Checking sources…");
        let checks = self.engine.check_updates(&context, names)?;
        let mut exit = 0;
        let mut rows = Vec::new();
        for check in &checks {
            let short = |revision: &Option<String>| {
                revision
                    .as_deref()
                    .map(|r| r.chars().take(7).collect::<String>())
                    .unwrap_or_default()
            };
            let (style, text) = match &check.state {
                UpdateState::Current => continue,
                UpdateState::Pinned { newer: None } => continue,
                UpdateState::Pinned { newer: Some(newer) } => {
                    (DIM, format!("fixed; {newer} exists"))
                }
                UpdateState::Available { revision, version } => {
                    exit = exit.max(exit::DRIFT);
                    let new = version
                        .as_deref()
                        .filter(|new| check.current.as_deref() != Some(new));
                    (
                        CYAN,
                        format!("update to {}", clean(new.unwrap_or(&short(revision)))),
                    )
                }
                UpdateState::TagMoved { tag, .. } => {
                    exit = exit.max(exit::DRIFT);
                    (
                        YELLOW,
                        format!("the tag {} now has different content", clean(tag)),
                    )
                }
                UpdateState::GoneUpstream => {
                    exit = exit.max(exit::DRIFT);
                    (YELLOW, "no longer in its source".into())
                }
                UpdateState::Failed { error } => {
                    self.ui.warn(format!(
                        "could not check `{}`: {}",
                        check.name,
                        clean(error)
                    ));
                    continue;
                }
            };
            let current = check.current.as_deref().map(clean).unwrap_or_default();
            rows.push(vec![
                check.name.clone(),
                current.chars().take(12).collect(),
                paint(style, text),
            ]);
        }
        let failed = checks
            .iter()
            .any(|c| matches!(c.state, UpdateState::Failed { .. }));
        self.ui.table(&rows);
        if exit == exit::DRIFT {
            self.ui.say(paint(
                DIM,
                format!("Run `prowess update{}`.", global_flag(&context)),
            ));
        } else if !failed {
            self.ui
                .say(format!("{} up to date.", count(checks.len(), "skill")));
        }
        Outcome::with(
            json!({ "skills": checks }),
            if failed { exit::FAILED } else { exit },
        )
    }

    pub fn status_of(&self, context: &ScopeContext) -> Result<Outcome, Failure> {
        let targets = context.status()?;
        let mut rows = Vec::new();
        for target in &targets {
            let (style, text) = match target.state {
                TargetState::Ok if !self.ui.verbose => continue,
                TargetState::Ok => (GREEN, "unchanged"),
                TargetState::Edited => (YELLOW, "edited"),
                TargetState::Missing => (RED, "missing"),
                TargetState::Link => (YELLOW, "replaced by a link"),
                TargetState::Unreadable => (RED, "cannot be read"),
            };
            rows.push(vec![
                target.name.clone(),
                target.dir.clone(),
                paint(style, text),
            ]);
        }
        self.ui.table(&rows);
        let mut clean = targets.iter().all(|target| target.state == TargetState::Ok);
        if clean {
            self.ui.say(format!(
                "{} match the lockfile.",
                count(targets.len(), "folder")
            ));
        }
        let mut servers = ServerDrift::default();
        if let Some(manifest) = context.manifest()?.filter(|m| !m.servers.is_empty()) {
            servers = self.engine.server_drift(context, &manifest);
            for (names, what) in [
                (&servers.missing, "no agent has it"),
                (&servers.changed, "not as prowess.toml says"),
            ] {
                for name in names {
                    self.ui
                        .data(format!("MCP server {name}: {}", paint(YELLOW, what)));
                }
            }
            if servers.is_empty() {
                let listed = count(manifest.servers.len(), "MCP server");
                self.ui.say(format!("{listed} as prowess.toml says."));
            }
            clean &= servers.is_empty();
        }
        Outcome::with(
            json!({ "clean": clean, "targets": targets, "servers": servers }),
            if clean { 0 } else { exit::DRIFT },
        )
    }

    pub fn audit(
        &self,
        target: Option<&str>,
        fail_on: Severity,
        sarif: Option<&Path>,
        global: bool,
    ) -> Result<Outcome, Failure> {
        let mut unread = Vec::new();
        let results = match target {
            Some(name) if is_valid_name(name) => {
                let (place, files) = self.find_installed(name, global)?;
                vec![audited(name, path(&place), &files)]
            }
            Some(source) => self.audit_source(source, &mut unread)?,
            None => {
                let mut all = self.audit_installed(global, &mut unread)?;
                all.extend(self.audit_hooks(global, &mut unread)?);
                all
            }
        };
        // Servers belong to a place, not to a skill or a source.
        let servers = match target {
            Some(_) => Vec::new(),
            None => self.audit_servers(global, &mut unread)?,
        };
        if let Some(file) = sarif {
            self.write_sarif(file, &results, &servers)?;
        }
        let of_servers = servers.iter().flat_map(|server| &server.findings);
        let mut worst = of_servers.clone().map(|finding| finding.severity).max();
        for result in &results {
            worst = worst.max(result.findings.iter().map(|f| f.severity).max());
            if result.findings.is_empty() {
                if self.ui.verbose {
                    self.ui.say(format!(
                        "{} {}",
                        paint(BOLD, clean(&result.name)),
                        paint(GREEN, "nothing found")
                    ));
                }
                continue;
            }
            self.ui.data(format!(
                "{} {}",
                paint(BOLD, clean(&result.name)),
                paint(DIM, clean(&result.place))
            ));
            for finding in &result.findings {
                self.ui.data(format!("  {}", finding_line(finding)));
                self.ui
                    .data(paint(DIM, format!("      {}", clean(&finding.evidence))));
                if self.ui.verbose {
                    self.ui
                        .data(format!("      {} {}", finding.impact, finding.advice));
                    let (rule, confidence) = (finding.rule, finding.confidence.label());
                    self.ui
                        .data(format!("      rule {rule}, {confidence} confidence"));
                }
            }
        }
        for server in servers.iter().filter(|server| !server.findings.is_empty()) {
            self.ui.data(format!(
                "{} {}",
                paint(BOLD, clean(&server.name)),
                paint(DIM, format!("MCP server in {}", clean(&server.place)))
            ));
            self.show_signs(&server.findings);
        }
        let findings: usize = results.iter().map(|result| result.findings.len()).sum();
        let findings = findings + of_servers.count();
        let also = match servers.len() {
            0 => String::new(),
            some => format!(" and {}", count(some, "MCP server")),
        };
        self.ui.say(format!(
            "{} in {}{also}. A scan can miss things; read what you use before you trust it.",
            count(findings, "finding"),
            count(results.len(), "skill")
        ));
        let failing = worst.is_some_and(|worst| worst >= fail_on);
        let exit = match (unread.is_empty(), failing) {
            (false, _) => exit::FAILED,
            (true, true) => exit::BLOCKED,
            (true, false) => 0,
        };
        Outcome::with(
            json!({ "skills": results, "servers": servers, "unread": unread }),
            exit,
        )
    }

    /// The same server in the same file is one, whoever reads it.
    /// Each finding where it is: in the settings, or in a script.
    fn audit_hooks(&self, global: bool, unread: &mut Vec<Value>) -> Result<Vec<Audited>, Failure> {
        let list = self.engine.hooks(&self.scope(global)?);
        for (file, error) in &list.unreadable {
            self.not_audited(&path(file), error, unread);
        }
        let mut results = Vec::new();
        for hook in list.hooks.iter().filter(|hook| !hook.off) {
            for finding in &hook.findings {
                let named = |script: &&PathBuf| {
                    script
                        .file_name()
                        .is_some_and(|name| *name == *finding.file)
                };
                let file = hook.scripts.iter().find(named).unwrap_or(&hook.path);
                let (Some(folder), Some(name)) = (file.parent(), file.file_name()) else {
                    continue;
                };
                let one = Audited {
                    name: format!("hook {}", hook.event),
                    place: path(folder),
                    description: None,
                    findings: vec![Finding {
                        file: name.to_string_lossy().into_owned(),
                        ..finding.clone()
                    }],
                };
                if !results.contains(&one) {
                    results.push(one);
                }
            }
        }
        Ok(results)
    }

    pub fn audit_servers(
        &self,
        global: bool,
        unread: &mut Vec<Value>,
    ) -> Result<Vec<AuditedServer>, Failure> {
        let list = self.engine.servers(&self.scope(global)?);
        let mut servers: Vec<AuditedServer> = Vec::new();
        for copy in list.servers.into_iter().filter(|copy| copy.entry.enabled) {
            let (name, place) = (copy.entry.name, path(&copy.path));
            let same = |known: &&mut AuditedServer| {
                known.name == name && known.place == place && known.findings == copy.findings
            };
            match servers.iter_mut().find(same) {
                Some(known) => known.agents.push(copy.agent),
                None => servers.push(AuditedServer {
                    name,
                    place,
                    agents: vec![copy.agent],
                    findings: copy.findings,
                }),
            }
        }
        for (file, error) in &list.unreadable {
            self.not_audited(&path(file), error, unread);
        }
        Ok(servers)
    }

    fn write_sarif(
        &self,
        file: &Path,
        results: &[Audited],
        servers: &[AuditedServer],
    ) -> Result<(), Failure> {
        // Absolute paths would mean nothing to whoever reads the report, and
        // would tell them the user's name.
        let root = find_project_root(&self.cwd, &self.engine.environment().home);
        // Skills are listed by their real path, and this one may be a link.
        let root = std::fs::canonicalize(&root).unwrap_or(root);
        let root = format!("{}/", path(&root).replace('\\', "/"));
        let shown = |place: &str, name: &str| {
            let slashes = place.replace('\\', "/");
            match slashes.strip_prefix(&root) {
                Some(inside) => inside.to_string(),
                None if Path::new(place).is_absolute() => name.to_string(),
                None => slashes,
            }
        };
        let of_skills = results.iter().flat_map(|result| {
            let folder = shown(&result.place, &result.name);
            result.findings.iter().map(move |finding| Sign {
                rule: finding.rule,
                title: finding.title,
                impact: finding.impact,
                advice: finding.advice,
                severity: finding.severity,
                file: format!("{folder}/{}", finding.file),
                line: finding.line,
            })
        });
        let of_servers = servers.iter().flat_map(|server| {
            let file = shown(&server.place, &server.name);
            server.findings.iter().map(move |finding| Sign {
                rule: finding.rule,
                title: finding.title,
                impact: finding.title,
                advice: &finding.advice,
                severity: finding.severity,
                file: file.clone(),
                line: None,
            })
        });
        let report = crate::sarif::report(of_skills.chain(of_servers));
        std::fs::write(self.cwd.join(file), format!("{report:#}\n"))
            .map_err(|error| Failure::new("io", format!("could not write {}: {error}", path(file))))
    }

    /// One skill that cannot be read must not hide the findings in the rest.
    pub fn audit_installed(
        &self,
        global: bool,
        unread: &mut Vec<Value>,
    ) -> Result<Vec<Audited>, Failure> {
        let context = self.scope(global)?;
        let inventory = context.inventory()?;
        let enabled = inventory.installed.iter();
        let enabled = enabled.filter(|skill| skill.entry.disabled.is_empty());
        let managed = enabled.map(|skill| &skill.entry.name);
        let unmanaged = inventory.unmanaged.iter().map(|skill| &skill.name);
        let names: BTreeSet<&String> = managed.chain(unmanaged).collect();
        let mut results = Vec::new();
        for name in names {
            match context.installed_files(name) {
                Ok((place, files)) => results.push(audited(name, path(&place), &files)),
                Err(error) => self.not_audited(name, &error.to_string(), unread),
            }
        }
        Ok(results)
    }

    fn not_audited(&self, name: &str, error: &str, unread: &mut Vec<Value>) {
        let line = format!("not audited: {}: {error}", clean(name));
        self.ui.warn(clean(&line));
        unread.push(json!({ "name": name, "error": error }));
    }

    fn audit_source(&self, source: &str, unread: &mut Vec<Value>) -> Result<Vec<Audited>, Failure> {
        let spec = SourceSpec::parse(source)?;
        self.ui.progress(format!("Fetching {}…", clean(source)));
        let fetched = self.engine.fetch(&spec, &self.cwd)?;
        // Skills that cannot be parsed are still worth auditing.
        let chosen = match &spec.skill {
            Some(name) => fetched.select(&Selection::Named(vec![name.clone()]))?,
            None => fetched.offered(),
        };
        if chosen.is_empty() {
            return Err(EngineError::NoSkills(fetched.origin.id()).into());
        }
        let mut results = Vec::new();
        for candidate in chosen {
            let name = candidate.name().unwrap_or("?");
            match fetched.snapshot.load(&candidate.path) {
                Ok(files) => results.push(audited(name, candidate.path.clone(), &files)),
                Err(error) => self.not_audited(name, &error.to_string(), unread),
            }
        }
        Ok(results)
    }

    pub fn validate(&self, paths: &[PathBuf]) -> Result<Outcome, Failure> {
        let mut results = Vec::new();
        for given in paths {
            let full = self.cwd.join(given);
            let real = std::fs::canonicalize(&full).map_err(|error| {
                Failure::new("io", format!("could not open {}: {error}", path(given)))
            })?;
            let issues = match FileSet::from_dir(&real, &Limits::default()) {
                Ok(files) => validate(&files, real.file_name().and_then(|name| name.to_str())),
                Err(error) => {
                    return Err(Failure::new(
                        "invalid-skill",
                        format!("{}: {error}", path(given)),
                    ));
                }
            };
            let valid = issues.iter().all(|issue| issue.level != IssueLevel::Error);
            let verdict = if valid {
                paint(GREEN, "valid")
            } else {
                paint(RED, "not valid")
            };
            self.ui.data(format!("{} {verdict}", path(given)));
            for issue in &issues {
                let label = match issue.level {
                    IssueLevel::Error => paint(RED, "error"),
                    _ => paint(YELLOW, "warning"),
                };
                self.ui.data(format!("  {label} {}", clean(&issue.message)));
            }
            results.push(Validated {
                path: given.clone(),
                valid,
                issues,
            });
        }
        let all = results.iter().all(|result| result.valid);
        Outcome::with(
            json!({ "skills": results }),
            if all { 0 } else { exit::FAILED },
        )
    }

    pub fn doctor(&self, fix: bool, yes: bool) -> Result<Outcome, Failure> {
        let mut scopes = self.scopes(false)?;
        scopes.reverse(); // user first, as in the messages
        let checks = self.engine.doctor(&scopes);
        for check in &checks {
            let label = match check.level {
                CheckLevel::Ok => paint(GREEN, "ok"),
                CheckLevel::Info => paint(CYAN, "info"),
                CheckLevel::Warning => paint(YELLOW, "warning"),
                CheckLevel::Error => paint(RED, "error"),
            };
            self.ui.data(format!("{label} {}", clean(&check.message)));
            if let Some(fix) = &check.fix {
                self.ui.data(paint(DIM, format!("    {fix}")));
            }
        }
        let dead: Vec<_> = checks.iter().filter_map(|c| c.dead_link.as_ref()).collect();
        if fix && !dead.is_empty() {
            let question = format!("Delete {}?", count(dead.len(), "dead link"));
            self.ui.confirm(&question, yes)?;
            for link in &dead {
                self.engine.delete_dead_link(&scopes, link)?;
            }
            self.ui
                .say(format!("Deleted {}.", count(dead.len(), "dead link")));
        } else if fix {
            self.ui.say("There is nothing that `--fix` can repair.");
        }
        let failed = checks.iter().any(|check| check.level == CheckLevel::Error);
        Outcome::with(
            json!({ "checks": checks }),
            if failed { exit::FAILED } else { 0 },
        )
    }

    pub fn report(&self) -> Result<Outcome, Failure> {
        let program = concat!("Prowess ", env!("CARGO_PKG_VERSION"), ", command line");
        let text = self.engine.report(&self.scopes(false)?, program);
        self.ui.data(text.trim_end());
        self.ui
            .say("Paste it at https://github.com/fabwaseem/prowess/issues/new?template=bug.yml");
        Outcome::with(json!({ "report": text }), 0)
    }

    pub fn find_installed(&self, name: &str, global: bool) -> Result<(PathBuf, FileSet), Failure> {
        for context in self.scopes(global)? {
            match context.installed_files(name) {
                Err(EngineError::NotInstalled(_)) => {}
                other => return Ok(other?),
            }
        }
        Err(EngineError::NotInstalled(name.into()).into())
    }
}

fn audited(name: &str, place: String, files: &FileSet) -> Audited {
    Audited {
        name: name.into(),
        place,
        description: files
            .get(SKILL_FILE)
            .and_then(|file| Skill::parse(&file.bytes).ok())
            .map(|skill| skill.description),
        findings: audit(files),
    }
}

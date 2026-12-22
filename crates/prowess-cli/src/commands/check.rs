//! Commands that judge skills: outdated, status, audit, validate, doctor.

use super::App;
use super::change::{finding_line, global_flag};
use crate::failure::{Failure, Outcome, exit};
use crate::ui::{BOLD, CYAN, DIM, GREEN, RED, YELLOW, clean, count, paint, path};
use prowess_audit::{Finding, Severity, audit};
use prowess_core::{
    FileSet, Issue, IssueLevel, Limits, SKILL_FILE, Skill, is_valid_name, validate,
};
use prowess_engine::{
    CheckLevel, EngineError, ScopeContext, Selection, TargetState, UpdateState, find_project_root,
};
use prowess_source::SourceSpec;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[derive(Serialize)]
struct Audited {
    name: String,
    /// Where it was read from: a folder, or a path in the source.
    place: String,
    /// `None` if agents cannot read it.
    description: Option<String>,
    findings: Vec<Finding>,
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
        let clean = targets.iter().all(|target| target.state == TargetState::Ok);
        if clean {
            self.ui.say(format!(
                "{} match the lockfile.",
                count(targets.len(), "folder")
            ));
        }
        Outcome::with(
            json!({ "clean": clean, "targets": targets }),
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
            None => self.audit_installed(global, &mut unread)?,
        };
        if let Some(file) = sarif {
            self.write_sarif(file, &results)?;
        }
        let mut worst = None;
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
        let findings: usize = results.iter().map(|result| result.findings.len()).sum();
        self.ui.say(format!(
            "{} in {}. A scan can miss things; read a skill before you trust it.",
            count(findings, "finding"),
            count(results.len(), "skill")
        ));
        let failing = worst.is_some_and(|worst| worst >= fail_on);
        let exit = match (unread.is_empty(), failing) {
            (false, _) => exit::FAILED,
            (true, true) => exit::BLOCKED,
            (true, false) => 0,
        };
        Outcome::with(json!({ "skills": results, "unread": unread }), exit)
    }

    /// One skill that cannot be read must not hide the findings in the rest.
    fn write_sarif(&self, file: &Path, results: &[Audited]) -> Result<(), Failure> {
        // Absolute paths would mean nothing to whoever reads the report, and
        // would tell them the user's name.
        let root = find_project_root(&self.cwd, &self.engine.environment().home);
        // Skills are listed by their real path, and this one may be a link.
        let root = std::fs::canonicalize(&root).unwrap_or(root);
        let root = format!("{}/", path(&root).replace('\\', "/"));
        let folders: Vec<String> = results
            .iter()
            .map(|result| {
                let place = result.place.replace('\\', "/");
                let inside = place.strip_prefix(&root);
                let outside = if Path::new(&result.place).is_absolute() {
                    &result.name
                } else {
                    &place
                };
                inside.unwrap_or(outside).to_string()
            })
            .collect();
        let findings = results.iter().zip(&folders).flat_map(|(result, folder)| {
            let findings = result.findings.iter();
            findings.map(|finding| (folder.as_str(), finding))
        });
        let report = crate::sarif::report(findings);
        std::fs::write(self.cwd.join(file), format!("{report:#}\n"))
            .map_err(|error| Failure::new("io", format!("could not write {}: {error}", path(file))))
    }

    fn audit_installed(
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

// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Works out what a command would do, without doing it.

use crate::context::ScopeContext;
use crate::error::EngineError;
use crate::fsx::{exists, is_link};
use crate::links;
use crate::lockfile::{LockEntry, Lockfile};
use crate::policy::{Policies, Subject, Violation};
use crate::transaction::{self, Change};
use prowess_audit::{Finding, Severity, audit};
use prowess_core::{FileSet, Issue, Limits, validate};
use serde::Serialize;
use std::collections::HashSet;
use std::fmt;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Action {
    Install,
    Update,
    /// Same content, but missing folders, agents or details are filled in.
    Repair,
    Unchanged,
    Remove,
    /// Take the files away and keep the entry in the lockfile.
    Disable,
    Enable,
    /// Put back an earlier state.
    Restore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProblemKind {
    /// The installed copy differs from what was installed.
    Edited,
    /// A folder with this name exists, and Prowess did not create it.
    Unmanaged,
    /// The name is taken by a skill from somewhere else.
    OtherSource,
    /// The folder is a link, probably from another tool.
    Link,
    Unreadable,
    /// A tag now points at another commit.
    TagMoved,
    GoneUpstream,
    /// Another tool installed it, but the files are not what its source has.
    Differs,
    /// Nothing says where it came from.
    UnknownOrigin,
    SourceFailed,
}

impl ProblemKind {
    pub fn can_force(self) -> bool {
        matches!(
            self,
            Self::Edited | Self::Unmanaged | Self::OtherSource | Self::TagMoved | Self::Differs
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Problem {
    pub name: String,
    pub kind: ProblemKind,
    pub path: Option<PathBuf>,
    pub detail: String,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let place = self.path.as_deref().map(display_path).unwrap_or_default();
        let (name, detail) = (&self.name, &self.detail);
        match self.kind {
            ProblemKind::Edited => write!(f, "`{name}` was edited in {place}"),
            ProblemKind::Unmanaged => {
                write!(f, "{place} already exists and was not installed by Prowess")
            }
            ProblemKind::OtherSource => write!(f, "`{name}` is already installed from {detail}"),
            ProblemKind::Link => {
                write!(
                    f,
                    "{place} is a link made by you or another tool; remove it first"
                )
            }
            ProblemKind::Unreadable => write!(f, "{place} cannot be read safely: {detail}"),
            ProblemKind::TagMoved => write!(f, "`{name}`: {detail}"),
            ProblemKind::Differs => write!(
                f,
                "`{name}` is an older or edited version of what {detail} has"
            ),
            ProblemKind::UnknownOrigin => {
                write!(f, "`{name}` has no known source: {detail}")
            }
            ProblemKind::SourceFailed => write!(f, "could not check `{name}`: {detail}"),
            ProblemKind::GoneUpstream => write!(f, "`{name}` is no longer in {detail}"),
        }
    }
}

/// Windows adds `\\?\` to resolved paths. It means nothing to people.
pub(crate) fn display_path(path: &Path) -> String {
    let text = path.display().to_string();
    text.strip_prefix(r"\\?\").map_or(text.clone(), |short| {
        short
            .strip_prefix(r"UNC\")
            .map_or(short.to_string(), |share| format!(r"\\{share}"))
    })
}

#[derive(Debug, Clone, Serialize)]
pub struct TargetPlan {
    pub dir: String,
    pub path: PathBuf,
    /// False when the folder already has the right content.
    pub writes: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct FileChanges {
    pub added: Vec<String>,
    pub changed: Vec<String>,
    pub removed: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlanItem {
    pub name: String,
    pub action: Action,
    pub before: Option<LockEntry>,
    pub after: Option<LockEntry>,
    pub targets: Vec<TargetPlan>,
    pub files: FileChanges,
    pub findings: Vec<Finding>,
    /// How many of `findings` were not in the installed version. They come
    /// first. Only meaningful for updates.
    pub new_findings: usize,
    pub issues: Vec<Issue>,
}

#[derive(Debug, Serialize)]
pub struct Plan {
    pub command: String,
    pub items: Vec<PlanItem>,
    /// Skills left alone, and why.
    pub skipped: Vec<Problem>,
    /// What the policies say about the skills that would change.
    pub violations: Vec<Violation>,
    #[serde(skip)]
    changes: Vec<Planned>,
    /// Links to a skill that goes, by skill.
    #[serde(skip)]
    links: Vec<(String, PathBuf)>,
    /// The change that this one undoes.
    #[serde(skip)]
    undoes: Option<u64>,
    #[serde(skip)]
    before: Lockfile,
    #[serde(skip)]
    after: Lockfile,
}

#[derive(Debug)]
struct Planned {
    change: Change,
    /// Content the plan was based on, checked again before applying.
    expected: Option<String>,
}

/// State of one skill folder.
pub(crate) enum Folder {
    Absent,
    Link,
    Unreadable(String),
    Files(FileSet),
}

pub(crate) fn read_folder(path: &Path) -> Folder {
    if !exists(path) {
        Folder::Absent
    } else if is_link(path) {
        Folder::Link
    } else {
        match FileSet::from_dir(path, &Limits::default()) {
            Ok(files) => Folder::Files(files),
            Err(error) => Folder::Unreadable(error.to_string()),
        }
    }
}

pub(crate) struct Planner<'a> {
    context: &'a ScopeContext,
    force: bool,
    vouched: HashSet<String>,
    policies: Policies,
    plan: Plan,
}

impl<'a> Planner<'a> {
    pub fn new(
        context: &'a ScopeContext,
        command: String,
        force: bool,
    ) -> Result<Self, EngineError> {
        // A manifest that cannot be read could not be kept in step.
        let policies = context.policies()?;
        let before = context.lockfile()?;
        Ok(Self {
            context,
            force,
            vouched: HashSet::new(),
            policies,
            plan: Plan {
                command,
                items: Vec::new(),
                skipped: Vec::new(),
                violations: Vec::new(),
                changes: Vec::new(),
                links: Vec::new(),
                undoes: None,
                after: before.clone(),
                before,
            },
        })
    }

    pub fn current(&self, name: &str) -> Option<&LockEntry> {
        self.plan.before.skills.get(name)
    }

    /// Allows replacing unmanaged content with this checksum, because it was
    /// found to be the same skill.
    pub fn vouch(&mut self, checksum: String) {
        self.vouched.insert(checksum);
    }

    pub fn skip(&mut self, problem: Problem) {
        self.plan.skipped.push(problem);
    }

    /// The lockfile as it will be.
    pub fn after(&self) -> &Lockfile {
        &self.plan.after
    }

    /// Takes back what was planned for one skill.
    pub fn forget(&mut self, name: &str) {
        self.plan.items.retain(|item| item.name != name);
        self.plan
            .changes
            .retain(|planned| planned.change.name != name);
        self.plan.links.retain(|(skill, _)| skill != name);
        match self.plan.before.skills.get(name) {
            Some(entry) => self.plan.after.skills.insert(name.into(), entry.clone()),
            None => self.plan.after.skills.remove(name),
        };
    }

    /// Like `put`, but a problem is an error at once.
    pub fn put_all(&mut self, entry: LockEntry, files: &FileSet) -> Result<(), EngineError> {
        let known = self.plan.skipped.len();
        self.put(entry, files)?;
        match self.plan.skipped.split_off(known) {
            new if new.is_empty() => Ok(()),
            new => Err(EngineError::Problems(new)),
        }
    }

    /// Adds an install or update of `entry.name` with `files`, or records why
    /// it cannot go ahead.
    pub fn put(&mut self, entry: LockEntry, files: &FileSet) -> Result<(), EngineError> {
        let name = entry.name.clone();
        self.forget(&name);
        let before = self.current(&name).cloned();
        let mut problems = Vec::new();
        if let Some(old) = before.as_ref().filter(|old| old.source != entry.source) {
            problems.push(self.problem(&name, ProblemKind::OtherSource, None, old.source.clone()));
        }

        let checksum = files.checksum();
        let mut targets = Vec::new();
        let mut changes = Vec::new();
        let mut installed: Option<FileSet> = None;
        for dir in &entry.targets {
            let path = self.context.skills_dir(dir)?.join(&name);
            let managed = before.as_ref().filter(|old| old.targets.contains(dir));
            let mut expected = None;
            match read_folder(&path) {
                Folder::Absent => {}
                Folder::Link => problems.push(self.problem(
                    &name,
                    ProblemKind::Link,
                    Some(&path),
                    String::new(),
                )),
                Folder::Unreadable(why) => {
                    problems.push(self.problem(&name, ProblemKind::Unreadable, Some(&path), why));
                }
                Folder::Files(current) => {
                    let sum = current.checksum();
                    let known = managed.is_some_and(|old| old.checksum == sum)
                        || self.vouched.contains(&sum);
                    if sum != checksum && !known {
                        let kind = if managed.is_some() {
                            ProblemKind::Edited
                        } else {
                            ProblemKind::Unmanaged
                        };
                        problems.push(self.problem(&name, kind, Some(&path), String::new()));
                    }
                    expected = Some(sum);
                    installed.get_or_insert(current);
                }
            }
            let writes = expected.as_ref() != Some(&checksum);
            if writes {
                changes.push(Planned {
                    change: Change {
                        name: name.clone(),
                        dir: dir.clone(),
                        path: path.clone(),
                        new: Some(files.clone()),
                    },
                    expected,
                });
            }
            targets.push(TargetPlan {
                dir: dir.clone(),
                path,
                writes,
            });
        }
        if !self.accept(problems) {
            return Ok(());
        }

        let action = match &before {
            None => Action::Install,
            Some(old) if !old.disabled.is_empty() && entry.disabled.is_empty() => Action::Enable,
            Some(old) if old.checksum != checksum => Action::Update,
            Some(old) if *old == entry && changes.is_empty() => Action::Unchanged,
            Some(_) => Action::Repair,
        };
        let mut findings = audit(files);
        let mut new_findings = 0;
        if let Some(old) = installed.as_ref().filter(|_| action == Action::Update) {
            let old = audit(old);
            let known: HashSet<_> = old.iter().map(Finding::key).collect();
            // Stable, so severity order is kept within each half.
            findings.sort_by_key(|finding| known.contains(&finding.key()));
            new_findings = findings
                .iter()
                .filter(|f| !known.contains(&f.key()))
                .count();
        }
        self.plan.items.push(PlanItem {
            files: compare(installed.as_ref(), files),
            issues: validate(files, Some(&name)),
            name: name.clone(),
            action,
            before,
            after: Some(entry.clone()),
            targets,
            findings,
            new_findings,
        });
        self.plan.changes.extend(changes);
        self.plan.after.skills.insert(name, entry);
        Ok(())
    }

    pub fn remove(&mut self, name: &str) -> Result<(), EngineError> {
        self.take_away(name, Action::Remove, |_| None)
    }

    /// Takes away what is left of `name` in any agent's folder, whoever put it
    /// there. A backup is kept as always. Of a link, only the link goes.
    pub fn remove_others(&mut self, name: &str) -> Result<(), EngineError> {
        let planned = |plan: &Plan, path: &PathBuf| {
            let mut changes = plan.changes.iter().map(|planned| &planned.change.path);
            changes.any(|known| known == path) || plan.links.iter().any(|(_, known)| known == path)
        };
        let mut problems = Vec::new();
        let mut targets = Vec::new();
        let mut changes = Vec::new();
        let mut links = Vec::new();
        for (dir, path) in links::copies(self.context, name) {
            if planned(&self.plan, &path) {
                continue;
            }
            let target = target(dir, path.clone());
            match read_folder(&path) {
                Folder::Absent => continue,
                Folder::Link => links.push((name.to_string(), path)),
                Folder::Unreadable(why) => {
                    problems.push(self.problem(name, ProblemKind::Unreadable, Some(&path), why));
                    continue;
                }
                Folder::Files(files) => changes.push(Planned {
                    change: Change {
                        name: name.into(),
                        dir: target.dir.clone(),
                        path,
                        new: None,
                    },
                    expected: Some(files.checksum()),
                }),
            }
            targets.push(target);
        }
        if !self.accept(problems) || targets.is_empty() {
            return Ok(());
        }
        let mut items = self.plan.items.iter_mut();
        match items.find(|item| item.name == name) {
            Some(item) => item.targets.extend(targets),
            None => {
                let item = simple_item(name, Action::Remove, None, None, targets);
                self.plan.items.push(item);
            }
        }
        self.plan.changes.extend(changes);
        self.plan.links.extend(links);
        Ok(())
    }

    /// Does nothing if it is disabled already.
    pub fn disable(&mut self, name: &str) -> Result<(), EngineError> {
        if self
            .current(name)
            .is_some_and(|entry| !entry.disabled.is_empty())
        {
            return Ok(());
        }
        self.take_away(name, Action::Disable, |mut entry| {
            entry.disabled = std::mem::take(&mut entry.targets);
            Some(entry)
        })
    }

    fn take_away(
        &mut self,
        name: &str,
        action: Action,
        after: impl FnOnce(LockEntry) -> Option<LockEntry>,
    ) -> Result<(), EngineError> {
        let entry = self
            .current(name)
            .cloned()
            .ok_or_else(|| EngineError::NotInstalled(name.into()))?;
        let mut problems = Vec::new();
        let mut targets = Vec::new();
        let mut changes = Vec::new();
        for dir in &entry.targets {
            let path = self.context.skills_dir(dir)?.join(name);
            let expected = match read_folder(&path) {
                Folder::Absent => continue,
                Folder::Link => {
                    problems.push(self.problem(
                        name,
                        ProblemKind::Link,
                        Some(&path),
                        String::new(),
                    ));
                    continue;
                }
                Folder::Unreadable(why) => {
                    problems.push(self.problem(name, ProblemKind::Unreadable, Some(&path), why));
                    continue;
                }
                Folder::Files(files) => files.checksum(),
            };
            if expected != entry.checksum {
                problems.push(self.problem(name, ProblemKind::Edited, Some(&path), String::new()));
            }
            changes.push(Planned {
                change: Change {
                    name: name.into(),
                    dir: dir.clone(),
                    path: path.clone(),
                    new: None,
                },
                expected: Some(expected),
            });
            targets.push(TargetPlan {
                dir: dir.clone(),
                path,
                writes: true,
            });
        }
        if self.accept(problems) {
            if action == Action::Remove {
                let folders: Vec<_> = targets.iter().map(|target| target.path.clone()).collect();
                for (dir, path) in links::leading_to(self.context, name, &folders) {
                    self.plan.links.push((name.into(), path.clone()));
                    targets.push(target(dir, path));
                }
            }
            let after = after(entry.clone());
            let item = simple_item(name, action, Some(entry), after.clone(), targets);
            self.plan.items.push(item);
            self.plan.changes.extend(changes);
            match after {
                Some(after) => self.plan.after.skills.insert(name.into(), after),
                None => self.plan.after.skills.remove(name),
            };
        }
        Ok(())
    }

    /// Links that change `id` took away come back as well.
    pub fn restore_links(&mut self, id: u64) {
        self.plan.undoes = Some(id);
    }

    /// Puts one folder back to `files`, or removes it, for rollback.
    /// `expected` is what the folder should hold now.
    pub fn revert(
        &mut self,
        name: &str,
        dir: &str,
        files: Option<FileSet>,
        expected: Option<&str>,
    ) -> Result<(), EngineError> {
        let path = self.context.skills_dir(dir)?.join(name);
        let mut problems = Vec::new();
        let current = match read_folder(&path) {
            Folder::Absent => None,
            Folder::Files(current) => Some(current.checksum()),
            Folder::Link => {
                problems.push(self.problem(name, ProblemKind::Link, Some(&path), String::new()));
                None
            }
            Folder::Unreadable(why) => {
                problems.push(self.problem(name, ProblemKind::Unreadable, Some(&path), why));
                None
            }
        };
        if problems.is_empty() && current.is_some() && current.as_deref() != expected {
            problems.push(self.problem(name, ProblemKind::Edited, Some(&path), String::new()));
        }
        if self.accept(problems) && (current.is_some() || files.is_some()) {
            self.plan.changes.push(Planned {
                change: Change {
                    name: name.into(),
                    dir: dir.into(),
                    path,
                    new: files,
                },
                expected: current,
            });
        }
        Ok(())
    }

    /// Sets the lockfile entry for a rollback.
    pub fn revert_entry(
        &mut self,
        name: &str,
        entry: Option<LockEntry>,
    ) -> Result<(), EngineError> {
        let mut targets = Vec::new();
        for planned in self.plan.changes.iter().filter(|p| p.change.name == name) {
            targets.push(TargetPlan {
                dir: planned.change.dir.clone(),
                path: planned.change.path.clone(),
                writes: true,
            });
        }
        let before = self.current(name).cloned();
        self.plan.items.push(simple_item(
            name,
            Action::Restore,
            before,
            entry.clone(),
            targets,
        ));
        match entry {
            Some(entry) => self.plan.after.skills.insert(name.into(), entry),
            None => self.plan.after.skills.remove(name),
        };
        Ok(())
    }

    fn problem(
        &self,
        name: &str,
        kind: ProblemKind,
        path: Option<&Path>,
        detail: String,
    ) -> Problem {
        Problem {
            name: name.into(),
            kind,
            path: path.map(Path::to_path_buf),
            detail,
        }
    }

    /// Records problems that `force` does not cover. True if there are none.
    fn accept(&mut self, problems: Vec<Problem>) -> bool {
        let blocking: Vec<_> = problems
            .into_iter()
            .filter(|p| !(self.force && p.kind.can_force()))
            .collect();
        let clear = blocking.is_empty();
        self.plan.skipped.extend(blocking);
        clear
    }

    /// For commands where leaving something out is acceptable if reported.
    pub fn finish(mut self) -> Plan {
        for item in &self.plan.items {
            // Taking a skill away from the agents is always allowed.
            let writes = !matches!(item.action, Action::Unchanged | Action::Disable);
            if let Some(entry) = item.after.as_ref().filter(|_| writes) {
                let violations = self.policies.check(entry, &item.findings);
                self.plan.violations.extend(violations);
            }
        }
        self.plan
    }

    /// For commands that must do everything or nothing.
    pub fn finish_strict(self) -> Result<Plan, EngineError> {
        if self.plan.skipped.is_empty() {
            Ok(self.finish())
        } else {
            Err(EngineError::Problems(self.plan.skipped))
        }
    }
}

fn target(dir: &str, path: PathBuf) -> TargetPlan {
    TargetPlan {
        dir: dir.into(),
        path,
        writes: true,
    }
}

fn simple_item(
    name: &str,
    action: Action,
    before: Option<LockEntry>,
    after: Option<LockEntry>,
    targets: Vec<TargetPlan>,
) -> PlanItem {
    PlanItem {
        name: name.into(),
        action,
        before,
        after,
        targets,
        files: FileChanges::default(),
        findings: Vec::new(),
        new_findings: 0,
        issues: Vec::new(),
    }
}

fn compare(old: Option<&FileSet>, new: &FileSet) -> FileChanges {
    let mut changes = FileChanges::default();
    for (path, entry) in new.iter() {
        match old.and_then(|old| old.get(path)) {
            None => changes.added.push(path.into()),
            Some(before) if before.bytes != entry.bytes => changes.changed.push(path.into()),
            Some(_) => {}
        }
    }
    if let Some(old) = old {
        changes.removed = old
            .iter()
            .filter(|(path, _)| new.get(path).is_none())
            .map(|(path, _)| path.into())
            .collect();
    }
    changes
}

impl Plan {
    pub fn is_empty(&self) -> bool {
        self.changes.is_empty() && self.links.is_empty() && self.before == self.after
    }

    /// What a policy forbids. Nothing overrides this.
    pub fn refused(&self) -> Vec<Violation> {
        let refused = self
            .violations
            .iter()
            .filter(|violation| violation.enforced);
        refused.cloned().collect()
    }

    /// The change that this plan undoes, if that is what it does.
    pub fn undoes(&self) -> Option<u64> {
        self.undoes
    }

    /// Takes a skill that is new in the plan out of it again.
    pub(crate) fn leave_out(&mut self, name: &str) {
        self.items.retain(|item| item.name != name);
        self.changes.retain(|planned| planned.change.name != name);
        self.after.skills.remove(name);
        let skill = Subject::Skill(name.into());
        self.violations
            .retain(|violation| violation.subject != skill);
    }

    /// Names of skills with a critical finding that would be written.
    pub fn critical(&self) -> Vec<String> {
        self.items
            .iter()
            .filter(|item| item.action != Action::Unchanged)
            .filter(|item| {
                item.findings
                    .iter()
                    .any(|f| f.severity == Severity::Critical)
            })
            .map(|item| item.name.clone())
            .collect()
    }

    /// The skills that will need `name`.
    pub fn needed_by(&self, name: &str) -> Vec<String> {
        let reasons = self.after.reasons(name).into_iter();
        reasons.filter_map(|mut reason| reason.path.pop()).collect()
    }

    /// The files `name` would have, if any are to be written.
    pub fn contents(&self, name: &str) -> Option<&FileSet> {
        let mut changes = self.changes.iter().map(|planned| &planned.change);
        changes.find(|change| change.name == name)?.new.as_ref()
    }

    /// Carries out the plan and returns the number of the change in history.
    pub fn apply(self, context: &ScopeContext, allow_critical: bool) -> Result<u64, EngineError> {
        let critical = self.critical();
        if !allow_critical && !critical.is_empty() {
            return Err(EngineError::Blocked(critical));
        }
        let refused = self.refused();
        if !refused.is_empty() {
            return Err(EngineError::NotAllowed(refused));
        }
        let _guard = context.acquire()?;
        transaction::recover(context)?;
        if context.lockfile()? != self.before {
            return Err(EngineError::Stale("the lockfile".into()));
        }
        for planned in &self.changes {
            let path = &planned.change.path;
            let now = match read_folder(path) {
                Folder::Absent => None,
                Folder::Files(files) => Some(files.checksum()),
                Folder::Link | Folder::Unreadable(_) => Some(String::new()),
            };
            if now != planned.expected {
                return Err(EngineError::Stale(display_path(path)));
            }
        }
        let changes = self
            .changes
            .into_iter()
            .map(|planned| planned.change)
            .collect();
        let id = transaction::run(context, &self.command, changes, &self.after)?;
        let links: Vec<_> = self.links.into_iter().map(|(_, path)| path).collect();
        links::put_away(context, id, &links);
        if let Some(id) = self.undoes {
            links::put_back(context, id);
        }
        // After the lockfile: a manifest that lags behind is reported by the
        // next `install`, while one that is ahead would install something new.
        context.update_manifest(&self.before, &self.after)?;
        Ok(id)
    }
}

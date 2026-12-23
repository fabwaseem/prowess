// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Looking into skills: what is in them, what is wrong with them, and what an
//! update would change.

use crate::accepted::skill_findings;
use crate::desk::{Answer, Desk, display, say};
use crate::view::{Details, DiffLine, FileRow, FindingView, Health, Rules, Scanned, Trait, Update};
use prowess_audit::audit;
use prowess_core::{FileSet, Limits, SKILL_FILE, Skill, quality};
use prowess_engine::{Accepted, LockEntry, ScopeContext};
use similar::{ChangeTag, TextDiff};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const LONGEST_FILE: usize = 200_000;
/// How long what was looked at counts as the newest. Installing asks again.
const FRESH: Duration = Duration::from_secs(10 * 60);
const MOST_SEEN: usize = 50;
/// Larger ones are read from the disk again, to save memory.
const LARGEST_SEEN: u64 = 5 * 1024 * 1024;
/// Unchanged lines around each difference.
const CONTEXT: usize = 3;

/// What was looked at lately, so that looking again needs no network.
#[derive(Default)]
pub(crate) struct Seen {
    /// The newest commit of a source.
    commits: HashMap<String, (Instant, String)>,
    /// By source and path.
    skills: HashMap<(String, String), (Instant, FileSet)>,
}

impl Seen {
    fn forget_old(&mut self) {
        self.commits.retain(|_, (time, _)| time.elapsed() < FRESH);
        self.skills.retain(|_, (time, _)| time.elapsed() < FRESH);
    }
}

impl Desk {
    /// The first folder of every skill that has one.
    fn folders(&self, context: &ScopeContext) -> Answer<BTreeMap<String, PathBuf>> {
        let inventory = context.inventory().map_err(say)?;
        let env = self.engine.environment();
        let mut folders = BTreeMap::new();
        for skill in inventory.installed {
            let entry = skill.entry;
            let paths = entry.targets.iter().map(|dir| {
                let skills = env.resolve(context.scope, &context.base, dir);
                skills.join(&entry.name)
            });
            if let Some(path) = paths.into_iter().find(|path| path.is_dir()) {
                folders.insert(entry.name, path);
            }
        }
        for skill in inventory.unmanaged {
            folders.entry(skill.name).or_insert(skill.path);
        }
        Ok(folders)
    }

    /// The folder of one skill, for the file manager.
    pub fn folder(&self, name: &str) -> Answer<PathBuf> {
        let mut folders = self.folders(&self.context()?)?;
        folders
            .remove(name)
            .ok_or_else(|| format!("{name} has no folder here"))
    }

    pub fn details(&self, name: &str) -> Answer<Details> {
        let context = self.context()?;
        let lock = context.lockfile().map_err(say)?;
        let entry = lock.skills.get(name);
        match self.folders(&context)?.remove(name) {
            Some(folder) => {
                let found = self.look_into(name, &folder, &self.accepted()?)?;
                Ok(Details {
                    folder: Some(display(&folder)),
                    ..found.of(entry)
                })
            }
            // Its files are put away, but the rest is still known.
            None if entry.is_some() => Ok(describe(&FileSet::new(), Vec::new()).of(entry)),
            None => Err(format!("{name} is not installed")),
        }
    }

    /// One file of a skill. `path` is looked up among the skill's own files,
    /// so it cannot lead anywhere else.
    pub fn read_file(&self, name: &str, path: &str) -> Answer<String> {
        let folder = self.folder(name)?;
        let found = self.look_into(name, &folder, &Accepted::new())?;
        // What is not in this list may lead anywhere.
        let row = found.files.iter().find(|row| row.path == path);
        let row = row.ok_or("this file is not part of the skill")?;
        if row.bytes > LONGEST_FILE as u64 {
            return Err("this file is too long to show here".into());
        }
        shown(&std::fs::read(folder.join(path)).map_err(|error| error.to_string())?)
    }

    /// What is in the folder of a skill. Only read if something changed.
    fn look_into(&self, name: &str, folder: &Path, accepted: &Accepted) -> Answer<Details> {
        let look = || {
            let files = read(folder)?;
            let findings = skill_findings(name, &files, accepted);
            Ok::<_, String>(describe(&files, findings))
        };
        let mut found = self.engine.fact(folder, "details", look)?;
        for finding in &mut found.findings {
            finding.accepted = finding.id.as_ref().is_some_and(|id| accepted.contains(id));
        }
        Ok(found)
    }

    /// A skill at its source, before anything is installed.
    pub fn inspect(&self, source: &str, path: &str) -> Answer<Details> {
        let place = (source.to_string(), path.to_string());
        let (seen, commit) = {
            let mut state = self.state();
            state.seen.forget_old();
            let seen = state
                .seen
                .skills
                .get(&place)
                .map(|(_, files)| files.clone());
            let commit = state.seen.commits.get(source).map(|(_, id)| id.clone());
            (seen, commit)
        };
        let files = match seen {
            Some(files) => files,
            None => {
                let spec = self.spec(source)?;
                let found = self.engine.look(&spec, path, commit.as_deref());
                let found = found.map_err(say)?;
                // Only a commit stays the same. A folder is read each time.
                if let Some(revision) = found.revision {
                    let now = Instant::now();
                    let seen = &mut self.state().seen;
                    // The time of the question counts, not that of its reuse.
                    let commit = (now, revision);
                    seen.commits.entry(source.into()).or_insert(commit);
                    if seen.skills.len() < MOST_SEEN && found.files.total_bytes() < LARGEST_SEEN {
                        seen.skills.insert(place, (now, found.files.clone()));
                    }
                }
                found.files
            }
        };
        let details = describe(&files, signs(&files));
        self.state().inspected = Some(files);
        Ok(details)
    }

    /// The instructions of a skill, before [`Desk::inspect`] has all of it.
    pub fn glance(&self, source: &str, path: &str) -> Answer<Option<String>> {
        let bytes = self.engine.glance(&self.spec(source)?, path);
        let text = bytes.and_then(|bytes| String::from_utf8(bytes).ok());
        Ok(text
            .filter(|text| text.len() <= LONGEST_FILE)
            .map(|text| visible(&text)))
    }

    /// One file of the skill that was inspected last.
    pub fn read_inspected(&self, path: &str) -> Answer<String> {
        let state = self.state();
        let files = state.inspected.as_ref();
        text(files.ok_or("open the skill again")?, path)
    }

    /// For the next start. Without it everything is only read again.
    pub(crate) fn keep_facts(&self) {
        if let Err(error) = self.engine.save_facts() {
            eprintln!("could not keep what was found out: {error}");
        }
    }

    /// Reads and checks every skill that is not as it was.
    pub fn scan(&self) -> Answer<Vec<Scanned>> {
        let folders: Vec<_> = self.folders(&self.context()?)?.into_iter().collect();
        let accepted = self.accepted()?;
        let check = |(name, folder): &(String, PathBuf)| {
            let found = self.look_into(name, folder, &accepted);
            let problem = found.as_ref().err().cloned();
            let found = found.unwrap_or_default();
            Scanned {
                name: name.clone(),
                description: found.description,
                files: found.files.len() as u32,
                bytes: found.files.iter().map(|file| file.bytes).sum(),
                findings: found.findings,
                problem,
            }
        };
        let workers = std::thread::available_parallelism().map_or(1, |n| n.get().min(8));
        let share = folders.len().div_ceil(workers).max(1);
        let found = std::thread::scope(|scope| {
            let parts: Vec<_> = folders
                .chunks(share)
                .map(|part| scope.spawn(|| part.iter().map(&check).collect::<Vec<_>>()))
                .collect();
            parts
                .into_iter()
                .flat_map(|part| part.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
                .collect()
        });
        self.keep_facts();
        Ok(found)
    }

    /// What the waiting plan would change in one file of an installed skill.
    pub fn compare(&self, id: u32, name: &str, path: &str) -> Answer<Vec<DiffLine>> {
        let old = read(&self.folder(name)?)?;
        let state = self.state();
        let plan = state
            .pending
            .as_ref()
            .filter(|(pending, ..)| *pending == id);
        let (_, plan, _) = plan.ok_or("this plan is no longer current; make a new one")?;
        let new = plan.contents(name).ok_or("this skill gets no new files")?;
        let side = |files: &FileSet| match files.get(path) {
            Some(_) => text(files, path),
            None => Ok(String::new()),
        };
        Ok(difference(&side(&old)?, &side(new)?))
    }

    /// What the authors of an update say about it.
    pub fn news(&self, id: u32, name: &str) -> Answer<Vec<String>> {
        let item = {
            let state = self.state();
            let pending = state.pending.as_ref();
            let (_, plan, _) = pending
                .filter(|(pending, ..)| *pending == id)
                .ok_or("this plan is no longer current; make a new one")?;
            plan.items.iter().find(|item| item.name == name).cloned()
        };
        let titles = item.map(|item| self.engine.news(&item));
        let titles = titles.unwrap_or_default().into_iter();
        Ok(titles.map(|title| visible(&title)).collect())
    }

    /// Asks the sources what is new. Changes nothing.
    pub fn updates(&self) -> Answer<Vec<Update>> {
        let context = self.context()?;
        let ask = || self.engine.check_updates(&context, &[]).map_err(say);
        let checks = self.stoppable(ask)?;
        Ok(checks.iter().filter_map(Update::new).collect())
    }

    pub fn rules(&self) -> Answer<Rules> {
        let context = self.context()?;
        let policies = context.policies().map_err(say)?;
        let mut broken = Vec::new();
        if !policies.is_empty() {
            let folders = self.folders(&context)?;
            for entry in context.lockfile().map_err(say)?.skills.values() {
                // Nothing to read is nothing found; Health tells about it.
                let findings = match folders.get(&entry.name) {
                    Some(folder) => audit(&read(folder)?),
                    None => Vec::new(),
                };
                let found = policies.check(entry, &findings);
                broken.extend(found.iter().map(ToString::to_string));
            }
        }
        let servers = self.engine.server_violations(&context).map_err(say)?;
        broken.extend(servers.iter().map(ToString::to_string));
        Ok(Rules {
            active: !policies.is_empty(),
            broken,
        })
    }

    fn all_contexts(&self) -> Answer<Vec<ScopeContext>> {
        let mut contexts = vec![self.engine.user()];
        if self.state().project.is_some() {
            contexts.push(self.context()?);
        }
        Ok(contexts)
    }

    /// Only a link that leads nowhere, in a folder for skills.
    pub fn delete_link(&self, path: &Path) -> Answer<()> {
        let contexts = self.all_contexts()?;
        let _changing = self.no_changes();
        self.engine.delete_dead_link(&contexts, path).map_err(say)
    }

    /// What helps to understand a bug, without anything private.
    pub fn report(&self, version: &str) -> Answer<String> {
        let program = format!("Prowess {version}, desktop app");
        Ok(self.engine.report(&self.all_contexts()?, &program))
    }

    pub fn health(&self) -> Answer<Vec<Health>> {
        let checks = self.engine.doctor(&self.all_contexts()?);
        Ok(checks.iter().map(Health::from).collect())
    }
}

fn read(folder: &Path) -> Answer<FileSet> {
    FileSet::from_dir(folder, &Limits::default()).map_err(|error| error.to_string())
}

fn text(files: &FileSet, path: &str) -> Answer<String> {
    let file = files
        .get(path)
        .ok_or("this file is not part of the skill")?;
    shown(&file.bytes)
}

fn shown(bytes: &[u8]) -> Answer<String> {
    let text = std::str::from_utf8(bytes).map_err(|_| "this is not a text file")?;
    if text.len() > LONGEST_FILE {
        return Err("this file is too long to show here".into());
    }
    Ok(visible(text))
}

fn signs(files: &FileSet) -> Vec<FindingView> {
    audit(files).iter().map(FindingView::from).collect()
}

impl Details {
    /// With what is known about how it was installed.
    fn of(self, entry: Option<&LockEntry>) -> Self {
        Self {
            follows: entry.and_then(|entry| entry.requested.clone()),
            commit: entry.and_then(|entry| entry.revision.clone()),
            ..self
        }
    }
}

fn describe(files: &FileSet, findings: Vec<FindingView>) -> Details {
    let file = files.get(SKILL_FILE);
    let skill = file.and_then(|file| Skill::parse(&file.bytes).ok());
    let field = |key: &str| {
        let value = skill.as_ref().and_then(|skill| skill.text_field(key));
        value.map(|value| visible(&value))
    };
    Details {
        description: skill.as_ref().map(|skill| visible(&skill.description)),
        license: field("license"),
        requires: field("compatibility"),
        allowed_tools: field("allowed-tools"),
        follows: None,
        commit: None,
        folder: None,
        files: files
            .iter()
            .map(|(path, file)| FileRow {
                path: path.into(),
                bytes: file.bytes.len() as u64,
            })
            .collect(),
        findings,
        quality: quality(files, None)
            .into_iter()
            .map(|one| Trait {
                good: one.good,
                text: one.text.into(),
            })
            .collect(),
    }
}

pub(crate) fn difference(old: &str, new: &str) -> Vec<DiffLine> {
    let diff = TextDiff::from_lines(old, new);
    let mut lines = Vec::new();
    for group in diff.grouped_ops(CONTEXT) {
        if !lines.is_empty() {
            lines.push(DiffLine::gap());
        }
        for change in group.iter().flat_map(|op| diff.iter_changes(op)) {
            lines.push(DiffLine {
                kind: match change.tag() {
                    ChangeTag::Equal => "same",
                    ChangeTag::Insert => "added",
                    ChangeTag::Delete => "removed",
                }
                .into(),
                line: change
                    .new_index()
                    .or(change.old_index())
                    .map(|n| n as u32 + 1),
                text: change.value().trim_end_matches(['\r', '\n']).into(),
            });
        }
    }
    lines
}

/// Shows what a skill's author could have hidden: characters that take no
/// space or change the order of the text.
pub(crate) fn visible(text: &str) -> String {
    let mut shown = String::with_capacity(text.len());
    for c in text.chars() {
        let hidden = matches!(c,
            '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{e0000}'..='\u{e0fff}');
        if hidden || (c.is_control() && !matches!(c, '\n' | '\r' | '\t')) {
            shown += &format!("[U+{:04X}]", c as u32);
        } else {
            shown.push(c);
        }
    }
    shown
}

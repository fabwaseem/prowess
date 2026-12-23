//! Looking into skills: what is in them, what is wrong with them, and what an
//! update would change.

use crate::accepted::skill_findings;
use crate::desk::{Answer, Desk, display, say};
use crate::view::{Details, DiffLine, FileRow, FindingView, Health, Rules, Scanned, Update};
use prowess_audit::audit;
use prowess_core::{FileSet, Limits, SKILL_FILE, Skill};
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
                let files = read(&folder)?;
                let findings = skill_findings(name, &files, &self.accepted()?);
                Ok(describe(&files, findings, entry, Some(display(&folder))))
            }
            // Its files are put away, but the rest is still known.
            None if entry.is_some() => Ok(describe(&FileSet::new(), Vec::new(), entry, None)),
            None => Err(format!("{name} is not installed")),
        }
    }

    /// One file of a skill. `path` is looked up among the skill's own files,
    /// so it cannot lead anywhere else.
    pub fn read_file(&self, name: &str, path: &str) -> Answer<String> {
        text(&read(&self.folder(name)?)?, path)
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
        let details = describe(&files, signs(&files), None, None);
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

    /// Reads and checks every skill.
    pub fn scan(&self) -> Answer<Vec<Scanned>> {
        let folders: Vec<_> = self.folders(&self.context()?)?.into_iter().collect();
        let accepted = self.accepted()?;
        let check = |skill: &(String, PathBuf)| check(skill, &accepted);
        let workers = std::thread::available_parallelism().map_or(1, |n| n.get().min(8));
        let share = folders.len().div_ceil(workers).max(1);
        Ok(std::thread::scope(|scope| {
            let parts: Vec<_> = folders
                .chunks(share)
                .map(|part| scope.spawn(|| part.iter().map(&check).collect::<Vec<_>>()))
                .collect();
            parts
                .into_iter()
                .flat_map(|part| part.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
                .collect()
        }))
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

    /// Asks the sources what is new. Changes nothing.
    pub fn updates(&self) -> Answer<Vec<Update>> {
        let context = self.context()?;
        let checks = self.engine.check_updates(&context, &[]).map_err(say)?;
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
    let text = std::str::from_utf8(&file.bytes).map_err(|_| "this is not a text file")?;
    if text.len() > LONGEST_FILE {
        return Err("this file is too long to show here".into());
    }
    Ok(visible(text))
}

fn signs(files: &FileSet) -> Vec<FindingView> {
    audit(files).iter().map(FindingView::from).collect()
}

fn describe(
    files: &FileSet,
    findings: Vec<FindingView>,
    entry: Option<&LockEntry>,
    folder: Option<String>,
) -> Details {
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
        follows: entry.and_then(|entry| entry.requested.clone()),
        commit: entry.and_then(|entry| entry.revision.clone()),
        folder,
        files: files
            .iter()
            .map(|(path, file)| FileRow {
                path: path.into(),
                bytes: file.bytes.len() as u64,
            })
            .collect(),
        findings,
    }
}

fn check((name, folder): &(String, PathBuf), accepted: &Accepted) -> Scanned {
    let read = read(folder);
    let problem = read.as_ref().err().cloned();
    let files = read.unwrap_or_default();
    let skill = files.get(SKILL_FILE);
    let skill = skill.and_then(|file| Skill::parse(&file.bytes).ok());
    Scanned {
        name: name.clone(),
        description: skill.map(|skill| visible(&skill.description)),
        files: files.len() as u32,
        bytes: files.total_bytes(),
        findings: skill_findings(name, &files, accepted),
        problem,
    }
}

fn difference(old: &str, new: &str) -> Vec<DiffLine> {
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

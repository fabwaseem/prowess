// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Files with instructions for the agents, such as `AGENTS.md`: which there
//! are, which agent reads which, and changes that can be undone.

use crate::context::{Engine, ScopeContext};
use crate::error::{EngineError, IoContext};
use crate::fsx::{private, write_as, write_atomic};
use crate::plan::display_path;
use prowess_agents::{Agent, GUIDES, Guide, Scope, guide};
use prowess_core::sha256_hex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Larger ones are listed, but not opened.
const MOST_BYTES: u64 = 1024 * 1024;
const MOST_RULES: usize = 200;
const DEEPEST: usize = 4;
const KEEP: usize = 20;

#[derive(Debug, Clone, Serialize)]
pub struct InstructionFile {
    /// From the project or the home folder on, with `/`.
    pub name: String,
    pub path: PathBuf,
    pub bytes: u64,
    /// `None` if it is too large to be read here.
    pub checksum: Option<String>,
    /// Agents on this computer that read it by themselves.
    pub readers: Vec<&'static str>,
    /// Agents that would, but another file comes first for them.
    pub passed_over: Vec<&'static str>,
    /// Agents that cut it, because it is longer than they allow.
    pub too_long_for: Vec<&'static str>,
    /// One of many in a folder of rules. It may be only for certain files.
    pub rule: bool,
}

/// One agent on this computer, and what it knows from files.
#[derive(Debug, Clone, Serialize)]
pub struct Instructed {
    pub agent: &'static str,
    pub reads: Vec<String>,
    /// Where instructions for it belong, if there is one place.
    pub main: Option<String>,
    pub note: Option<&'static str>,
    pub reference: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct Instructions {
    pub files: Vec<InstructionFile>,
    pub agents: Vec<Instructed>,
}

#[derive(Debug, Clone, Serialize)]
pub struct InstructionText {
    pub name: String,
    pub path: PathBuf,
    /// Empty if there is no such file yet.
    pub text: String,
    pub checksum: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ShareKind {
    /// A new file that only names the other one.
    Refer,
    /// A line at the start of a file that is there.
    Add,
    /// The agent cannot be sent to another file, so it gets the same text.
    Copy,
}

#[derive(Debug, Clone, Serialize)]
pub struct Share {
    pub agent: &'static str,
    pub name: String,
    pub path: PathBuf,
    pub kind: ShareKind,
}

/// What would be written so that more agents know the same.
#[derive(Debug, Serialize)]
pub struct SharePlan {
    pub from: String,
    pub shares: Vec<Share>,
    /// Agents that read it already.
    pub fine: Vec<&'static str>,
    /// The agent, and why nothing is done for it.
    pub left: Vec<(&'static str, String)>,
    #[serde(skip)]
    writes: Vec<Write>,
}

/// One earlier change.
#[derive(Debug, Clone, Serialize)]
pub struct InstructionChange {
    pub id: u64,
    /// Seconds since 1970.
    pub time: u64,
    pub files: Vec<String>,
}

#[derive(Debug, Clone)]
struct Write {
    path: PathBuf,
    before: Option<String>,
    after: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Kept {
    id: u64,
    time: u64,
    /// `None` if there was no such file.
    files: Vec<(PathBuf, Option<String>)>,
}

fn checksum(text: &str) -> String {
    sha256_hex(text.as_bytes())
}

/// The file that people mean by "the instructions of this agent".
fn main_name(guide: &Guide, scope: Scope) -> Option<&'static str> {
    let special = |name: &&str| {
        name.contains("override") || name.contains("local") || name.ends_with("SOUL.md")
    };
    let mut names = guide.names(scope).filter(|name| !special(name));
    let first = names.next()?;
    let usual = |name: &&str| name.ends_with("AGENTS.md");
    // Claude Code reads AGENTS.md only as long as it has none of its own.
    let is_own = guide.instead.iter().any(usual);
    let other = names.find(usual).filter(|_| !is_own && !usual(&first));
    Some(other.unwrap_or(first))
}

fn is_rule(name: &str) -> bool {
    [".md", ".mdc", ".txt"]
        .iter()
        .any(|end| name.ends_with(end))
}

/// Files below a folder of rules, by their path in it.
fn rules_in(folder: &Path) -> Vec<(String, PathBuf)> {
    let mut found = Vec::new();
    let mut pending = vec![(folder.to_path_buf(), String::new(), 0)];
    while let Some((folder, before, depth)) = pending.pop() {
        for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            let rel = format!("{before}{name}");
            match entry.file_type() {
                Ok(kind) if kind.is_dir() && depth < DEEPEST => {
                    pending.push((entry.path(), format!("{rel}/"), depth + 1));
                }
                Ok(kind) if kind.is_file() && is_rule(&name) => found.push((rel, entry.path())),
                _ => {}
            }
            if found.len() >= MOST_RULES {
                return found;
            }
        }
    }
    found
}

impl ScopeContext {
    fn guides<'a>(
        &'a self,
        agents: &'a [&'static Agent],
    ) -> impl Iterator<Item = &'static Guide> + 'a {
        agents.iter().filter_map(|agent| guide(agent.id))
    }

    fn guided(&self, guide: &Guide, name: &str) -> PathBuf {
        guide.place(&self.env, self.scope, &self.base, name)
    }

    /// The real file behind a link, which may not lead out of a project: a
    /// project from the internet could point at any file of the user.
    fn behind(&self, path: &Path) -> Result<PathBuf, EngineError> {
        let real = match fs::canonicalize(path) {
            Ok(real) => real,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                // It may be a link to nothing, which writing would follow.
                if crate::fsx::is_link(path) {
                    return Err(EngineError::OutsideProject(display_path(path)));
                }
                return Ok(path.into());
            }
            Err(error) => return Err(error).at("read", path),
        };
        if self.scope == Scope::Project {
            let base = fs::canonicalize(&self.base).at("read", &self.base)?;
            if !real.starts_with(base) {
                return Err(EngineError::OutsideProject(display_path(path)));
            }
        }
        Ok(real)
    }

    fn read_text(&self, path: &Path) -> Result<Option<String>, EngineError> {
        let real = self.behind(path)?;
        match fs::metadata(&real) {
            Ok(meta) if meta.len() > MOST_BYTES => {
                Err(std::io::Error::other("it is larger than 1 MB")).at("read", path)
            }
            Ok(_) => fs::read_to_string(&real).map(Some).at("read", path),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error).at("read", path),
        }
    }
}

impl Engine {
    /// What there is, for the agents on this computer.
    pub fn instructions(&self, context: &ScopeContext) -> Instructions {
        let agents = self.detected_agents();
        let mut files: BTreeMap<PathBuf, InstructionFile> = BTreeMap::new();
        let mut instructed = Vec::new();
        let mut note = |path: PathBuf, name: String, rule: bool, guide: &Guide, reads: bool| {
            let file = files.entry(path.clone()).or_insert_with(|| {
                let bytes = fs::metadata(&path).map_or(0, |meta| meta.len());
                let text = context.read_text(&path).ok().flatten();
                InstructionFile {
                    name,
                    path,
                    bytes,
                    checksum: text.map(|text| checksum(&text)),
                    readers: Vec::new(),
                    passed_over: Vec::new(),
                    too_long_for: Vec::new(),
                    rule,
                }
            });
            if !reads {
                file.passed_over.push(guide.agent);
            } else if !file.readers.contains(&guide.agent) {
                file.readers.push(guide.agent);
                if !rule && guide.limit.is_some_and(|most| file.bytes > most) {
                    file.too_long_for.push(guide.agent);
                }
            }
        };
        for guide in context.guides(&agents) {
            let is_there = |name: &str| context.guided(guide, name).is_file();
            let reads = guide.reads(context.scope, is_there);
            for name in guide.names(context.scope).filter(|name| is_there(name)) {
                let path = context.guided(guide, name);
                note(path, name.into(), false, guide, reads.contains(&name));
            }
            let mut names: Vec<String> = reads.iter().map(ToString::to_string).collect();
            for folder in guide.rules(context.scope) {
                for (rel, path) in rules_in(&context.guided(guide, folder)) {
                    let name = format!("{folder}/{rel}");
                    names.push(name.clone());
                    note(path, name, true, guide, true);
                }
            }
            instructed.push(Instructed {
                agent: guide.agent,
                reads: names,
                main: main_name(guide, context.scope).map(String::from),
                note: guide.note,
                reference: guide.reference,
            });
        }
        let mut files: Vec<_> = files.into_values().collect();
        files.sort_by(|a, b| (a.rule, &a.name).cmp(&(b.rule, &b.name)));
        Instructions {
            files,
            agents: instructed,
        }
    }

    /// Only a file that some agent reads, so that nobody can name any other
    /// file of the computer.
    fn instruction_path(
        &self,
        context: &ScopeContext,
        name: &str,
    ) -> Result<(String, PathBuf), EngineError> {
        let name = name.trim().replace('\\', "/");
        let name = name.strip_prefix("./").unwrap_or(&name);
        for guide in GUIDES {
            if let Some(known) = guide.names(context.scope).find(|known| *known == name) {
                return Ok((known.into(), context.guided(guide, known)));
            }
        }
        let mut files = self.instructions(context).files.into_iter();
        files
            .find(|file| file.name == name)
            .map(|file| (file.name, file.path))
            .ok_or_else(|| EngineError::NoInstructions(name.into()))
    }

    pub fn instruction_text(
        &self,
        context: &ScopeContext,
        name: &str,
    ) -> Result<InstructionText, EngineError> {
        let (name, path) = self.instruction_path(context, name)?;
        let text = context.read_text(&path)?;
        Ok(InstructionText {
            name,
            checksum: text.as_deref().map(checksum),
            path,
            text: text.unwrap_or_default(),
        })
    }

    /// Writes one file, and those of `also` that had the same text until now.
    /// `seen` is the checksum of the text that was changed, or `None` for a
    /// new file. If it is another one by now, nothing is written.
    pub fn save_instructions(
        &self,
        context: &ScopeContext,
        name: &str,
        text: &str,
        seen: Option<&str>,
        also: &[String],
    ) -> Result<(), EngineError> {
        let mut writes = Vec::new();
        for name in std::iter::once(name).chain(also.iter().map(String::as_str)) {
            let (name, path) = self.instruction_path(context, name)?;
            let before = context.read_text(&path)?;
            if before.as_deref().map(checksum).as_deref() != seen {
                return Err(EngineError::InstructionsChanged(name));
            }
            // An editor in a window knows only one kind of line end.
            let windows = before.as_deref().is_some_and(|text| text.contains("\r\n"));
            let after = if windows && !text.contains("\r\n") {
                text.replace('\n', "\r\n")
            } else {
                text.into()
            };
            if before.as_ref() != Some(&after) {
                writes.push(Write {
                    path,
                    before,
                    after: Some(after),
                });
            }
        }
        self.write_instructions(context, &writes)
    }

    /// How the agents could all know what is in one file. A file that says
    /// something else is never replaced.
    pub fn plan_share_instructions(
        &self,
        context: &ScopeContext,
        name: &str,
        to: &[&'static Agent],
    ) -> Result<SharePlan, EngineError> {
        let (from, source) = self.instruction_path(context, name)?;
        let text = context.read_text(&source)?;
        let text = text.ok_or_else(|| EngineError::NoInstructions(from.clone()))?;
        let mut plan = SharePlan {
            from: from.clone(),
            shares: Vec::new(),
            fine: Vec::new(),
            left: Vec::new(),
            writes: Vec::new(),
        };
        for agent in to {
            let mut leave = |why: String| plan.left.push((agent.id, why));
            let Some(guide) = guide(agent.id) else {
                leave("it reads no file with instructions".into());
                continue;
            };
            let place = |name: &str| context.guided(guide, name);
            let reads = guide.reads(context.scope, |name| place(name).is_file());
            let same = |name: &&str| {
                place(name) == source
                    || context.read_text(&place(name)).is_ok_and(|other| {
                        let other = other.unwrap_or_default();
                        other == text || refers(&other, &from)
                    })
            };
            if reads.iter().any(same) {
                plan.fine.push(agent.id);
                continue;
            }
            let Some(main) = main_name(guide, context.scope) else {
                leave("it has no such file for this place".into());
                continue;
            };
            let path = place(main);
            // Only within a project is the way from one file to the other the
            // same for everybody.
            let refer = guide.import.is_some() && context.scope == Scope::Project;
            let line = format!("@{}", way(main, &from));
            let before = match context.read_text(&path) {
                Ok(before) => before,
                Err(error) => {
                    leave(error.to_string());
                    continue;
                }
            };
            let (kind, after) = match &before {
                None if refer => (ShareKind::Refer, format!("{line}\n")),
                None if reads.is_empty() => (ShareKind::Copy, text.clone()),
                None => {
                    leave(format!("it reads {} instead", reads.join(" and ")));
                    continue;
                }
                Some(own) if refer => {
                    let end = if own.contains("\r\n") { "\r\n" } else { "\n" };
                    (ShareKind::Add, format!("{line}{end}{end}{own}"))
                }
                Some(own) if own.trim().is_empty() => (ShareKind::Copy, text.clone()),
                Some(_) => {
                    leave(format!("{main} says something else"));
                    continue;
                }
            };
            plan.shares.push(Share {
                agent: agent.id,
                name: main.into(),
                path: path.clone(),
                kind,
            });
            // Two agents can have the same file.
            if !plan.writes.iter().any(|write| write.path == path) {
                plan.writes.push(Write {
                    path,
                    before,
                    after: Some(after),
                });
            }
        }
        Ok(plan)
    }

    pub fn share_instructions(
        &self,
        context: &ScopeContext,
        plan: &SharePlan,
    ) -> Result<(), EngineError> {
        self.write_instructions(context, &plan.writes)
    }

    /// Changes made with Prowess, the last one first.
    pub fn instruction_changes(
        &self,
        context: &ScopeContext,
    ) -> Result<Vec<InstructionChange>, EngineError> {
        let kept = read_kept(context)?.into_iter().rev();
        let shown = |path: &PathBuf| {
            let inside = path.strip_prefix(&context.base).unwrap_or(path);
            inside.display().to_string().replace('\\', "/")
        };
        Ok(kept
            .map(|one| InstructionChange {
                id: one.id,
                time: one.time,
                files: one.files.iter().map(|(path, _)| shown(path)).collect(),
            })
            .collect())
    }

    /// Puts back what was there before a change. That is a change as well, so
    /// what is there now is not lost.
    pub fn undo_instructions(&self, context: &ScopeContext, id: u64) -> Result<(), EngineError> {
        let mut kept = read_kept(context)?.into_iter();
        let one = kept.find(|one| one.id == id);
        let one = one.ok_or(EngineError::NoSuchChange(id))?;
        let mut writes = Vec::new();
        for (path, after) in one.files {
            let before = context.read_text(&path)?;
            if before != after {
                writes.push(Write {
                    path,
                    before,
                    after,
                });
            }
        }
        self.write_instructions(context, &writes)
    }

    /// All or nothing.
    fn write_instructions(
        &self,
        context: &ScopeContext,
        writes: &[Write],
    ) -> Result<(), EngineError> {
        if writes.is_empty() {
            return Ok(());
        }
        let _guard = context.acquire()?;
        for write in writes {
            if context.read_text(&write.path)? != write.before {
                return Err(EngineError::InstructionsChanged(display_path(&write.path)));
            }
        }
        let mut kept = read_kept(context)?;
        let time = SystemTime::now().duration_since(UNIX_EPOCH);
        kept.push(Kept {
            id: kept.last().map_or(1, |last| last.id + 1),
            time: time.map_or(0, |time| time.as_secs()),
            files: writes
                .iter()
                .map(|write| (write.path.clone(), write.before.clone()))
                .collect(),
        });
        kept.drain(..kept.len().saturating_sub(KEEP));
        let text = serde_json::to_vec(&kept).expect("a record can always be written");
        // First, so that nothing is overwritten that was not kept.
        write_as(&kept_path(context), &text, private())?;
        for (count, write) in writes.iter().enumerate() {
            if let Err(error) = put(context, &write.path, write.after.as_deref()) {
                for done in &writes[..count] {
                    // The first error is the one to report.
                    drop(put(context, &done.path, done.before.as_deref()));
                }
                return Err(error);
            }
        }
        Ok(())
    }
}

/// The way from the folder of one file to another, both by their names in the
/// project.
fn way(from: &str, to: &str) -> String {
    "../".repeat(from.matches('/').count()) + to
}

fn refers(text: &str, name: &str) -> bool {
    let is = |line: &str| line.trim().trim_start_matches(['@', '.', '/']) == name;
    text.lines()
        .any(|line| line.trim().starts_with('@') && is(line))
}

fn put(context: &ScopeContext, path: &Path, text: Option<&str>) -> Result<(), EngineError> {
    let real = context.behind(path)?;
    match text {
        Some(text) => {
            let folder = real.parent().unwrap_or(&real);
            fs::create_dir_all(folder).at("create", folder)?;
            let keep = fs::metadata(&real).ok().map(|meta| meta.permissions());
            match keep {
                Some(permissions) => write_as(&real, text.as_bytes(), Some(permissions)),
                None => write_atomic(&real, text.as_bytes()),
            }
        }
        None => match fs::remove_file(&real) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(error).at("delete", &real),
            _ => Ok(()),
        },
    }
}

fn kept_path(context: &ScopeContext) -> PathBuf {
    context.state.join("instructions.json")
}

fn read_kept(context: &ScopeContext) -> Result<Vec<Kept>, EngineError> {
    let path = kept_path(context);
    match fs::read(&path) {
        Ok(text) => serde_json::from_slice(&text)
            .map_err(std::io::Error::from)
            .at("understand", &path),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error).at("read", &path),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use prowess_agents::{Environment, find};

    struct World {
        dir: tempfile::TempDir,
        engine: Engine,
        project: ScopeContext,
    }

    impl World {
        /// A computer with Claude Code, Codex and Gemini CLI.
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let home = dir.path().join("home");
            for folder in ["home", "project/.git", "bin"] {
                fs::create_dir_all(dir.path().join(folder)).unwrap();
            }
            let end = if cfg!(windows) { ".exe" } else { "" };
            for program in ["claude", "codex", "gemini"] {
                let path = dir.path().join("bin").join(format!("{program}{end}"));
                fs::write(&path, "").unwrap();
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
                }
            }
            let env = Environment {
                home,
                path: vec![dir.path().join("bin")],
                ..Environment::default()
            };
            let engine = Engine::new(dir.path().join("state"), env);
            let project = engine.project(&dir.path().join("project")).unwrap();
            Self {
                dir,
                engine,
                project,
            }
        }

        fn write(&self, name: &str, text: &str) {
            let path = self.dir.path().join("project").join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }

        fn read(&self, name: &str) -> Option<String> {
            fs::read_to_string(self.dir.path().join("project").join(name)).ok()
        }
    }

    fn agents(ids: &[&str]) -> Vec<&'static Agent> {
        ids.iter().map(|id| find(id).unwrap()).collect()
    }

    #[test]
    fn it_is_known_who_reads_what() {
        let world = World::new();
        world.write("AGENTS.md", &"x".repeat(40_000));
        world.write("CLAUDE.md", "mine");
        world.write(".claude/rules/api/a.md", "rule");
        let found = world.engine.instructions(&world.project);
        let names: Vec<_> = found.files.iter().map(|file| file.name.as_str()).collect();
        assert_eq!(names, ["AGENTS.md", "CLAUDE.md", ".claude/rules/api/a.md"]);
        assert_eq!(found.files[0].readers, ["codex"]);
        assert_eq!(found.files[0].passed_over, ["claude-code"]);
        assert_eq!(found.files[0].too_long_for, ["codex"]);
        assert!(found.files[2].rule);
        let gemini = found.agents.iter().find(|one| one.agent == "gemini-cli");
        let gemini = gemini.unwrap();
        assert!(gemini.reads.is_empty());
        assert_eq!(gemini.main.as_deref(), Some("GEMINI.md"));
    }

    #[test]
    fn a_change_is_kept_and_can_be_undone() {
        let world = World::new();
        let (engine, project) = (&world.engine, &world.project);
        world.write("AGENTS.md", "one\r\ntwo\r\n");
        world.write("CLAUDE.md", "one\r\ntwo\r\n");
        let seen = engine.instruction_text(project, "AGENTS.md").unwrap();
        let also = ["CLAUDE.md".to_string()];
        let save = |text: &str, seen: Option<&str>| {
            engine.save_instructions(project, "AGENTS.md", text, seen, &also)
        };
        save("one\nthree\n", seen.checksum.as_deref()).unwrap();
        for name in ["AGENTS.md", "CLAUDE.md"] {
            assert_eq!(world.read(name).unwrap(), "one\r\nthree\r\n");
        }
        // Someone else was faster.
        let late = save("four", seen.checksum.as_deref());
        assert!(matches!(late, Err(EngineError::InstructionsChanged(_))));

        let changes = engine.instruction_changes(project).unwrap();
        assert_eq!(changes[0].files, ["AGENTS.md", "CLAUDE.md"]);
        engine.undo_instructions(project, changes[0].id).unwrap();
        assert_eq!(world.read("CLAUDE.md").unwrap(), "one\r\ntwo\r\n");

        // A new file goes away again.
        engine
            .save_instructions(project, "GEMINI.md", "new", None, &[])
            .unwrap();
        let id = engine.instruction_changes(project).unwrap()[0].id;
        engine.undo_instructions(project, id).unwrap();
        assert_eq!(world.read("GEMINI.md"), None);
        let other = engine.save_instructions(project, "../x.md", "new", None, &[]);
        assert!(matches!(other, Err(EngineError::NoInstructions(_))));
    }

    #[test]
    fn one_file_is_for_all_agents() {
        let world = World::new();
        let (engine, project) = (&world.engine, &world.project);
        world.write("AGENTS.md", "Use tabs.\n");
        world.write("CLAUDE.md", "Mine.\n");
        let all = agents(&["claude-code", "codex", "gemini-cli", "claude-desktop"]);
        let plan = engine
            .plan_share_instructions(project, "AGENTS.md", &all)
            .unwrap();
        let kinds: Vec<_> = plan
            .shares
            .iter()
            .map(|one| (one.agent, one.kind))
            .collect();
        let expected = [
            ("claude-code", ShareKind::Add),
            ("gemini-cli", ShareKind::Refer),
        ];
        assert_eq!(kinds, expected);
        assert_eq!(plan.fine, ["codex"]);
        assert_eq!(plan.left[0].0, "claude-desktop");
        engine.share_instructions(project, &plan).unwrap();
        assert_eq!(world.read("CLAUDE.md").unwrap(), "@AGENTS.md\n\nMine.\n");
        assert_eq!(world.read("GEMINI.md").unwrap(), "@AGENTS.md\n");
        let again = engine
            .plan_share_instructions(project, "AGENTS.md", &all)
            .unwrap();
        assert!(again.shares.is_empty(), "{again:?}");

        // For the user there is no way from one folder to the other.
        let user = engine.user();
        engine
            .save_instructions(&user, ".codex/AGENTS.md", "Be brief.", None, &[])
            .unwrap();
        let plan = engine
            .plan_share_instructions(&user, ".codex/AGENTS.md", &all)
            .unwrap();
        assert!(plan.shares.iter().all(|one| one.kind == ShareKind::Copy));
        engine.share_instructions(&user, &plan).unwrap();
        let copy = engine.instruction_text(&user, ".claude/CLAUDE.md").unwrap();
        assert_eq!(copy.text, "Be brief.");
    }

    #[cfg(unix)]
    #[test]
    fn a_link_does_not_lead_out_of_a_project() {
        let world = World::new();
        let secret = world.dir.path().join("home/secret");
        fs::write(&secret, "key").unwrap();
        let link = world.dir.path().join("project/CLAUDE.md");
        std::os::unix::fs::symlink(&secret, &link).unwrap();
        let (engine, project) = (&world.engine, &world.project);
        assert!(engine.instruction_text(project, "CLAUDE.md").is_err());
        assert!(
            engine
                .save_instructions(project, "CLAUDE.md", "x", None, &[])
                .is_err()
        );
        assert_eq!(engine.instructions(project).files[0].checksum, None);

        // One inside the project stays a link.
        fs::remove_file(&link).unwrap();
        world.write("AGENTS.md", "a");
        std::os::unix::fs::symlink("AGENTS.md", &link).unwrap();
        let seen = engine
            .instruction_text(project, "CLAUDE.md")
            .unwrap()
            .checksum;
        engine
            .save_instructions(project, "CLAUDE.md", "b", seen.as_deref(), &[])
            .unwrap();
        assert_eq!(world.read("AGENTS.md").unwrap(), "b");
        assert!(crate::fsx::is_link(&link));
    }
}

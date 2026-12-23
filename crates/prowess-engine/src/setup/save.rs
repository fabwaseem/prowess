// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Writing a setup.

use super::{FILE, INSTRUCTIONS, LOCK, OwnSkill, SKILLS, SavedServer, Setup};
use crate::context::{Engine, ScopeContext};
use crate::error::{EngineError, IoContext};
use crate::fsx::{exists, remove_tree, write_atomic};
use crate::inventory::TargetState;
use crate::lockfile::Lockfile;
use crate::ops::usable;
use crate::sets::Member;
use crate::wanted_plugins::Listed;
use prowess_agents::{AGENTS, Scope, find};
use prowess_core::{FileSet, Limits};
use prowess_plugins::Reach;
use prowess_servers::Link;
use prowess_source::{Archive, Origin, Snapshot};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// A key that has to be given again on the other computer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Missing {
    pub server: String,
    /// The environment variable that stands for it now.
    pub variable: String,
}

/// What got into the setup.
#[derive(Debug, Default, Serialize)]
pub struct SavedSetup {
    pub path: PathBuf,
    /// Skills, with those whose files are in it.
    pub skills: usize,
    /// Skills whose files were copied, because they exist only here.
    pub own: Vec<String>,
    pub servers: usize,
    pub plugins: usize,
    pub sets: usize,
    pub instructions: Vec<String>,
    pub keys: Vec<Missing>,
    /// What is not in it, and why.
    pub left: Vec<String>,
}

fn is_file(path: &Path) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let name = name.to_lowercase();
    name.ends_with(".tar.gz") || name.ends_with(".tgz")
}

impl Engine {
    /// Writes what the user account has into a folder, or into one file if
    /// `path` ends with `.tar.gz`. An earlier setup is replaced. Anything
    /// else that is there is not.
    pub fn save_setup(&self, path: &Path) -> Result<SavedSetup, EngineError> {
        self.save_part(path, None)
    }

    /// The same for one set of the user account and what is in it, to give to
    /// somebody else.
    pub fn share_set(&self, name: &str, path: &Path) -> Result<SavedSetup, EngineError> {
        let mut sets = self.sets(&self.user())?.into_iter();
        let set = sets.find(|set| set.name.to_lowercase() == name.trim().to_lowercase());
        let set = set.ok_or_else(|| EngineError::NoSuchSet(name.into()))?;
        let members = set.members.into_iter().map(|one| one.member).collect();
        self.save_part(path, Some((set.name, members)))
    }

    fn save_part(
        &self,
        path: &Path,
        only: Option<(String, BTreeSet<Member>)>,
    ) -> Result<SavedSetup, EngineError> {
        // Asked first: collecting it all can take a while.
        if is_file(path) {
            self.refuse_other_file(path)?;
        } else {
            refuse_other_folder(path)?;
        }
        let (files, mut saved) = self.collect_setup(only)?;
        saved.path = path.into();
        if is_file(path) {
            let archive = Archive::new("setup", "", &files).at("pack", path)?;
            write_atomic(path, &archive.bytes)?;
            return Ok(saved);
        }
        fs::create_dir_all(path).at("create", path)?;
        // Everything else there stays, such as `.git`.
        remove_tree(&path.join(SKILLS))?;
        remove_tree(&path.join(INSTRUCTIONS))?;
        for (rel, file) in files.iter().filter(|(rel, _)| *rel != FILE) {
            let target = path.join(rel);
            if let Some(folder) = target.parent() {
                fs::create_dir_all(folder).at("create", folder)?;
            }
            write_atomic(&target, &file.bytes)?;
            #[cfg(unix)]
            if file.executable {
                use std::os::unix::fs::PermissionsExt;
                let mode = fs::Permissions::from_mode(0o755);
                fs::set_permissions(&target, mode).at("change", &target)?;
            }
        }
        // Last, so that half a setup is not taken for one.
        if let Some(file) = files.get(FILE) {
            write_atomic(&path.join(FILE), &file.bytes)?;
        }
        Ok(saved)
    }

    fn refuse_other_file(&self, path: &Path) -> Result<(), EngineError> {
        if !exists(path) {
            return Ok(());
        }
        let snapshot = Snapshot::open_unlisted(&self.git, &Origin::Local(path.into()), None);
        let files = snapshot.and_then(|snapshot| snapshot.load_folder(""));
        if files.is_ok_and(|files| files.contains(FILE)) {
            Ok(())
        } else {
            Err(EngineError::Exists(path.into()))
        }
    }

    fn collect_setup(
        &self,
        only: Option<(String, BTreeSet<Member>)>,
    ) -> Result<(FileSet, SavedSetup), EngineError> {
        let context = self.user();
        let wanted = |member: Member| {
            let set = only.as_ref();
            set.is_none_or(|(_, members)| members.contains(&member))
        };
        let mut saved = SavedSetup::default();
        let mut files = FileSet::new();
        let mut setup = Setup {
            agents: self
                .detected_agents()
                .iter()
                .map(|agent| agent.id)
                .collect(),
            shared: only.is_some(),
            ..Setup::default()
        };
        let lock = self.collect_skills(&context, &mut setup, &mut files, &mut saved, &wanted)?;
        self.collect_servers(&context, &mut setup, &mut saved, &wanted);
        for plugin in self.plugins(&context).plugins {
            if plugin.reach != Reach::User || !plugin.can_remove() {
                continue;
            }
            let listed = Listed {
                agent: plugin.agent,
                id: plugin.id,
            };
            if !wanted(Member::Plugin {
                name: listed.id.clone(),
                agent: listed.agent.into(),
            }) {
                continue;
            }
            if !plugin.enabled {
                setup.plugins_off.push(listed.clone());
            }
            setup.plugins.push(listed);
        }
        for list in [&mut setup.plugins, &mut setup.plugins_off] {
            list.sort();
            list.dedup();
        }
        saved.plugins = setup.plugins.len();
        if let Some(only) = &only {
            setup.sets.push(only.clone());
        } else {
            for set in self.sets(&context)? {
                let members = set.members.into_iter().map(|one| one.member);
                setup.sets.push((set.name, members.collect()));
            }
            self.collect_instructions(&context, &mut setup, &mut files, &mut saved)?;
        }
        saved.sets = setup.sets.len();

        let mut put = |name: &str, text: String| {
            files
                .insert(name, text.into_bytes(), false, &Limits::default())
                .map_err(|source| EngineError::Files {
                    name: name.into(),
                    source,
                })
        };
        put(LOCK, lock.render())?;
        put(FILE, setup.render())?;
        saved.skills = lock.skills.len() + setup.skills.len();
        saved.servers = setup.servers.len();
        Ok((files, saved))
    }

    /// Returns the skills that can be fetched again.
    fn collect_skills(
        &self,
        context: &ScopeContext,
        setup: &mut Setup,
        files: &mut FileSet,
        saved: &mut SavedSetup,
        wanted: &dyn Fn(Member) -> bool,
    ) -> Result<Lockfile, EngineError> {
        let wanted = |name: &str| wanted(Member::Skill { name: name.into() });
        let mut lock = Lockfile::default();
        let states = self.status(context)?;
        let inventory = context.inventory()?;
        let mut own: BTreeMap<String, (OwnSkill, Result<FileSet, EngineError>)> = BTreeMap::new();
        for skill in inventory.installed {
            let entry = skill.entry;
            if !wanted(&entry.name) {
                continue;
            }
            let origin = Origin::from_id(&entry.source, &context.base);
            if !origin.as_ref().is_ok_and(Origin::is_local) {
                let edited = |state: &&crate::TargetStatus| {
                    state.name == entry.name && state.state == TargetState::Edited
                };
                if states.iter().any(|state| edited(&state)) {
                    let name = &entry.name;
                    saved.left.push(format!(
                        "your changes to the skill {name}: the setup has it as it came"
                    ));
                }
                lock.skills.insert(entry.name.clone(), entry);
                continue;
            }
            let off = !entry.disabled.is_empty();
            let found = if off {
                // Only where it came from has it now.
                origin.map_err(EngineError::from).and_then(|origin| {
                    let revision = entry.revision.as_deref();
                    let snapshot = Snapshot::open_unlisted(&self.git, &origin, revision)?;
                    Ok(snapshot.load(&entry.path)?)
                })
            } else {
                context.installed_files(&entry.name).map(|(_, files)| files)
            };
            let agents = entry.agents.iter();
            let skill = OwnSkill {
                name: entry.name.clone(),
                agents: agents.filter_map(|id| Some(find(id)?.id)).collect(),
                off,
            };
            own.insert(entry.name, (skill, found));
        }
        for skill in inventory.unmanaged {
            if lock.skills.contains_key(&skill.name) || !wanted(&skill.name) {
                continue;
            }
            let reads = AGENTS.iter().filter(|agent| {
                let mut dirs = agent.dirs(Scope::User).iter();
                setup.agents.contains(&agent.id) && dirs.any(|dir| *dir == skill.dir)
            });
            let reads = reads.map(|agent| agent.id);
            let (one, _) = own.entry(skill.name.clone()).or_insert_with(|| {
                let found = context.installed_files(&skill.name).map(|(_, files)| files);
                let one = OwnSkill {
                    name: skill.name.clone(),
                    agents: Vec::new(),
                    off: false,
                };
                (one, found)
            });
            let mut agents: BTreeSet<_> = one.agents.drain(..).collect();
            agents.extend(reads);
            one.agents = agents.into_iter().collect();
        }
        for (name, (skill, found)) in own {
            if skill.agents.is_empty() {
                saved
                    .left
                    .push(format!("skill {name}: no agent here reads it"));
                continue;
            }
            let found = found.and_then(|found| {
                let parsed = usable(&name, &found)?;
                if parsed.name == name {
                    Ok(found)
                } else {
                    Err(EngineError::InvalidSkill {
                        path: name.clone(),
                        reason: format!("it calls itself `{}`", parsed.name),
                    })
                }
            });
            let copied = found.and_then(|found| {
                let source = |source| EngineError::Files {
                    name: name.clone(),
                    source,
                };
                for (rel, file) in found.iter() {
                    let path = format!("{SKILLS}/{name}/{rel}");
                    let bytes = file.bytes.clone();
                    files
                        .insert(&path, bytes, file.executable, &Limits::default())
                        .map_err(source)?;
                }
                Ok(())
            });
            match copied {
                Ok(()) => {
                    saved.own.push(name);
                    setup.skills.push(skill);
                }
                Err(error) => saved.left.push(format!("skill {name}: {error}")),
            }
        }
        Ok(lock)
    }

    fn collect_servers(
        &self,
        context: &ScopeContext,
        setup: &mut Setup,
        saved: &mut SavedSetup,
        wanted: &dyn Fn(Member) -> bool,
    ) {
        let list = self.servers(context);
        let mut left = BTreeSet::new();
        for (path, why) in list.unreadable {
            left.insert(format!("the servers in {}: {why}", path.display()));
        }
        for copy in list.servers {
            let name = copy.entry.name;
            if !wanted(Member::Server { name: name.clone() }) {
                continue;
            }
            let carried = copy.entry.link.map_err(|error| error.to_string());
            let carried = carried.and_then(|link| Ok(link.carried(&name)?));
            let (link, asked): (Link, _) = match carried {
                Ok(done) => done,
                Err(why) => {
                    left.insert(format!("server {name}: {why}"));
                    continue;
                }
            };
            for variable in asked {
                let key = Missing {
                    server: name.clone(),
                    variable,
                };
                if !saved.keys.contains(&key) {
                    saved.keys.push(key);
                }
            }
            let mut same = setup.servers.iter_mut();
            let same = same.find(|server| server.name == name && server.link == link);
            let server = match same {
                Some(server) => server,
                None => {
                    setup.servers.push(SavedServer {
                        name,
                        agents: Vec::new(),
                        off: Vec::new(),
                        link,
                    });
                    setup.servers.last_mut().expect("just added")
                }
            };
            if !server.agents.contains(&copy.agent) {
                server.agents.push(copy.agent);
                if !copy.entry.enabled {
                    server.off.push(copy.agent);
                }
            }
        }
        saved.left.extend(left);
    }

    fn collect_instructions(
        &self,
        context: &ScopeContext,
        setup: &mut Setup,
        files: &mut FileSet,
        saved: &mut SavedSetup,
    ) -> Result<(), EngineError> {
        for file in self.instructions(context).files {
            if file.rule {
                saved.left.push(format!("rules in {}", file.name));
                continue;
            }
            let found = self.instruction_text(context, &file.name)?;
            let kept = format!("{INSTRUCTIONS}/{}.md", setup.instructions.len() + 1);
            files
                .insert(&kept, found.text.into_bytes(), false, &Limits::default())
                .map_err(|source| EngineError::Files {
                    name: file.name.clone(),
                    source,
                })?;
            setup.instructions.insert(file.name.clone(), kept);
            saved.instructions.push(file.name);
        }
        Ok(())
    }
}

/// A folder with files, but without a setup, is someone else's. One that has
/// only what git adds is as good as empty.
fn refuse_other_folder(path: &Path) -> Result<(), EngineError> {
    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error).at("read", path),
    };
    let mut names = entries.flatten().map(|entry| entry.file_name());
    let usual = [
        ".git",
        ".gitattributes",
        ".gitignore",
        "README.md",
        "LICENSE",
    ];
    let is_usual = |name: std::ffi::OsString| usual.iter().any(|usual| name == *usual);
    if path.join(FILE).is_file() || names.all(is_usual) {
        return Ok(());
    }
    Err(EngineError::NotOurs(path.into()))
}

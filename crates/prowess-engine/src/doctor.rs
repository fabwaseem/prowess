//! Explains why things may not work, most of all: which copy of a skill will
//! an agent actually load?

use crate::context::{Engine, ScopeContext};
use crate::inventory::{TargetState, all_dirs};
use crate::links::is_dead;
use crate::plan::{Folder, display_path, read_folder};
use prowess_agents::{Agent, Precedence, Scope, detect};
use prowess_core::{SKILL_FILE, Skill};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckLevel {
    Ok,
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone, Serialize)]
pub struct Check {
    pub level: CheckLevel,
    pub code: &'static str,
    pub message: String,
    pub fix: Option<String>,
    /// A link that leads nowhere, for [`Engine::delete_dead_link`].
    pub dead_link: Option<PathBuf>,
}

fn check(level: CheckLevel, code: &'static str, message: String, fix: Option<&str>) -> Check {
    Check {
        level,
        code,
        message,
        fix: fix.map(String::from),
        dead_link: None,
    }
}

struct Copy {
    scope: Scope,
    path: PathBuf,
    /// `None` if the content could not be read.
    checksum: Option<String>,
}

/// Skill name to every copy of it that one agent can see.
type Copies = BTreeMap<String, Vec<Copy>>;

impl Engine {
    /// Checks the installation and repairs interrupted changes. `contexts`
    /// holds the user scope and, inside a project, the project scope.
    pub fn doctor(&self, contexts: &[ScopeContext]) -> Vec<Check> {
        let mut checks = vec![match self.git.version() {
            Ok(version) => check(CheckLevel::Ok, "git", version, None),
            Err(error) => check(CheckLevel::Error, "git", error.to_string(), None),
        }];
        for context in contexts {
            self.check_scope(context, &mut checks);
        }

        let found: Vec<_> = detect(&self.env)
            .into_iter()
            .filter(|d| d.found())
            .collect();
        if found.is_empty() {
            checks.push(check(
                CheckLevel::Warning,
                "agents",
                "no supported agent was found".into(),
                Some("name agents yourself with --agent"),
            ));
        } else {
            let names: Vec<_> = found.iter().map(|d| d.agent.name).collect();
            checks.push(check(
                CheckLevel::Ok,
                "agents",
                format!("found {}", names.join(", ")),
                None,
            ));
        }
        for detection in &found {
            for (name, copies) in visible_copies(detection.agent, contexts) {
                checks.extend(explain_copies(detection.agent, &name, &copies));
            }
        }
        checks
    }

    fn check_scope(&self, context: &ScopeContext, checks: &mut Vec<Check>) {
        let label = context.label();
        match self.recover(context) {
            Ok(false) => {}
            Ok(true) => checks.push(check(
                CheckLevel::Info,
                "recovered",
                format!("repaired a change to this {label} that had been interrupted"),
                None,
            )),
            Err(error) => {
                checks.push(check(
                    CheckLevel::Error,
                    "recovery",
                    error.to_string(),
                    None,
                ));
                return;
            }
        }
        let status = match context.status() {
            Ok(status) => status,
            Err(error) => {
                checks.push(check(
                    CheckLevel::Error,
                    "lockfile",
                    error.to_string(),
                    None,
                ));
                return;
            }
        };
        let wrong: Vec<_> = status
            .iter()
            .filter(|t| t.state != TargetState::Ok)
            .collect();
        for target in &wrong {
            let path = display_path(&target.path);
            let (what, fix) = match target.state {
                TargetState::Missing => ("is missing", "run `prowess install` to restore it"),
                TargetState::Edited => (
                    "was edited",
                    "`prowess install --force` puts the original back",
                ),
                TargetState::Link => ("was replaced by a link", "remove the link, then restore"),
                _ => ("cannot be read", "check its permissions and links"),
            };
            checks.push(check(
                CheckLevel::Warning,
                "integrity",
                format!("{path} {what}"),
                Some(fix),
            ));
        }
        if wrong.is_empty() {
            let message = format!(
                "{label}: {} managed folders match the lockfile",
                status.len()
            );
            checks.push(check(CheckLevel::Ok, "integrity", message, None));
        }
        let lock = context.lockfile().unwrap_or_default();
        for dir in all_dirs(context.scope) {
            let path = context.env.resolve(context.scope, &context.base, dir);
            for entry in std::fs::read_dir(path).into_iter().flatten().flatten() {
                let path = entry.path();
                if is_dead(&path) {
                    // It works again once the skill is enabled.
                    let name = entry.file_name();
                    let waits = lock.skills.get(&*name.to_string_lossy());
                    if waits.is_some_and(|skill| !skill.disabled.is_empty()) {
                        continue;
                    }
                    checks.push(Check {
                        dead_link: Some(path.clone()),
                        ..check(
                            CheckLevel::Warning,
                            "broken-link",
                            format!(
                                "{} is a link to something that no longer exists",
                                display_path(&path)
                            ),
                            Some("delete the link, for example with `prowess doctor --fix`"),
                        )
                    });
                } else if let Ok(bytes) = std::fs::read(path.join(SKILL_FILE))
                    && let Err(error) = Skill::parse(&bytes)
                {
                    checks.push(check(
                        CheckLevel::Warning,
                        "unusable-skill",
                        format!("agents may ignore {}: {error}", display_path(&path)),
                        None,
                    ));
                }
            }
        }
    }
}

fn visible_copies(agent: &Agent, contexts: &[ScopeContext]) -> Copies {
    let mut paths: BTreeMap<String, Vec<(Scope, PathBuf)>> = BTreeMap::new();
    for context in contexts {
        for dir in agent.dirs(context.scope) {
            let root = context.env.resolve(context.scope, &context.base, dir);
            for entry in std::fs::read_dir(root).into_iter().flatten().flatten() {
                let path = entry.path();
                if let (Ok(name), true) = (
                    entry.file_name().into_string(),
                    path.join(SKILL_FILE).is_file(),
                ) {
                    let real = std::fs::canonicalize(&path).unwrap_or(path);
                    let known = paths.entry(name).or_default();
                    // Two links to one folder are one copy.
                    if !known.iter().any(|(_, other)| *other == real) {
                        known.push((context.scope, real));
                    }
                }
            }
        }
    }
    paths
        .into_iter()
        .filter(|(_, places)| places.len() > 1)
        .map(|(name, places)| {
            let copies = places.into_iter().map(|(scope, path)| Copy {
                scope,
                checksum: match read_folder(&path) {
                    Folder::Files(files) => Some(files.checksum()),
                    _ => None,
                },
                path,
            });
            (name, copies.collect())
        })
        .collect()
}

fn explain_copies(agent: &Agent, name: &str, copies: &[Copy]) -> Option<Check> {
    let differ = copies
        .iter()
        .any(|c| c.checksum.is_none() || c.checksum != copies[0].checksum);
    if !differ {
        return None; // Whichever copy is used, the result is the same.
    }
    let in_scope = |scope| copies.iter().filter(move |c| c.scope == scope);
    let list = |scope| {
        let paths: Vec<_> = in_scope(scope).map(|c| display_path(&c.path)).collect();
        paths.join(" and ")
    };
    let both = in_scope(Scope::User).count() > 0 && in_scope(Scope::Project).count() > 0;
    let agent_name = agent.name;
    let message = match (both, agent.precedence) {
        (true, Precedence::UserWins) => format!(
            "{agent_name} uses your personal `{name}` ({}) and ignores the different one in this project",
            list(Scope::User)
        ),
        (true, Precedence::ProjectWins) => format!(
            "{agent_name} uses this project's `{name}` ({}) and ignores your different personal one",
            list(Scope::Project)
        ),
        (true, Precedence::ShowsBoth) => {
            format!("{agent_name} shows two different skills called `{name}`, personal and project")
        }
        (true, Precedence::Unknown) => format!(
            "{agent_name} sees two different skills called `{name}`; its documentation does not say which wins"
        ),
        (false, _) => format!(
            "{agent_name} sees different copies of `{name}`: {}",
            list(copies[0].scope)
        ),
    };
    Some(check(
        CheckLevel::Warning,
        "shadowed",
        message,
        Some("keep one copy, or make them the same"),
    ))
}

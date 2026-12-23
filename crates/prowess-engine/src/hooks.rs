// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Hooks outside of plugins, with a look at the scripts that they start.

use crate::context::{Engine, ScopeContext};
use prowess_agents::Scope;
use prowess_audit::{Finding, audit};
use prowess_core::{FileSet, Limits};
use prowess_plugins::loose_hooks;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

/// Longer scripts are rare, and would hold everything up.
const LARGEST_SCRIPT: u64 = 1024 * 1024;

/// A command that an agent runs by itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AgentHook {
    pub agent: &'static str,
    pub scope: Scope,
    /// The file it stands in.
    pub path: PathBuf,
    pub event: String,
    /// Known shapes of keys are covered.
    pub what: String,
    pub off: bool,
    /// Files on this computer that it names.
    pub scripts: Vec<PathBuf>,
    /// The script of a finding is named in it. The others are about the command.
    pub findings: Vec<Finding>,
}

#[derive(Debug, Default, Serialize)]
pub struct HookList {
    pub hooks: Vec<AgentHook>,
    pub unreadable: Vec<(PathBuf, String)>,
}

impl Engine {
    /// Reads them, and starts nothing.
    pub fn hooks(&self, context: &ScopeContext) -> HookList {
        let (found, unreadable) = loose_hooks(&self.env, context.scope, &context.base);
        let hooks = found.into_iter().map(|one| {
            let scripts = if one.is_script {
                vec![one.path.clone()]
            } else {
                scripts(&one.hook.what, &one.path, &self.env.home, &context.base)
            };
            let mut findings = Vec::new();
            if !one.is_script {
                findings.extend(look("hook.sh", one.hook.what.clone().into_bytes()));
                for finding in &mut findings {
                    finding.file.clear();
                    finding.line = None;
                }
            }
            for script in &scripts {
                let name = script.file_name().unwrap_or_default().to_string_lossy();
                findings.extend(fs::read(script).map_or_else(|_| Vec::new(), |it| look(&name, it)));
            }
            AgentHook {
                agent: one.agent,
                scope: context.scope,
                path: one.path,
                event: one.hook.event,
                what: prowess_servers::covered(&one.hook.what),
                off: one.off,
                scripts,
                findings,
            }
        });
        HookList {
            hooks: hooks.collect(),
            unreadable,
        }
    }
}

fn look(name: &str, bytes: Vec<u8>) -> Vec<Finding> {
    let mut files = FileSet::new();
    match files.insert(name, bytes, true, &Limits::default()) {
        Ok(()) => audit(&files),
        Err(_) => Vec::new(),
    }
}

/// The words of a command that are files here. Agents set a few variables
/// for the folder of the project.
fn scripts(command: &str, path: &Path, home: &Path, base: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for word in words(command) {
        let below = |start: &str, folder: &Path| {
            let rest = word.strip_prefix(start)?;
            let rest = rest.strip_prefix(['/', '\\'])?;
            Some(folder.join(rest))
        };
        let project = [
            "$CLAUDE_PROJECT_DIR",
            "${CLAUDE_PROJECT_DIR}",
            "$GEMINI_PROJECT_DIR",
            "${GEMINI_PROJECT_DIR}",
            "$FACTORY_PROJECT_DIR",
            "${FACTORY_PROJECT_DIR}",
        ];
        let of_home = ["~", "$HOME", "${HOME}", "%USERPROFILE%", "$env:USERPROFILE"];
        let mut places: Vec<PathBuf> = project.iter().filter_map(|it| below(it, base)).collect();
        places.extend(of_home.iter().filter_map(|it| below(it, home)));
        if places.is_empty() && word.contains(['.', '/', '\\']) {
            places.push(base.join(&word));
            // Some agents start it in the folder of the file.
            places.extend(path.parent().map(|folder| folder.join(&word)));
        }
        let is_script = |path: &PathBuf| {
            fs::metadata(path).is_ok_and(|about| about.is_file() && about.len() <= LARGEST_SCRIPT)
        };
        if let Some(script) = places.into_iter().find(is_script)
            && !found.contains(&script)
        {
            found.push(script);
        }
    }
    found
}

/// As a shell would part them, but for what is rare.
fn words(command: &str) -> Vec<String> {
    let mut words = vec![String::new()];
    let mut quote = None;
    for c in command.chars() {
        match quote {
            Some(open) if c == open => quote = None,
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c.is_whitespace() || ";|&()<>".contains(c) => words.push(String::new()),
            _ => words.last_mut().expect("there is always one").push(c),
        }
    }
    words.retain(|word| !word.is_empty());
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_script_behind_a_command_is_found() {
        let folder = tempfile::tempdir().unwrap();
        let base = folder.path();
        fs::create_dir_all(base.join("my hooks")).unwrap();
        fs::write(base.join("my hooks/a.sh"), "x").unwrap();
        for command in [
            r#"bash "$CLAUDE_PROJECT_DIR/my hooks/a.sh" --now"#,
            r#""$CLAUDE_PROJECT_DIR"/'my hooks'/a.sh"#,
            "cd x && sh './my hooks/a.sh';",
        ] {
            let found = scripts(command, Path::new("/x/y"), Path::new("/h"), base);
            assert_eq!(found.len(), 1, "{command}");
        }
        assert_eq!(
            scripts("npx prettier .", Path::new("/x/y"), Path::new("/h"), base).len(),
            0
        );
    }
}

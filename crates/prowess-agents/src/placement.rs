// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

use crate::{Agent, Scope};

const SHARED: &str = ".agents/skills";

/// The smallest set of directories that lets every agent in `agents` see a
/// skill. Directories in `existing` are already in use and always kept.
///
/// Ties go to the set that shows the skill to agents the fewest extra times,
/// then to the one using the shared `.agents/skills`, then to native
/// directories, then alphabetically, so the answer never changes between runs.
///
/// Agents that read no directory are left out.
pub fn place(agents: &[&Agent], scope: Scope, existing: &[String]) -> Vec<String> {
    let agents: Vec<&Agent> = agents
        .iter()
        .copied()
        .filter(|a| a.takes_skills())
        .collect();
    let covered =
        |agent: &Agent, dirs: &[&str]| agent.dirs(scope).iter().any(|dir| dirs.contains(dir));
    let mut kept: Vec<&str> = existing.iter().map(String::as_str).collect();
    // Who reads only one directory needs it, whatever the others get. That
    // leaves few to choose for, also with every agent there is.
    for agent in &agents {
        if let [only] = agent.dirs(scope)
            && !kept.contains(only)
        {
            kept.push(only);
        }
    }
    let open: Vec<&Agent> = agents
        .iter()
        .copied()
        .filter(|agent| !covered(agent, &kept))
        .collect();

    let mut candidates: Vec<&str> = open.iter().flat_map(|a| a.dirs(scope)).copied().collect();
    candidates.sort_unstable();
    candidates.dedup();

    let mut best: Option<(usize, usize, usize, Vec<&str>)> = None;
    // One directory per agent always suffices, so the search is small.
    for size in 0..=open.len() {
        for_each_subset(&candidates, size, &mut |subset| {
            if !open.iter().all(|agent| covered(agent, subset)) {
                return;
            }
            let all: Vec<&str> = kept.iter().chain(subset).copied().collect();
            let sightings = agents
                .iter()
                .flat_map(|agent| agent.dirs(scope))
                .filter(|dir| all.contains(dir))
                .count();
            let foreign = open
                .iter()
                .filter(|agent| !subset.contains(&agent.dirs(scope)[0]))
                .count();
            let shared_missing = usize::from(!subset.contains(&SHARED));
            let score = (sightings, shared_missing, foreign, subset.to_vec());
            if best.as_ref().is_none_or(|current| score < *current) {
                best = Some(score);
            }
        });
        if best.is_some() {
            break;
        }
    }

    let mut result: Vec<String> = kept.iter().map(ToString::to_string).collect();
    if let Some((.., chosen)) = best {
        result.extend(chosen.into_iter().map(String::from));
    }
    result.sort();
    result.dedup();
    result
}

fn for_each_subset<'a>(items: &[&'a str], size: usize, visit: &mut impl FnMut(&[&'a str])) {
    fn go<'a>(
        items: &[&'a str],
        size: usize,
        chosen: &mut Vec<&'a str>,
        visit: &mut impl FnMut(&[&'a str]),
    ) {
        if chosen.len() == size {
            return visit(chosen);
        }
        for (i, item) in items.iter().enumerate() {
            chosen.push(item);
            go(&items[i + 1..], size, chosen, visit);
            chosen.pop();
        }
    }
    go(items, size, &mut Vec::with_capacity(size), visit);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AGENTS, find};

    fn placed(ids: &[&str], scope: Scope, existing: &[&str]) -> Vec<String> {
        let agents: Vec<_> = ids.iter().map(|id| find(id).unwrap()).collect();
        let existing: Vec<_> = existing.iter().map(|dir| dir.to_string()).collect();
        place(&agents, scope, &existing)
    }

    #[test]
    fn uses_the_fewest_directories() {
        use Scope::{Project, User};
        for (ids, scope, expected) in [
            (vec!["claude-code"], Project, vec![".claude/skills"]),
            (
                vec!["claude-code", "opencode"],
                Project,
                vec![".claude/skills"],
            ),
            (
                vec!["claude-code", "opencode"],
                User,
                vec![".claude/skills"],
            ),
            (vec!["codex", "opencode"], Project, vec![".agents/skills"]),
            (vec!["roo", "gemini-cli"], User, vec![".agents/skills"]),
            (vec!["cline"], Project, vec![".agents/skills"]),
            (
                vec!["claude-code", "codex", "opencode"],
                Project,
                vec![".agents/skills", ".claude/skills"],
            ),
        ] {
            assert_eq!(placed(&ids, scope, &[]), expected, "{ids:?}");
        }
    }

    #[test]
    fn keeps_existing_directories_and_adds_only_what_is_missing() {
        let existing = [".agents/skills"];
        assert_eq!(placed(&["opencode"], Scope::Project, &existing), existing);
        assert_eq!(
            placed(&["opencode", "claude-code"], Scope::Project, &existing),
            [".agents/skills", ".claude/skills"]
        );
    }

    #[test]
    fn every_agent_together_is_covered() {
        let all: Vec<_> = AGENTS.iter().collect();
        for scope in [Scope::Project, Scope::User] {
            let dirs = place(&all, scope, &[]);
            for agent in all.iter().filter(|agent| agent.takes_skills()) {
                assert!(
                    agent
                        .dirs(scope)
                        .iter()
                        .any(|d| dirs.iter().any(|x| x == d))
                );
            }
        }
        assert_eq!(
            place(&all, Scope::Project, &[]),
            [
                ".agents/skills",
                ".claude/skills",
                ".codebuddy/skills",
                ".kiro/skills",
                ".qoder/skills",
                ".trae/skills",
                ".zcode/skills"
            ]
        );
    }
}

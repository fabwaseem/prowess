//! The agent table. Each entry needs a `reference`: the vendor page that
//! states the directories, or the best source available for `Reported`.

use crate::{Agent, Evidence, Precedence};

pub static AGENTS: &[Agent] = &[
    Agent {
        id: "claude-code",
        name: "Claude Code",
        aliases: &["claude"],
        evidence: Evidence::Tested,
        reference: "https://code.claude.com/docs/en/skills",
        project_dirs: &[".claude/skills"],
        user_dirs: &[".claude/skills"],
        precedence: Precedence::UserWins,
        executables: &["claude"],
        config_dirs: &[".claude"],
    },
    Agent {
        id: "codex",
        name: "OpenAI Codex",
        aliases: &["openai-codex"],
        evidence: Evidence::Tested,
        reference: "https://learn.chatgpt.com/docs/build-skills",
        project_dirs: &[".agents/skills"],
        user_dirs: &[".agents/skills"],
        precedence: Precedence::ShowsBoth,
        executables: &["codex"],
        config_dirs: &[".codex"],
    },
    Agent {
        id: "cursor",
        name: "Cursor",
        aliases: &[],
        evidence: Evidence::Reported,
        reference: "https://github.com/cli/cli/blob/trunk/internal/skills/registry/registry.go",
        project_dirs: &[".agents/skills"],
        user_dirs: &[".cursor/skills"],
        precedence: Precedence::Unknown,
        executables: &["cursor", "cursor-agent"],
        config_dirs: &[".cursor"],
    },
    Agent {
        id: "github-copilot",
        name: "GitHub Copilot",
        aliases: &["copilot"],
        evidence: Evidence::Tested,
        reference: "https://docs.github.com/en/copilot/concepts/agents/about-agent-skills",
        project_dirs: &[".github/skills", ".claude/skills", ".agents/skills"],
        user_dirs: &[".copilot/skills", ".agents/skills"],
        precedence: Precedence::ProjectWins,
        executables: &["copilot"],
        config_dirs: &[".copilot"],
    },
    Agent {
        id: "gemini-cli",
        name: "Gemini CLI",
        aliases: &["gemini"],
        evidence: Evidence::Tested,
        reference: "https://geminicli.com/docs/cli/skills/",
        project_dirs: &[".gemini/skills", ".agents/skills"],
        user_dirs: &[".gemini/skills", ".agents/skills"],
        precedence: Precedence::ProjectWins,
        executables: &["gemini"],
        config_dirs: &[".gemini"],
    },
    Agent {
        id: "opencode",
        name: "OpenCode",
        aliases: &[],
        evidence: Evidence::Tested,
        reference: "https://opencode.ai/docs/skills",
        project_dirs: &[".opencode/skills", ".claude/skills", ".agents/skills"],
        user_dirs: &[
            ".config/opencode/skills",
            ".claude/skills",
            ".agents/skills",
        ],
        precedence: Precedence::ProjectWins,
        executables: &["opencode"],
        config_dirs: &[".config/opencode"],
    },
    Agent {
        id: "windsurf",
        name: "Windsurf",
        aliases: &["devin"],
        evidence: Evidence::Documented,
        reference: "https://docs.devin.ai/desktop/cascade/skills",
        project_dirs: &[".devin/skills", ".windsurf/skills", ".agents/skills"],
        user_dirs: &[".config/devin/skills", ".agents/skills"],
        precedence: Precedence::Unknown,
        executables: &["windsurf"],
        config_dirs: &[".codeium/windsurf", ".config/devin"],
    },
    Agent {
        id: "cline",
        name: "Cline",
        aliases: &[],
        evidence: Evidence::Tested,
        reference: "https://docs.cline.bot/features/skills",
        project_dirs: &[
            ".cline/skills",
            ".clinerules/skills",
            ".claude/skills",
            ".agents/skills",
        ],
        user_dirs: &[".cline/skills", ".agents/skills"],
        precedence: Precedence::UserWins,
        executables: &["cline"],
        config_dirs: &[".cline"],
    },
    Agent {
        id: "roo",
        name: "Roo Code",
        aliases: &["roo-code"],
        evidence: Evidence::Documented,
        reference: "https://roocodeinc.github.io/Roo-Code/features/skills",
        project_dirs: &[".roo/skills", ".agents/skills"],
        user_dirs: &[".roo/skills", ".agents/skills"],
        precedence: Precedence::ProjectWins,
        executables: &[],
        config_dirs: &[".roo"],
    },
];

pub fn find(id: &str) -> Option<&'static Agent> {
    AGENTS
        .iter()
        .find(|agent| agent.id == id || agent.aliases.contains(&id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Scope;
    use std::collections::HashSet;

    #[test]
    fn table_is_consistent() {
        let mut seen = HashSet::new();
        for agent in AGENTS {
            for id in agent.aliases.iter().chain([&agent.id]) {
                assert!(seen.insert(*id), "{id} is used twice");
            }
            assert!(agent.reference.starts_with("https://"), "{}", agent.id);
            for scope in [Scope::Project, Scope::User] {
                assert!(!agent.dirs(scope).is_empty());
                for dir in agent.dirs(scope) {
                    assert!(dir.ends_with("/skills") && !dir.starts_with('/'));
                    assert!(!dir.contains(".."));
                }
            }
        }
        assert_eq!(find("claude").map(|agent| agent.id), Some("claude-code"));
    }
}

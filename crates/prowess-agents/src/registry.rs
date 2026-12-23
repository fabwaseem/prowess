// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! The agent table. Each entry needs a `reference`: the vendor page that
//! states the directories, or the best source available for `Reported`.

use crate::{Agent, Evidence, Precedence};

const HERMES: &str = if cfg!(windows) {
    "AppData/Local/hermes"
} else {
    ".hermes"
};
const HERMES_SKILLS: &str = if cfg!(windows) {
    "AppData/Local/hermes/skills"
} else {
    ".hermes/skills"
};

/// The installer of its own, the package of Windows, and the Mac app. Windows
/// makes the second folder with the package and deletes it with it.
const CLAUDE_APPS: &[&str] = &[
    "AnthropicClaude",
    "Microsoft/WindowsApps/Claude_pzs8sxrjxfjjc",
    "Claude.app",
];
const CLAUDE_SETTINGS: &str = if cfg!(windows) {
    "AppData/Roaming/Claude"
} else if cfg!(target_os = "macos") {
    "Library/Application Support/Claude"
} else {
    ".config/Claude"
};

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
        apps: CLAUDE_APPS,
        extensions: &["anthropic.claude-code"],
    },
    // Its skills are in the user's account, so there is no folder for them.
    Agent {
        id: "claude-desktop",
        name: "Claude Desktop",
        aliases: &[],
        evidence: Evidence::Documented,
        reference: "https://modelcontextprotocol.io/docs/develop/connect-local-servers",
        project_dirs: &[],
        user_dirs: &[],
        precedence: Precedence::Unknown,
        executables: if cfg!(target_os = "linux") {
            &["claude-desktop"]
        } else {
            &[]
        },
        config_dirs: &[CLAUDE_SETTINGS],
        apps: CLAUDE_APPS,
        extensions: &[],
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
        apps: &["OpenAI/Codex/bin", "Codex.app"],
        extensions: &["openai.chatgpt"],
    },
    Agent {
        id: "cursor",
        name: "Cursor",
        aliases: &[],
        evidence: Evidence::Documented,
        reference: "https://docs.grok.com/build/agents-window/skills",
        project_dirs: &[
            ".cursor/skills",
            ".agents/skills",
            ".claude/skills",
            ".codex/skills",
        ],
        user_dirs: &[
            ".cursor/skills",
            ".agents/skills",
            ".claude/skills",
            ".codex/skills",
        ],
        precedence: Precedence::Unknown,
        executables: &["cursor", "cursor-agent"],
        config_dirs: &[".cursor"],
        apps: &["cursor", "Cursor.app"],
        extensions: &[],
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
        apps: &[],
        extensions: &["github.copilot", "github.copilot-chat"],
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
        apps: &[],
        extensions: &[],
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
        apps: &["ai.opencode.desktop", "OpenCode", "OpenCode.app"],
        extensions: &["sst-dev.opencode"],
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
        apps: &["Windsurf", "Windsurf.app"],
        extensions: &[],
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
        apps: &[],
        extensions: &["saoudrizwan.claude-dev"],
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
        apps: &[],
        extensions: &["rooveterinaryinc.roo-cline"],
    },
    Agent {
        id: "antigravity",
        name: "Antigravity",
        aliases: &["agy"],
        evidence: Evidence::Documented,
        reference: "https://antigravity.google/docs/skills",
        project_dirs: &[".agents/skills"],
        user_dirs: &[".gemini/config/skills"],
        precedence: Precedence::ProjectWins,
        executables: &["agy", "antigravity"],
        config_dirs: &[
            ".gemini/config",
            ".gemini/antigravity",
            ".gemini/antigravity-cli",
            ".gemini/antigravity-ide",
        ],
        apps: &["Antigravity", "Antigravity.app"],
        extensions: &[],
    },
    Agent {
        id: "kilo",
        name: "Kilo Code",
        aliases: &["kilocode"],
        evidence: Evidence::Tested,
        reference: "https://kilo.ai/docs/customize/skills",
        project_dirs: &[".kilo/skills", ".kilocode/skills", ".agents/skills"],
        user_dirs: &[
            ".kilo/skills",
            ".kilocode/skills",
            ".config/kilo/skills",
            ".agents/skills",
        ],
        precedence: Precedence::ProjectWins,
        executables: &["kilo", "kilocode"],
        config_dirs: &[".kilo", ".config/kilo", ".kilocode"],
        apps: &[],
        extensions: &["kilocode.kilo-code"],
    },
    Agent {
        id: "kiro",
        name: "Kiro",
        aliases: &["kiro-cli"],
        evidence: Evidence::Documented,
        reference: "https://kiro.dev/docs/skills",
        project_dirs: &[".kiro/skills"],
        user_dirs: &[".kiro/skills"],
        precedence: Precedence::ProjectWins,
        executables: &["kiro", "kiro-cli"],
        config_dirs: &[".kiro"],
        apps: &["Kiro", "Kiro.app"],
        extensions: &["kiro.kiro-for-vscode"],
    },
    Agent {
        id: "amp",
        name: "Amp",
        aliases: &[],
        evidence: Evidence::Documented,
        reference: "https://ampcode.com/docs/customize/skills",
        project_dirs: &[".agents/skills", ".claude/skills"],
        user_dirs: &[
            ".config/agents/skills",
            ".agents/skills",
            ".config/amp/skills",
            ".claude/skills",
        ],
        precedence: Precedence::UserWins,
        executables: &["amp"],
        config_dirs: &[".config/amp", ".amp"],
        apps: &[],
        extensions: &[],
    },
    Agent {
        id: "goose",
        name: "Goose",
        aliases: &[],
        evidence: Evidence::Tested,
        reference: "https://github.com/aaif-goose/goose/blob/main/crates/goose/src/skills/mod.rs",
        project_dirs: &[".agents/skills", ".goose/skills", ".claude/skills"],
        user_dirs: &[".agents/skills", ".claude/skills", ".config/agents/skills"],
        precedence: Precedence::ProjectWins,
        executables: &["goose"],
        config_dirs: &[".config/goose", "AppData/Roaming/Block/goose"],
        apps: &["Goose", "Goose.app"],
        extensions: &[],
    },
    Agent {
        id: "junie",
        name: "JetBrains Junie",
        aliases: &[],
        evidence: Evidence::Documented,
        reference: "https://junie.jetbrains.com/docs/agent-skills.html",
        project_dirs: &[".junie/skills", ".agents/skills"],
        user_dirs: &[".junie/skills", ".agents/skills"],
        precedence: Precedence::ProjectWins,
        executables: &["junie"],
        config_dirs: &[".junie"],
        apps: &[],
        extensions: &[],
    },
    Agent {
        id: "droid",
        name: "Factory Droid",
        aliases: &["factory"],
        evidence: Evidence::Documented,
        reference: "https://docs.factory.com/harness/skills",
        project_dirs: &[".factory/skills", ".agents/skills", ".agent/skills"],
        user_dirs: &[".factory/skills", ".agents/skills", ".agent/skills"],
        precedence: Precedence::ProjectWins,
        executables: &["droid"],
        config_dirs: &[".factory"],
        apps: &[],
        extensions: &[],
    },
    Agent {
        id: "qwen-code",
        name: "Qwen Code",
        aliases: &["qwen"],
        evidence: Evidence::Documented,
        reference: "https://github.com/QwenLM/qwen-code/blob/main/docs/users/features/skills.md",
        project_dirs: &[".qwen/skills", ".agents/skills"],
        user_dirs: &[".qwen/skills", ".agents/skills"],
        precedence: Precedence::ProjectWins,
        executables: &["qwen"],
        config_dirs: &[".qwen"],
        apps: &[],
        extensions: &[],
    },
    Agent {
        id: "openclaw",
        name: "OpenClaw",
        aliases: &[],
        evidence: Evidence::Tested,
        reference: "https://docs.openclaw.ai/tools/skills",
        project_dirs: &[".agents/skills"],
        user_dirs: &[".openclaw/skills", ".agents/skills"],
        precedence: Precedence::UserWins,
        executables: &["openclaw"],
        config_dirs: &[".openclaw"],
        apps: &[],
        extensions: &[],
    },
    Agent {
        id: "hermes",
        name: "Hermes Agent",
        aliases: &["hermes-agent"],
        evidence: Evidence::Documented,
        reference: "https://github.com/NousResearch/hermes-agent",
        project_dirs: &[".hermes/skills", ".agents/skills"],
        user_dirs: &[HERMES_SKILLS],
        precedence: Precedence::ProjectWins,
        executables: &["hermes"],
        config_dirs: &[HERMES],
        apps: &[],
        extensions: &[],
    },
    Agent {
        id: "pi",
        name: "Pi",
        aliases: &[],
        evidence: Evidence::Documented,
        reference: "https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/skills.md",
        project_dirs: &[".pi/skills", ".agents/skills"],
        user_dirs: &[".pi/agent/skills", ".agents/skills"],
        precedence: Precedence::ProjectWins,
        executables: &["pi"],
        config_dirs: &[".pi/agent"],
        apps: &[],
        extensions: &[],
    },
    Agent {
        id: "augment",
        name: "Augment",
        aliases: &["auggie"],
        evidence: Evidence::Documented,
        reference: "https://docs.augmentcode.com/cli/skills",
        project_dirs: &[".augment/skills", ".claude/skills", ".agents/skills"],
        user_dirs: &[".augment/skills", ".claude/skills", ".agents/skills"],
        precedence: Precedence::UserWins,
        executables: &["auggie"],
        config_dirs: &[".augment"],
        apps: &[],
        extensions: &["augment.vscode-augment"],
    },
    Agent {
        id: "openhands",
        name: "OpenHands",
        aliases: &[],
        evidence: Evidence::Documented,
        reference: "https://docs.openhands.dev/overview/skills",
        project_dirs: &[".agents/skills", ".openhands/skills"],
        user_dirs: &[".agents/skills", ".openhands/skills"],
        precedence: Precedence::ProjectWins,
        executables: &["openhands"],
        config_dirs: &[".openhands"],
        apps: &["OpenHands Agent Canvas", "OpenHands Agent Canvas.app"],
        extensions: &[],
    },
    Agent {
        id: "kimi",
        name: "Kimi Code",
        aliases: &["kimi-code", "kimi-cli"],
        evidence: Evidence::Documented,
        reference: "https://github.com/MoonshotAI/kimi-code/blob/main/docs/en/customization/skills.md",
        project_dirs: &[".kimi-code/skills", ".agents/skills"],
        user_dirs: &[".kimi-code/skills", ".agents/skills"],
        precedence: Precedence::ProjectWins,
        executables: &["kimi"],
        config_dirs: &[".kimi-code"],
        apps: &[],
        extensions: &[],
    },
    Agent {
        id: "grok",
        name: "Grok Build",
        aliases: &[],
        evidence: Evidence::Tested,
        reference: "https://docs.grok.com/build/features/skills-plugins-marketplaces",
        project_dirs: &[".grok/skills", ".agents/skills", ".claude/skills"],
        user_dirs: &[".grok/skills", ".agents/skills"],
        precedence: Precedence::ProjectWins,
        executables: &["grok"],
        config_dirs: &[".grok"],
        apps: &[],
        extensions: &[],
    },
    Agent {
        id: "mistral-vibe",
        name: "Mistral Vibe",
        aliases: &["vibe"],
        evidence: Evidence::Documented,
        reference: "https://docs.mistral.ai/vibe/code/cli/skills",
        project_dirs: &[".vibe/skills", ".agents/skills"],
        user_dirs: &[".vibe/skills", ".agents/skills"],
        precedence: Precedence::ProjectWins,
        executables: &["vibe"],
        config_dirs: &[".vibe"],
        apps: &[],
        extensions: &[],
    },
    Agent {
        id: "qoder",
        name: "Qoder",
        aliases: &["qodercli"],
        evidence: Evidence::Tested,
        reference: "https://docs.qoder.com/cli/Skills",
        project_dirs: &[".qoder/skills"],
        user_dirs: &[".qoder/skills"],
        precedence: Precedence::Unknown,
        executables: &["qoder", "qodercli"],
        config_dirs: &[".qoder"],
        apps: &["Qoder", "Qoder.app"],
        extensions: &[],
    },
    Agent {
        id: "crush",
        name: "Crush",
        aliases: &[],
        evidence: Evidence::Documented,
        reference: "https://github.com/charmbracelet/crush/blob/main/docs/integrations/03-skills.md",
        project_dirs: &[
            ".crush/skills",
            ".agents/skills",
            ".claude/skills",
            ".cursor/skills",
        ],
        user_dirs: &[
            ".config/crush/skills",
            ".agents/skills",
            ".config/agents/skills",
            ".claude/skills",
        ],
        precedence: Precedence::Unknown,
        executables: &["crush"],
        config_dirs: &[".config/crush"],
        apps: &[],
        extensions: &[],
    },
    Agent {
        id: "zed",
        name: "Zed",
        aliases: &[],
        evidence: Evidence::Documented,
        reference: "https://zed.dev/docs/ai/skills",
        project_dirs: &[".agents/skills"],
        user_dirs: &[".agents/skills"],
        precedence: Precedence::ProjectWins,
        executables: &["zed", "zeditor"],
        config_dirs: &[
            ".config/zed",
            "AppData/Roaming/Zed",
            "Library/Application Support/Zed",
        ],
        apps: &["Zed", "Zed.app"],
        extensions: &[],
    },
    Agent {
        id: "warp",
        name: "Warp",
        aliases: &[],
        evidence: Evidence::Documented,
        reference: "https://docs.warp.dev/agents/capabilities/skills",
        project_dirs: &[
            ".agents/skills",
            ".warp/skills",
            ".claude/skills",
            ".codex/skills",
            ".cursor/skills",
            ".gemini/skills",
            ".copilot/skills",
            ".factory/skills",
            ".github/skills",
            ".opencode/skills",
            ".kiro/skills",
        ],
        user_dirs: &[
            ".agents/skills",
            ".warp/skills",
            ".claude/skills",
            ".codex/skills",
            ".cursor/skills",
            ".gemini/skills",
            ".copilot/skills",
            ".factory/skills",
            ".github/skills",
            ".opencode/skills",
            ".kiro/skills",
        ],
        precedence: Precedence::ShowsBoth,
        executables: &[],
        config_dirs: &[".warp", ".warp_cli"],
        apps: &["Warp", "Warp.app"],
        extensions: &[],
    },
    Agent {
        id: "trae",
        name: "Trae",
        aliases: &[],
        evidence: Evidence::Documented,
        reference: "https://docs.trae.ai/ide/skills",
        project_dirs: &[".trae/skills"],
        user_dirs: &[".trae/skills"],
        precedence: Precedence::Unknown,
        executables: &["trae"],
        config_dirs: &[".trae"],
        apps: &["Trae", "Trae.app"],
        extensions: &[],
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
                assert_eq!(!agent.dirs(scope).is_empty(), agent.takes_skills());
                for dir in agent.dirs(scope) {
                    assert!(dir.ends_with("/skills") && !dir.starts_with('/'));
                    assert!(!dir.contains(".."));
                }
            }
        }
        assert_eq!(find("claude").map(|agent| agent.id), Some("claude-code"));
        let without = AGENTS.iter().filter(|agent| !agent.takes_skills());
        let without: Vec<_> = without.map(|agent| agent.id).collect();
        assert_eq!(without, ["claude-desktop"]);
    }
}

// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! The files with instructions that each agent reads by itself, such as
//! `AGENTS.md`. From the documentation of each agent, or its source where that
//! says more, read in December 2026.

use crate::{Environment, Scope};
use serde::Serialize;
use std::path::{Path, PathBuf};

/// Names of which the agent reads the first one that exists.
type First = &'static [&'static str];

/// What one agent reads in the main folder of a project, and for the user.
/// Many also look into folders above and below; that is not in here.
#[derive(Debug, Serialize)]
pub struct Guide {
    pub agent: &'static str,
    pub project: &'static [First],
    /// Read only if there is nothing of `project`.
    pub instead: First,
    pub user: &'static [First],
    /// Folders with any number of rules, some only for certain files.
    pub project_rules: &'static [&'static str],
    pub user_rules: &'static [&'static str],
    /// A variable that moves the folder that comes with it.
    #[serde(skip)]
    pub moved: Option<(&'static str, &'static str)>,
    /// How a file brings in another: `@` stands for `@path`.
    pub import: Option<&'static str>,
    /// Bytes or letters after which the agent cuts the file or skips it.
    pub limit: Option<u64>,
    pub note: Option<&'static str>,
    pub reference: &'static str,
}

const NOTHING: Guide = Guide {
    agent: "",
    project: &[],
    instead: &[],
    user: &[],
    project_rules: &[],
    user_rules: &[],
    moved: None,
    import: None,
    limit: None,
    note: None,
    reference: "",
};

pub static GUIDES: &[Guide] = &[
    Guide {
        agent: "claude-code",
        project: &[&["CLAUDE.md"], &[".claude/CLAUDE.md"], &["CLAUDE.local.md"]],
        instead: &["AGENTS.md", ".claude/AGENTS.md"],
        user: &[&[".claude/CLAUDE.md"]],
        project_rules: &[".claude/rules"],
        user_rules: &[".claude/rules"],
        import: Some("@"),
        limit: Some(4 * 1024 * 1024),
        note: Some("A setting of Claude Code can make it read AGENTS.md as well as CLAUDE.md"),
        reference: "https://code.claude.com/docs/en/memory",
        ..NOTHING
    },
    Guide {
        agent: "codex",
        project: &[&["AGENTS.override.md", "AGENTS.md"]],
        user: &[&[".codex/AGENTS.override.md", ".codex/AGENTS.md"]],
        moved: Some(("CODEX_HOME", ".codex")),
        limit: Some(32 * 1024),
        reference: "https://learn.chatgpt.com/docs/agent-configuration/agents-md",
        ..NOTHING
    },
    Guide {
        agent: "cursor",
        project: &[&["AGENTS.md"], &["CLAUDE.md"], &[".cursorrules"]],
        project_rules: &[".cursor/rules"],
        user_rules: &[".cursor/rules"],
        note: Some("Rules for all projects can also be in your Cursor account"),
        reference: "https://cursor.com/docs/rules",
        ..NOTHING
    },
    Guide {
        agent: "github-copilot",
        project: &[
            &[".github/copilot-instructions.md"],
            &["AGENTS.md"],
            &["CLAUDE.md"],
            &[".claude/CLAUDE.md"],
            &["GEMINI.md"],
        ],
        user: &[&[".copilot/copilot-instructions.md"]],
        project_rules: &[".github/instructions"],
        user_rules: &[".copilot/instructions"],
        moved: Some(("COPILOT_HOME", ".copilot")),
        import: Some("@"),
        note: Some("This is what its command line reads. The one in VS Code depends on settings"),
        reference: "https://docs.github.com/en/copilot/how-tos/copilot-cli/customize-copilot/add-custom-instructions",
        ..NOTHING
    },
    Guide {
        agent: "gemini-cli",
        project: &[&["GEMINI.md"]],
        user: &[&[".gemini/GEMINI.md"]],
        // The variable stands for the home folder, not for `.gemini`.
        moved: Some(("GEMINI_CLI_HOME", "")),
        import: Some("@"),
        note: Some("Its setting `context.fileName` can name other files"),
        reference: "https://github.com/google-gemini/gemini-cli/blob/main/docs/cli/gemini-md.md",
        ..NOTHING
    },
    Guide {
        agent: "opencode",
        project: &[&["AGENTS.md", "CLAUDE.md"]],
        user: &[&[".config/opencode/AGENTS.md", ".claude/CLAUDE.md"]],
        reference: "https://v2.opencode.ai/instructions",
        ..NOTHING
    },
    Guide {
        agent: "cline",
        project: &[&["AGENTS.md"], &[".cursorrules"], &[".windsurfrules"]],
        user: &[&[".agents/AGENTS.md"]],
        project_rules: &[".clinerules", ".cline/rules"],
        user_rules: &["Documents/Cline/Rules", ".cline/rules"],
        note: Some("Each file can be turned off in Cline"),
        reference: "https://docs.cline.bot/customization/cline-rules",
        ..NOTHING
    },
    Guide {
        agent: "windsurf",
        project: &[
            &["AGENTS.md"],
            &["AGENTS.local.md"],
            &["AGENT.md"],
            &["CLAUDE.md"],
            &[".windsurfrules"],
        ],
        user: &[
            if cfg!(windows) {
                &["AppData/Roaming/devin/AGENTS.md"]
            } else {
                &[".config/devin/AGENTS.md"]
            },
            &[".devin/global_rules.md"],
            &[".claude/CLAUDE.md"],
        ],
        project_rules: &[".devin/rules", ".windsurf/rules", ".cursor/rules"],
        user_rules: &[".devin/rules"],
        reference: "https://docs.devin.ai/cli/extensibility/rules",
        ..NOTHING
    },
    Guide {
        agent: "antigravity",
        project: &[
            &["AGENTS.md"],
            &["GEMINI.md"],
            &[".agents/AGENTS.md"],
            &[".agents/GEMINI.md"],
        ],
        user: &[
            &[".gemini/AGENTS.md"],
            &[".gemini/GEMINI.md"],
            &[".gemini/config/AGENTS.md"],
            &[".gemini/config/GEMINI.md"],
        ],
        project_rules: &[".agents/rules", ".agent/rules"],
        user_rules: &[".gemini/config/rules"],
        limit: Some(24_000),
        reference: "https://antigravity.google/docs/rules",
        ..NOTHING
    },
    Guide {
        agent: "kilo",
        project: &[&["AGENTS.md", "CLAUDE.md", "CONTEXT.md"]],
        user: &[&[".config/kilo/AGENTS.md", ".claude/CLAUDE.md"]],
        project_rules: &[".kilo/rules", ".kilocode/rules"],
        reference: "https://kilo.ai/docs/customize/custom-instructions",
        ..NOTHING
    },
    Guide {
        agent: "kiro",
        project: &[&["AGENTS.md"]],
        project_rules: &[".kiro/steering"],
        user_rules: &[".kiro/steering"],
        moved: Some(("KIRO_HOME", ".kiro")),
        reference: "https://kiro.dev/docs/steering/",
        ..NOTHING
    },
    Guide {
        agent: "amp",
        project: &[&["AGENTS.md", "AGENT.md", "CLAUDE.md"]],
        user: &[&[".config/amp/AGENTS.md"], &[".config/AGENTS.md"]],
        project_rules: &[".claude/rules"],
        import: Some("@"),
        reference: "https://ampcode.com/docs/customize/agents-md",
        ..NOTHING
    },
    Guide {
        agent: "goose",
        project: &[&[".goosehints"], &["AGENTS.md"]],
        user: &[
            if cfg!(windows) {
                &["AppData/Roaming/Block/goose/config/.goosehints"]
            } else {
                &[".config/goose/.goosehints"]
            },
            &[".agents/AGENTS.md"],
        ],
        import: Some("@"),
        note: Some("Its variable CONTEXT_FILE_NAMES can name other files"),
        reference: "https://goose-docs.ai/docs/guides/context-engineering/using-goosehints",
        ..NOTHING
    },
    Guide {
        agent: "junie",
        project: &[&[".junie/AGENTS.md", "AGENTS.md", ".junie/guidelines.md"]],
        user: &[&[".junie/AGENTS.md"]],
        project_rules: &[".junie/rules"],
        moved: Some(("JUNIE_HOME", ".junie")),
        reference: "https://junie.jetbrains.com/docs/guidelines-and-memory.html",
        ..NOTHING
    },
    Guide {
        agent: "droid",
        project: &[&["AGENTS.md"], &["CLAUDE.md"]],
        user: &[&[".factory/AGENTS.md"], &[".agents/AGENTS.md"]],
        limit: Some(80_000),
        reference: "https://docs.factory.ai/harness/agents-md",
        ..NOTHING
    },
    Guide {
        agent: "qwen-code",
        project: &[&["QWEN.md"], &["AGENTS.md"], &[".qwen/QWEN.local.md"]],
        user: &[&[".qwen/QWEN.md"]],
        project_rules: &[".qwen/rules"],
        user_rules: &[".qwen/rules"],
        moved: Some(("QWEN_HOME", ".qwen")),
        import: Some("@"),
        reference: "https://github.com/QwenLM/qwen-code/blob/main/docs/users/features/memory.md",
        ..NOTHING
    },
    Guide {
        agent: "openclaw",
        project: &[&["AGENTS.md"]],
        user: &[&[".openclaw/workspace/AGENTS.md"]],
        limit: Some(20_000),
        note: Some("Its workspace has more such files, for example SOUL.md"),
        reference: "https://docs.openclaw.ai/concepts/system-prompt",
        ..NOTHING
    },
    Guide {
        agent: "hermes",
        project: &[&[
            ".hermes.md",
            "HERMES.md",
            "AGENTS.override.md",
            "AGENTS.md",
            "CLAUDE.md",
            ".cursorrules",
        ]],
        user: &[if cfg!(windows) {
            &["AppData/Local/hermes/SOUL.md"]
        } else {
            &[".hermes/SOUL.md"]
        }],
        moved: Some((
            "HERMES_HOME",
            if cfg!(windows) {
                "AppData/Local/hermes"
            } else {
                ".hermes"
            },
        )),
        reference: "https://hermes-agent.nousresearch.com/docs/user-guide/features/context-files",
        ..NOTHING
    },
    Guide {
        agent: "pi",
        project: &[&["AGENTS.override.md", "AGENTS.md", "CLAUDE.md"]],
        user: &[&[
            ".pi/agent/AGENTS.override.md",
            ".pi/agent/AGENTS.md",
            ".pi/agent/CLAUDE.md",
        ]],
        moved: Some(("PI_CODING_AGENT_DIR", ".pi/agent")),
        reference: "https://pi.dev/docs/latest/configuration",
        ..NOTHING
    },
    Guide {
        agent: "augment",
        project: &[&["AGENTS.md", "CLAUDE.md"], &[".augment-guidelines"]],
        project_rules: &[".augment/rules"],
        user_rules: &[".augment/rules"],
        reference: "https://docs.augmentcode.com/cli/rules",
        ..NOTHING
    },
    Guide {
        agent: "openhands",
        project: &[
            &["AGENTS.md", "AGENT.md"],
            &["CLAUDE.md"],
            &["GEMINI.md"],
            &[".cursorrules"],
        ],
        reference: "https://docs.openhands.dev/overview/skills",
        ..NOTHING
    },
    Guide {
        agent: "kimi",
        project: &[&[".kimi-code/AGENTS.md"], &["AGENTS.md"]],
        user: &[&[".kimi-code/AGENTS.md"], &[".agents/AGENTS.md"]],
        moved: Some(("KIMI_CODE_HOME", ".kimi-code")),
        reference: "https://www.kimi.com/code/docs/en/kimi-code-cli/customization/agents",
        ..NOTHING
    },
    Guide {
        agent: "grok",
        project: &[
            &["AGENTS.md"],
            &["AGENT.md"],
            &["CLAUDE.md"],
            &["CLAUDE.local.md"],
            &[".claude/CLAUDE.md"],
        ],
        user: &[&[".grok/AGENTS.md"], &[".claude/CLAUDE.md"]],
        project_rules: &[".grok/rules", ".claude/rules", ".cursor/rules"],
        user_rules: &[".grok/rules", ".claude/rules", ".cursor/rules"],
        moved: Some(("GROK_HOME", ".grok")),
        reference: "https://docs.grok.com/build/features/project-rules",
        ..NOTHING
    },
    Guide {
        agent: "mistral-vibe",
        project: &[&["AGENTS.md"]],
        user: &[&[".vibe/AGENTS.md"]],
        moved: Some(("VIBE_HOME", ".vibe")),
        reference: "https://docs.mistral.ai/vibe/code/cli/agents",
        ..NOTHING
    },
    Guide {
        agent: "qoder",
        project: &[&["AGENTS.md"], &["AGENTS.local.md"]],
        user: &[&[".qoder/AGENTS.md"]],
        project_rules: &[".qoder/rules"],
        user_rules: &[".qoder/rules"],
        moved: Some(("QODER_CONFIG_DIR", ".qoder")),
        import: Some("@"),
        limit: Some(24 * 1024),
        reference: "https://docs.qoder.com/en/cli/memory",
        ..NOTHING
    },
    Guide {
        agent: "crush",
        project: &[
            &["CRUSH.md", "Crush.md", "crush.md"],
            &["CRUSH.local.md"],
            &["AGENTS.md"],
            &["CLAUDE.md"],
            &["CLAUDE.local.md"],
            &["GEMINI.md"],
            &[".github/copilot-instructions.md"],
            &[".cursorrules"],
        ],
        user: &[&[".config/crush/CRUSH.md"], &[".config/AGENTS.md"]],
        project_rules: &[".cursor/rules"],
        moved: Some(("XDG_CONFIG_HOME", ".config")),
        reference: "https://github.com/charmbracelet/crush/blob/main/internal/config/config.go",
        ..NOTHING
    },
    Guide {
        agent: "zed",
        project: &[&[
            ".rules",
            ".cursorrules",
            ".windsurfrules",
            ".clinerules",
            ".github/copilot-instructions.md",
            "AGENT.md",
            "AGENTS.md",
            "CLAUDE.md",
            "GEMINI.md",
        ]],
        user: &[if cfg!(windows) {
            &["AppData/Roaming/Zed/AGENTS.md"]
        } else {
            &[".config/zed/AGENTS.md"]
        }],
        reference: "https://zed.dev/docs/ai/instructions",
        ..NOTHING
    },
    Guide {
        agent: "warp",
        project: &[&["WARP.md", "AGENTS.md"]],
        user: &[&[".agents/AGENTS.md"]],
        reference: "https://docs.warp.dev/agent-platform/capabilities/rules",
        ..NOTHING
    },
    Guide {
        agent: "trae",
        project_rules: &[".trae/rules"],
        user_rules: &[".trae/user_rules"],
        note: Some("It reads AGENTS.md and CLAUDE.md only if that is turned on in its settings"),
        reference: "https://docs.trae.ai/ide/rules",
        ..NOTHING
    },
    Guide {
        agent: "codebuddy",
        project: &[
            &["CODEBUDDY.md", ".codebuddy/CODEBUDDY.md", "AGENTS.md"],
            &["CODEBUDDY.local.md"],
        ],
        user: &[&[".codebuddy/CODEBUDDY.md"]],
        project_rules: &[".codebuddy/rules"],
        user_rules: &[".codebuddy/rules"],
        moved: Some(("CODEBUDDY_CONFIG_DIR", ".codebuddy")),
        import: Some("@"),
        reference: "https://www.codebuddy.ai/docs/cli/memory",
        ..NOTHING
    },
    Guide {
        agent: "oh-my-pi",
        project: &[
            &[".omp/AGENTS.md"],
            &[".omp/RULES.md"],
            &["AGENTS.md"],
            &["CLAUDE.md"],
            &[".claude/CLAUDE.md"],
            &[".agents/AGENTS.md"],
        ],
        user: &[
            &[".omp/agent/AGENTS.md"],
            &[".omp/agent/RULES.md"],
            &[".agents/AGENTS.md"],
        ],
        moved: Some(("PI_CODING_AGENT_DIR", ".omp/agent")),
        note: Some("Its helpers get only RULES.md, not the files named AGENTS.md"),
        reference: "https://github.com/can1357/oh-my-pi/blob/main/docs/context-files.md",
        ..NOTHING
    },
    Guide {
        agent: "mimo",
        project: &[&["AGENTS.md", "CLAUDE.md", "CONTEXT.md"]],
        user: &[&[".config/mimocode/AGENTS.md", ".claude/CLAUDE.md"]],
        note: Some("It also reads CLAUDE.md if AGENTS.md is shorter than 500 letters"),
        reference: "https://github.com/XiaomiMiMo/MiMo-Code/blob/main/packages/cli/src/session/instruction.ts",
        ..NOTHING
    },
    Guide {
        agent: "deepseek",
        project: &[
            &["AGENTS.md"],
            &["CLAUDE.md"],
            &["AGENTS.local.md"],
            &["CLAUDE.local.md"],
        ],
        user: &[&[".dsh/AGENTS.md"], &[".agents/AGENTS.md"]],
        moved: Some(("DSH_HOME", ".dsh")),
        limit: Some(64 * 1024),
        reference: "https://github.com/deepseek-ai/deepseek-harness/tree/main/packages/context/agent-instructions",
        ..NOTHING
    },
];

pub fn guide(agent: &str) -> Option<&'static Guide> {
    GUIDES.iter().find(|guide| guide.agent == agent)
}

/// Variables that [`Environment::moved`] should have for [`Guide::place`].
pub fn guide_variables() -> impl Iterator<Item = &'static str> {
    GUIDES.iter().filter_map(|guide| Some(guide.moved?.0))
}

impl Guide {
    pub fn files(&self, scope: Scope) -> &'static [First] {
        match scope {
            Scope::Project => self.project,
            Scope::User => self.user,
        }
    }

    pub fn rules(&self, scope: Scope) -> &'static [&'static str] {
        match scope {
            Scope::Project => self.project_rules,
            Scope::User => self.user_rules,
        }
    }

    /// Every name in the table, whether the agent would come to it or not.
    pub fn names(&self, scope: Scope) -> impl Iterator<Item = &'static str> {
        let instead = match scope {
            Scope::Project => self.instead,
            Scope::User => &[],
        };
        let files = self.files(scope).iter().copied().flatten();
        files.chain(instead).copied()
    }

    /// Of the names in the table, those the agent reads, given what exists.
    pub fn reads(&self, scope: Scope, exists: impl Fn(&str) -> bool) -> Vec<&'static str> {
        let first = |names: First| names.iter().copied().find(|name| exists(name));
        let mut read: Vec<_> = self.files(scope).iter().filter_map(|n| first(n)).collect();
        if read.is_empty() && scope == Scope::Project {
            read.extend(first(self.instead));
        }
        read
    }

    /// Where a file or folder of the table is.
    pub fn place(&self, env: &Environment, scope: Scope, project: &Path, name: &str) -> PathBuf {
        if scope == Scope::User
            && let Some((variable, base)) = self.moved
            && let Some(folder) = env.moved.get(variable)
        {
            let rest = Path::new(name).strip_prefix(base);
            if let Ok(rest) = rest {
                return folder.join(rest);
            }
        }
        env.resolve(scope, project, name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AGENTS, find};

    #[test]
    fn every_agent_has_a_guide_or_a_reason() {
        // Claude Desktop has no such file. Roo Code is no longer made, and its
        // documentation is gone.
        // MiniMax Code and ZCode do not say.
        let without = ["claude-desktop", "roo", "minimax", "zcode"];
        for agent in AGENTS {
            let has = guide(agent.id).is_some();
            assert_ne!(has, without.contains(&agent.id), "{}", agent.id);
        }
        for guide in GUIDES {
            assert!(find(guide.agent).is_some(), "{}", guide.agent);
            assert!(guide.reference.starts_with("https://"), "{}", guide.agent);
            for scope in [Scope::Project, Scope::User] {
                let rules = guide.rules(scope).iter().copied();
                for name in guide.names(scope).chain(rules) {
                    let plain = !name.starts_with(['/', '~']) && !name.contains("..");
                    assert!(plain && !name.contains('\\'), "{name}");
                }
            }
        }
    }

    #[test]
    fn an_agent_reads_what_its_rules_say() {
        let reads = |agent: &str, there: &[&str]| {
            let guide = guide(agent).expect("known");
            guide.reads(Scope::Project, |name| there.contains(&name))
        };
        let both = ["AGENTS.md", "CLAUDE.md"];
        assert_eq!(reads("claude-code", &both), ["CLAUDE.md"]);
        assert_eq!(reads("claude-code", &both[..1]), ["AGENTS.md"]);
        assert_eq!(reads("github-copilot", &both), both);
        assert_eq!(reads("opencode", &both), ["AGENTS.md"]);
        assert_eq!(reads("opencode", &both[1..]), ["CLAUDE.md"]);
        assert!(reads("gemini-cli", &both).is_empty());
    }

    #[test]
    fn variables_move_the_files_of_the_user() {
        let mut env = Environment {
            home: "/home/me".into(),
            claude_config_dir: Some("/claude".into()),
            ..Environment::default()
        };
        let place = |env: &Environment, agent: &str| {
            let guide = guide(agent).expect("known");
            let name = guide.names(Scope::User).last().expect("one");
            guide.place(env, Scope::User, Path::new("/p"), name)
        };
        assert_eq!(place(&env, "codex"), Path::new("/home/me/.codex/AGENTS.md"));
        assert_eq!(place(&env, "claude-code"), Path::new("/claude/CLAUDE.md"));
        env.moved.insert("CODEX_HOME", "/codex".into());
        env.moved.insert("GEMINI_CLI_HOME", "/g".into());
        assert_eq!(place(&env, "codex"), Path::new("/codex/AGENTS.md"));
        assert_eq!(place(&env, "gemini-cli"), Path::new("/g/.gemini/GEMINI.md"));
        // What another agent keeps there does not move with it.
        assert_eq!(place(&env, "grok"), Path::new("/claude/CLAUDE.md"));
    }
}

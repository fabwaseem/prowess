// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Where each agent keeps its servers, and in which words.

use crate::style::Words;
use prowess_agents::{Environment, OwnAgent, agents, own_agent};
use std::path::PathBuf;
use std::sync::Mutex;

/// How an agent reads its servers. See COMPATIBILITY.md for the sources.
#[derive(Debug)]
pub struct Store {
    /// As in the agent table.
    pub agent: &'static str,
    /// Where the user's file is: under the folder that the first variable
    /// that is set names, else under the home folder.
    user: UserFile,
    /// Relative to the project, the one to write first. Empty if the agent
    /// has none.
    pub project: &'static [&'static str],
    pub(crate) words: Words,
    pub(crate) switch: Switch,
}

#[derive(Debug)]
struct UserFile {
    moved_by: &'static [(&'static str, &'static str)],
    /// The first that exists counts, else the first is made.
    usual: &'static [&'static str],
}

/// How a server is turned off without removing it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Switch {
    /// A key in the entry, and its value if the server is off.
    Key(&'static str, bool),
    /// Not in a way that other programs can use.
    None,
}

pub static STORES: &[Store] = &[
    Store {
        agent: "claude-code",
        user: UserFile {
            moved_by: &[("CLAUDE_CONFIG_DIR", ".claude.json")],
            usual: &[".claude.json"],
        },
        project: &[".mcp.json"],
        words: Words::Claude,
        switch: Switch::None,
    },
    Store {
        agent: "claude-desktop",
        user: UserFile {
            moved_by: if cfg!(windows) {
                &[("APPDATA", "Claude/claude_desktop_config.json")]
            } else if cfg!(target_os = "macos") {
                &[]
            } else {
                &[("XDG_CONFIG_HOME", "Claude/claude_desktop_config.json")]
            },
            usual: if cfg!(windows) {
                &["AppData/Roaming/Claude/claude_desktop_config.json"]
            } else if cfg!(target_os = "macos") {
                &["Library/Application Support/Claude/claude_desktop_config.json"]
            } else {
                &[".config/Claude/claude_desktop_config.json"]
            },
        },
        project: &[],
        words: Words::ClaudeDesktop,
        switch: Switch::None,
    },
    Store {
        agent: "codex",
        user: UserFile {
            moved_by: &[("CODEX_HOME", "config.toml")],
            usual: &[".codex/config.toml"],
        },
        project: &[".codex/config.toml"],
        words: Words::Codex,
        switch: Switch::Key("enabled", false),
    },
    Store {
        agent: "github-copilot",
        user: UserFile {
            moved_by: &[("COPILOT_HOME", "mcp-config.json")],
            usual: &[".copilot/mcp-config.json"],
        },
        project: &[".github/mcp.json", ".mcp.json"],
        words: Words::Copilot,
        switch: Switch::None,
    },
    Store {
        agent: "gemini-cli",
        user: UserFile {
            moved_by: &[("GEMINI_CLI_HOME", ".gemini/settings.json")],
            usual: &[".gemini/settings.json"],
        },
        project: &[".gemini/settings.json"],
        words: Words::Gemini,
        switch: Switch::None,
    },
    Store {
        agent: "opencode",
        user: UserFile {
            moved_by: &[
                ("OPENCODE_CONFIG_DIR", "opencode.json"),
                ("XDG_CONFIG_HOME", "opencode/opencode.json"),
            ],
            usual: &[
                ".config/opencode/opencode.json",
                ".config/opencode/opencode.jsonc",
            ],
        },
        project: &[
            "opencode.json",
            "opencode.jsonc",
            ".opencode/opencode.json",
            ".opencode/opencode.jsonc",
        ],
        words: Words::OpenCode,
        switch: Switch::Key("enabled", false),
    },
    Store {
        agent: "cline",
        user: UserFile {
            moved_by: &[
                ("CLINE_MCP_SETTINGS_PATH", ""),
                ("CLINE_DATA_DIR", "settings/cline_mcp_settings.json"),
                ("CLINE_DIR", "data/settings/cline_mcp_settings.json"),
            ],
            usual: &[".cline/data/settings/cline_mcp_settings.json"],
        },
        project: &[],
        words: Words::Cline,
        switch: Switch::Key("disabled", true),
    },
    Store {
        agent: "windsurf",
        user: UserFile {
            moved_by: if cfg!(windows) {
                &[
                    ("XDG_CONFIG_HOME", "devin/mcp_config.json"),
                    ("APPDATA", "devin/mcp_config.json"),
                ]
            } else {
                &[("XDG_CONFIG_HOME", "devin/mcp_config.json")]
            },
            usual: &[".config/devin/mcp_config.json"],
        },
        project: &[".devin/mcp_config.json"],
        words: Words::Devin,
        switch: Switch::Key("disabled", true),
    },
    Store {
        agent: "cursor",
        user: UserFile {
            moved_by: &[],
            usual: &[".cursor/mcp.json"],
        },
        project: &[".cursor/mcp.json"],
        words: Words::Cursor,
        switch: Switch::None,
    },
    Store {
        agent: "antigravity",
        user: UserFile {
            moved_by: &[],
            usual: &[".gemini/config/mcp_config.json"],
        },
        project: &[".agents/mcp_config.json"],
        words: Words::Antigravity,
        switch: Switch::Key("disabled", true),
    },
    Store {
        agent: "kilo",
        user: UserFile {
            moved_by: &[("XDG_CONFIG_HOME", "kilo/kilo.jsonc")],
            usual: &[
                ".config/kilo/kilo.jsonc",
                ".config/kilo/kilo.json",
                ".config/kilo/opencode.json",
                ".config/kilo/opencode.jsonc",
                ".config/kilo/config.json",
            ],
        },
        project: &[
            "kilo.jsonc",
            "kilo.json",
            ".kilo/kilo.jsonc",
            ".kilo/kilo.json",
        ],
        words: Words::OpenCode,
        switch: Switch::Key("enabled", false),
    },
    Store {
        agent: "kiro",
        user: UserFile {
            moved_by: &[],
            usual: &[".kiro/settings/mcp.json"],
        },
        project: &[".kiro/settings/mcp.json"],
        words: Words::Kiro,
        switch: Switch::Key("disabled", true),
    },
    Store {
        agent: "amp",
        user: UserFile {
            moved_by: &[],
            usual: &[".config/amp/settings.json", ".config/amp/settings.jsonc"],
        },
        project: &[".amp/settings.json", ".amp/settings.jsonc"],
        words: Words::Amp,
        switch: Switch::None,
    },
    Store {
        agent: "goose",
        user: UserFile {
            moved_by: &[("GOOSE_PATH_ROOT", "config/config.yaml")],
            usual: if cfg!(windows) {
                &["AppData/Roaming/Block/goose/config/config.yaml"]
            } else {
                &[".config/goose/config.yaml"]
            },
        },
        project: &[],
        words: Words::Goose,
        switch: Switch::Key("enabled", false),
    },
    Store {
        agent: "junie",
        user: UserFile {
            moved_by: &[("JUNIE_HOME", "mcp/mcp.json")],
            usual: &[".junie/mcp/mcp.json"],
        },
        project: &[".junie/mcp/mcp.json"],
        words: Words::Junie,
        switch: Switch::None,
    },
    Store {
        agent: "droid",
        user: UserFile {
            moved_by: &[],
            usual: &[".factory/mcp.json"],
        },
        project: &[".factory/mcp.json"],
        words: Words::Droid,
        switch: Switch::Key("disabled", true),
    },
    Store {
        agent: "qwen-code",
        user: UserFile {
            moved_by: &[("QWEN_HOME", "settings.json")],
            usual: &[".qwen/settings.json"],
        },
        project: &[".qwen/settings.json"],
        words: Words::Qwen,
        switch: Switch::None,
    },
    Store {
        agent: "openclaw",
        user: UserFile {
            moved_by: &[
                ("OPENCLAW_CONFIG_PATH", ""),
                ("OPENCLAW_STATE_DIR", "openclaw.json"),
            ],
            usual: &[".openclaw/openclaw.json"],
        },
        project: &[],
        words: Words::OpenClaw,
        switch: Switch::Key("enabled", false),
    },
    Store {
        agent: "hermes",
        user: UserFile {
            moved_by: &[("HERMES_HOME", "config.yaml")],
            usual: if cfg!(windows) {
                &["AppData/Local/hermes/config.yaml"]
            } else {
                &[".hermes/config.yaml"]
            },
        },
        project: &[],
        words: Words::Hermes,
        switch: Switch::Key("enabled", false),
    },
    Store {
        agent: "pi",
        user: UserFile {
            moved_by: &[("PI_CODING_AGENT_DIR", "mcp.json")],
            usual: &[".pi/agent/mcp.json"],
        },
        project: &[".pi/mcp.json"],
        words: Words::Pi,
        switch: Switch::Key("enabled", false),
    },
    Store {
        agent: "augment",
        user: UserFile {
            moved_by: &[],
            usual: &[".augment/settings.json"],
        },
        project: &[".augment/settings.json"],
        words: Words::Augment,
        switch: Switch::Key("disabled", true),
    },
    Store {
        agent: "openhands",
        user: UserFile {
            moved_by: &[("OPENHANDS_PERSISTENCE_DIR", "mcp.json")],
            usual: &[".openhands/mcp.json"],
        },
        project: &[],
        words: Words::OpenHands,
        switch: Switch::Key("enabled", false),
    },
    Store {
        agent: "kimi",
        user: UserFile {
            moved_by: &[("KIMI_CODE_HOME", "mcp.json")],
            usual: &[".kimi-code/mcp.json"],
        },
        project: &[".kimi-code/mcp.json"],
        words: Words::Kimi,
        switch: Switch::Key("enabled", false),
    },
    Store {
        agent: "grok",
        user: UserFile {
            moved_by: &[("GROK_HOME", "config.toml")],
            usual: &[".grok/config.toml"],
        },
        project: &[".grok/config.toml"],
        words: Words::Grok,
        switch: Switch::Key("enabled", false),
    },
    Store {
        agent: "mistral-vibe",
        user: UserFile {
            moved_by: &[("VIBE_HOME", "config.toml")],
            usual: &[".vibe/config.toml"],
        },
        project: &[".vibe/config.toml"],
        words: Words::Vibe,
        switch: Switch::Key("disabled", true),
    },
    Store {
        agent: "qoder",
        user: UserFile {
            moved_by: &[("QODER_CONFIG_DIR", "settings.json")],
            usual: &[".qoder/settings.json"],
        },
        project: &[".qoder/settings.json", ".mcp.json"],
        words: Words::Qoder,
        switch: Switch::Key("disabled", true),
    },
    Store {
        agent: "crush",
        user: UserFile {
            moved_by: &[
                ("CRUSH_GLOBAL_CONFIG", "crush.json"),
                ("XDG_CONFIG_HOME", "crush/crush.json"),
            ],
            usual: &[".config/crush/crush.json"],
        },
        project: &[".crush.json", "crush.json"],
        words: Words::Crush,
        switch: Switch::Key("disabled", true),
    },
    Store {
        agent: "zed",
        user: UserFile {
            moved_by: if cfg!(windows) {
                &[("APPDATA", "Zed/settings.json")]
            } else if cfg!(target_os = "macos") {
                &[]
            } else {
                &[("XDG_CONFIG_HOME", "zed/settings.json")]
            },
            usual: if cfg!(windows) {
                &["AppData/Roaming/Zed/settings.json"]
            } else {
                &[".config/zed/settings.json"]
            },
        },
        project: &[".zed/settings.json"],
        words: Words::Zed,
        switch: Switch::Key("enabled", false),
    },
    Store {
        agent: "warp",
        user: UserFile {
            moved_by: &[],
            usual: &[".warp/.mcp.json"],
        },
        project: &[".warp/.mcp.json"],
        words: Words::Warp,
        switch: Switch::None,
    },
    Store {
        agent: "trae",
        user: UserFile {
            moved_by: if cfg!(windows) {
                &[("APPDATA", "Trae/User/mcp.json")]
            } else {
                &[]
            },
            usual: if cfg!(windows) {
                &["AppData/Roaming/Trae/User/mcp.json"]
            } else if cfg!(target_os = "macos") {
                &["Library/Application Support/Trae/User/mcp.json"]
            } else {
                &[".trae/mcp.json"]
            },
        },
        project: &[".trae/mcp.json"],
        words: Words::Trae,
        switch: Switch::None,
    },
    Store {
        agent: "codebuddy",
        user: UserFile {
            moved_by: &[("CODEBUDDY_CONFIG_DIR", ".mcp.json")],
            usual: &[
                ".codebuddy/.mcp.json",
                ".codebuddy/mcp.json",
                ".codebuddy.json",
            ],
        },
        project: &[".mcp.json", "mcp.json"],
        words: Words::Claude,
        switch: Switch::None,
    },
    Store {
        agent: "minimax",
        user: UserFile {
            moved_by: &[("MINIMAX_DATA_DIR", "mcp.json")],
            usual: &[".minimax/mcp.json"],
        },
        project: &[".mcp.json"],
        words: Words::MiniMax,
        switch: Switch::Key("enabled", false),
    },
    Store {
        agent: "oh-my-pi",
        user: UserFile {
            moved_by: &[("PI_CODING_AGENT_DIR", "mcp.json")],
            usual: &[".omp/agent/mcp.json"],
        },
        project: &[".omp/mcp.json"],
        words: Words::OhMyPi,
        switch: Switch::Key("enabled", false),
    },
    Store {
        agent: "mimo",
        user: UserFile {
            moved_by: &[
                ("MIMOCODE_HOME", "config/mimocode.jsonc"),
                ("XDG_CONFIG_HOME", "mimocode/mimocode.jsonc"),
            ],
            usual: &[
                ".config/mimocode/mimocode.jsonc",
                ".config/mimocode/mimocode.json",
            ],
        },
        project: &[
            "mimocode.json",
            "mimocode.jsonc",
            ".mimocode/mimocode.json",
            ".mimocode/mimocode.jsonc",
        ],
        words: Words::OpenCode,
        switch: Switch::Key("enabled", false),
    },
];

const CLAUDE_PACKAGE: &str = "AppData/Local/Packages/Claude_pzs8sxrjxfjjc/LocalCache/Roaming/Claude/claude_desktop_config.json";

/// Every variable that an [`Environment`] has to know about.
pub fn variables() -> impl Iterator<Item = &'static str> {
    let of = |store: &'static Store| store.user.moved_by.iter().map(|(name, _)| *name);
    STORES.iter().flat_map(of)
}

pub fn store(agent: &str) -> Option<&'static Store> {
    let known = STORES.iter().find(|store| store.agent == agent);
    known.or_else(|| own(agent))
}

/// Those in the table, then those of the user's own agents.
pub fn stores() -> Vec<&'static Store> {
    let own = agents().into_iter().filter_map(|agent| own(agent.id));
    STORES.iter().chain(own).collect()
}

/// Made once for each, and kept like those in the table.
static OWN: Mutex<Vec<(OwnAgent, &'static Store)>> = Mutex::new(Vec::new());

fn own(agent: &str) -> Option<&'static Store> {
    let described = own_agent(agent)?;
    let user = described.servers.clone()?;
    let mut made = OWN.lock().unwrap_or_else(|broken| broken.into_inner());
    if let Some((_, store)) = made.iter().find(|(own, _)| *own == described) {
        return Some(store);
    }
    let forever = |text: String| -> &'static str { Box::leak(text.into_boxed_str()) };
    let one = |text: String| -> &'static [&'static str] { Box::leak(Box::new([forever(text)])) };
    let store: &'static Store = Box::leak(Box::new(Store {
        agent: forever(described.id.clone()),
        user: UserFile {
            moved_by: &[],
            usual: one(user),
        },
        project: described.project_servers.clone().map_or(&[], one),
        words: if described.variables {
            Words::Own
        } else {
            Words::OwnPlain
        },
        switch: Switch::None,
    }));
    made.push((described, store));
    Some(store)
}

impl Store {
    pub fn user_file(&self, env: &Environment) -> PathBuf {
        // Windows can keep a copy for the package alone, and shows it only
        // that one. Whoever edits the usual file then changes nothing.
        let own = env.home.join(CLAUDE_PACKAGE);
        if self.agent == "claude-desktop" && own.exists() {
            return own;
        }
        for (variable, file) in self.user.moved_by {
            let known = if *variable == "CLAUDE_CONFIG_DIR" {
                env.claude_config_dir.as_ref()
            } else {
                env.moved.get(variable)
            };
            if let Some(folder) = known {
                return if file.is_empty() {
                    folder.clone()
                } else {
                    folder.join(file)
                };
            }
        }
        let mut usual = self.user.usual.iter().map(|file| env.home.join(file));
        let first = usual.next().expect("every agent has a usual file");
        if first.exists() {
            return first;
        }
        usual.find(|file| file.exists()).unwrap_or(first)
    }

    /// Whether a server can be turned off without removing it.
    pub fn can_disable(&self) -> bool {
        self.switch != Switch::None
    }

    /// What to know before a server that uses variables goes to this agent.
    pub fn warning(&self, in_project: bool) -> Option<&'static str> {
        match self.agent {
            "cline" => Some(
                "Cline replaces variables in its editor extension, but not in its command line",
            ),
            "kilo" if in_project => {
                Some("Kilo Code replaces variables only in your own settings, not in a project's")
            }
            "codebuddy" => Some("CodeBuddy replaces only variables with a name in large letters"),
            "openclaw" => Some("OpenClaw replaces only variables with a name in large letters"),
            _ => None,
        }
    }

    /// What the user has to do before the agent notices a change, if that is
    /// more than to start a new conversation.
    pub fn afterwards(&self) -> Option<&'static str> {
        (self.agent == "claude-desktop").then_some(
            "Claude Desktop reads its servers only when it starts. Quit it completely, not only its window, and open it again",
        )
    }

    /// Other programs change this file at any time and agree on a lock beside
    /// it.
    pub fn has_lock(&self) -> bool {
        self.agent == "cline"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn stores_belong_to_known_agents_and_follow_their_variables() {
        for store in STORES {
            assert!(
                prowess_agents::find(store.agent).is_some(),
                "{}",
                store.agent
            );
        }
        assert!(
            store("cline").is_some_and(|store| store.user.usual[0].ends_with("mcp_settings.json"))
        );
        let mut env = Environment {
            home: "/home/me".into(),
            ..Environment::default()
        };
        let codex = store("codex").expect("known");
        assert_eq!(
            codex.user_file(&env),
            Path::new("/home/me/.codex/config.toml")
        );
        env.moved.insert("CODEX_HOME", "/else".into());
        assert_eq!(codex.user_file(&env), Path::new("/else/config.toml"));
        env.moved
            .insert("CLINE_MCP_SETTINGS_PATH", "/a/b.json".into());
        let cline = store("cline").expect("known");
        assert_eq!(cline.user_file(&env), Path::new("/a/b.json"));
    }

    #[test]
    fn the_copy_of_the_windows_package_counts_if_there_is_one() {
        let dir = tempfile::tempdir().expect("a folder");
        let mut env = Environment {
            home: dir.path().into(),
            ..Environment::default()
        };
        let claude = store("claude-desktop").expect("known");
        let usual = claude.user_file(&env);
        assert!(usual.ends_with("Claude/claude_desktop_config.json"));
        let own = env.home.join(CLAUDE_PACKAGE);
        assert_ne!(usual, own);
        std::fs::create_dir_all(own.parent().expect("a parent")).expect("a folder");
        std::fs::write(&own, "{}").expect("written");
        env.moved.insert("APPDATA", dir.path().join("else"));
        assert_eq!(claude.user_file(&env), own);
    }
}

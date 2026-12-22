//! Where each agent keeps its servers, and in which words.

use prowess_agents::Environment;
use std::path::PathBuf;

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

/// Which words an agent uses for an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Words {
    /// `type` and `url`; `${NAME}`.
    Claude,
    Copilot,
    Gemini,
    /// `[mcp_servers.name]` in TOML; variables have keys of their own.
    Codex,
    /// `command` is a list and has a `type`; `{env:NAME}`.
    OpenCode,
    /// `streamableHttp`; only its editor extension reads `${env:NAME}`.
    Cline,
    /// `transport` instead of `type`; `${env:NAME}`.
    Devin,
    /// No `type`; `${env:NAME}`.
    Cursor,
}

/// How a server is turned off without removing it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Switch {
    /// A key in the entry, and its value if the server is off.
    Key(&'static str, bool),
    /// Not in a way that other programs can use.
    None,
}

impl Words {
    pub fn is_toml(self) -> bool {
        self == Self::Codex
    }

    /// The key that holds all servers.
    pub fn section(self) -> &'static str {
        match self {
            Self::Codex => "mcp_servers",
            Self::OpenCode => "mcp",
            _ => "mcpServers",
        }
    }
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
];

/// Every variable that an [`Environment`] has to know about.
pub fn variables() -> impl Iterator<Item = &'static str> {
    let of = |store: &'static Store| store.user.moved_by.iter().map(|(name, _)| *name);
    STORES.iter().flat_map(of)
}

pub fn store(agent: &str) -> Option<&'static Store> {
    STORES.iter().find(|store| store.agent == agent)
}

impl Store {
    pub fn user_file(&self, env: &Environment) -> PathBuf {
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
    pub fn warning(&self) -> Option<&'static str> {
        (self.words == Words::Cline).then_some(
            "Cline replaces variables in its editor extension, but not in its command line",
        )
    }

    /// Other programs change this file at any time and agree on a lock beside
    /// it.
    pub fn has_lock(&self) -> bool {
        self.words == Words::Cline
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
}

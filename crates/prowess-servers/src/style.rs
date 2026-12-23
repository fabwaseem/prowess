// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! How each agent writes a server down. Most differ only in a few words, so
//! those are a table here and not code.

/// Which words an agent uses for an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Words {
    Claude,
    /// Only programs. Websites are connectors of the account.
    ClaudeDesktop,
    Copilot,
    Gemini,
    /// Variables have keys of their own.
    Codex,
    /// `command` is a list and has a `type`; `{env:NAME}`. Kilo as well.
    OpenCode,
    Cline,
    Devin,
    Cursor,
    Amp,
    Antigravity,
    Augment,
    Crush,
    Droid,
    /// Calls everything differently, and wants to be told which variables a
    /// server may see.
    Goose,
    Grok,
    Hermes,
    Junie,
    Kimi,
    Kiro,
    MiniMax,
    OhMyPi,
    OpenClaw,
    OpenHands,
    Pi,
    Qoder,
    Qwen,
    Trae,
    Vibe,
    Warp,
    Zed,
    /// An agent that the user has described. Many read `type`, and the others
    /// do not mind it.
    Own,
    /// The same, but it does not replace variables.
    OwnPlain,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Format {
    Json,
    Toml,
    /// `[[servers]]`, each with a `name`.
    TomlList,
    Yaml,
}

/// Where an agent puts the value of a variable for its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Variables {
    Everywhere,
    /// Only in `env` and headers.
    Values,
    Never,
}

/// How a variable is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sign {
    /// `${NAME}`.
    Braces,
    /// Also `$NAME`.
    Bare,
    /// `${env:NAME}`.
    Env,
}

/// A key and what it says, such as `type` and `http`.
type Kind = Option<(&'static str, &'static str)>;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Style {
    pub format: Format,
    /// The keys that lead to the servers.
    pub section: &'static [&'static str],
    pub command: &'static str,
    pub env: &'static str,
    pub local: Kind,
    /// The key of the address, and what says that it is this protocol.
    pub http: (&'static str, Kind),
    /// `None` if the agent does not speak the older protocol.
    pub sse: Option<(&'static str, Kind)>,
    /// An address that says nothing more means the older protocol.
    pub old_by_default: bool,
    pub variables: Variables,
    pub sign: Sign,
    /// Its file can name websites, not only programs.
    pub remote: bool,
    /// It can start a program in a folder of its own.
    pub cwd: bool,
    /// The name is repeated inside the entry.
    pub named: bool,
    /// Other things that Prowess writes or understands.
    pub own: &'static [&'static str],
}

const fn kind(key: &'static str, word: &'static str) -> Kind {
    Some((key, word))
}

/// What most have in common.
const COMMON: Style = Style {
    format: Format::Json,
    section: &["mcpServers"],
    command: "command",
    env: "env",
    local: None,
    http: ("url", None),
    sse: None,
    old_by_default: false,
    variables: Variables::Everywhere,
    sign: Sign::Braces,
    remote: true,
    cwd: true,
    named: false,
    own: &[],
};

/// `type` says which protocol it is.
const TYPED: Style = Style {
    http: ("url", kind("type", "http")),
    sse: Some(("url", kind("type", "sse"))),
    ..COMMON
};

/// `transport` says which protocol it is.
const TRANSPORT: Style = Style {
    http: ("url", kind("transport", "http")),
    sse: Some(("url", kind("transport", "sse"))),
    ..COMMON
};

static CLAUDE: Style = Style {
    local: kind("type", "stdio"),
    cwd: false,
    ..TYPED
};
static CLAUDE_DESKTOP: Style = Style {
    variables: Variables::Never,
    remote: false,
    cwd: false,
    ..COMMON
};
static COPILOT: Style = Style {
    local: kind("type", "stdio"),
    sign: Sign::Bare,
    ..TYPED
};
static GEMINI: Style = Style {
    sign: Sign::Bare,
    own: &["httpUrl"],
    ..TYPED
};
static CODEX: Style = Style {
    format: Format::Toml,
    section: &["mcp_servers"],
    own: &[
        "env_vars",
        "bearer_token_env_var",
        "http_headers",
        "env_http_headers",
    ],
    ..COMMON
};
static OPENCODE: Style = Style {
    section: &["mcp"],
    env: "environment",
    ..COMMON
};
static CLINE: Style = Style {
    http: ("url", kind("type", "streamableHttp")),
    old_by_default: true,
    sign: Sign::Env,
    ..TYPED
};
static DEVIN: Style = Style {
    sign: Sign::Env,
    cwd: false,
    own: &["serverUrl"],
    ..TRANSPORT
};
static CURSOR: Style = Style {
    local: kind("type", "stdio"),
    sse: Some(("url", None)),
    sign: Sign::Env,
    cwd: false,
    ..COMMON
};
static AMP: Style = Style {
    section: &["amp.mcpServers"],
    cwd: false,
    ..TRANSPORT
};
static ANTIGRAVITY: Style = Style {
    http: ("serverUrl", None),
    variables: Variables::Never,
    ..COMMON
};
static CRUSH: Style = Style {
    section: &["mcp"],
    local: kind("type", "stdio"),
    sign: Sign::Bare,
    cwd: false,
    ..TYPED
};
static DROID: Style = Style {
    local: kind("type", "stdio"),
    variables: Variables::Values,
    cwd: false,
    ..TYPED
};
static GOOSE: Style = Style {
    format: Format::Yaml,
    section: &["extensions"],
    command: "cmd",
    env: "envs",
    local: kind("type", "stdio"),
    http: ("uri", kind("type", "streamable_http")),
    sign: Sign::Bare,
    named: true,
    own: &["name", "env_keys"],
    ..COMMON
};
static GROK: Style = Style {
    format: Format::Toml,
    section: &["mcp_servers"],
    ..COMMON
};
static HERMES: Style = Style {
    format: Format::Yaml,
    section: &["mcp_servers"],
    sse: Some(("url", kind("transport", "sse"))),
    cwd: false,
    ..COMMON
};
static JUNIE: Style = Style {
    variables: Variables::Never,
    cwd: false,
    ..COMMON
};
static KIMI: Style = Style {
    variables: Variables::Never,
    ..TRANSPORT
};
static KIRO: Style = Style {
    sse: Some(("url", None)),
    cwd: false,
    ..COMMON
};
static MINIMAX: Style = Style {
    local: kind("type", "stdio"),
    http: ("url", kind("type", "streamable-http")),
    variables: Variables::Values,
    cwd: false,
    ..TYPED
};
static OH_MY_PI: Style = Style {
    local: kind("type", "stdio"),
    ..TYPED
};
static OPENCLAW: Style = Style {
    section: &["mcp", "servers"],
    http: ("url", kind("transport", "streamable-http")),
    old_by_default: true,
    ..TRANSPORT
};
static PI: Style = Style {
    variables: Variables::Values,
    ..COMMON
};
static QWEN: Style = Style {
    http: ("httpUrl", None),
    sse: Some(("url", None)),
    old_by_default: true,
    sign: Sign::Bare,
    ..COMMON
};
static TRAE: Style = Style {
    sse: Some(("url", None)),
    variables: Variables::Never,
    cwd: false,
    ..COMMON
};
static WARP: Style = Style {
    sse: Some(("url", None)),
    cwd: false,
    ..COMMON
};
static ZED: Style = Style {
    section: &["context_servers"],
    variables: Variables::Never,
    cwd: false,
    ..COMMON
};
static OWN_PLAIN: Style = Style {
    variables: Variables::Never,
    cwd: false,
    ..TYPED
};
static VIBE: Style = Style {
    format: Format::TomlList,
    section: &["mcp_servers"],
    local: kind("transport", "stdio"),
    http: ("url", kind("transport", "http")),
    variables: Variables::Never,
    named: true,
    own: &["name"],
    ..COMMON
};

impl Words {
    pub fn style(self) -> &'static Style {
        match self {
            Self::Claude => &CLAUDE,
            Self::ClaudeDesktop => &CLAUDE_DESKTOP,
            Self::Copilot => &COPILOT,
            Self::Gemini => &GEMINI,
            Self::Codex => &CODEX,
            Self::OpenCode => &OPENCODE,
            Self::Cline => &CLINE,
            Self::Devin => &DEVIN,
            Self::Cursor => &CURSOR,
            Self::Amp => &AMP,
            Self::Antigravity => &ANTIGRAVITY,
            // They write it alike.
            Self::Augment | Self::Qoder | Self::Own => &TYPED,
            Self::Crush => &CRUSH,
            Self::Droid => &DROID,
            Self::Goose => &GOOSE,
            Self::Grok => &GROK,
            Self::Hermes => &HERMES,
            Self::Junie => &JUNIE,
            Self::Kimi => &KIMI,
            Self::Kiro => &KIRO,
            Self::MiniMax => &MINIMAX,
            Self::OhMyPi => &OH_MY_PI,
            Self::OpenClaw => &OPENCLAW,
            Self::OpenHands => &TRANSPORT,
            Self::Pi => &PI,
            Self::Qwen => &QWEN,
            Self::Trae => &TRAE,
            Self::Vibe => &VIBE,
            Self::Warp => &WARP,
            Self::Zed => &ZED,
            Self::OwnPlain => &OWN_PLAIN,
        }
    }
}

# Compatibility

## Support levels

| Level | Meaning |
|---|---|
| **Tested** | The real agent listed a skill that Prowess installed. Version and OS recorded below. |
| **Documented** | Paths come from the vendor's documentation. Not run against the agent. |
| **Reported** | Paths come only from other tools' tables. May be wrong. |
| **Unsupported** | No evidence of skill support. Not offered. |

`prowess agents` prints the level for each agent, so the claim travels with the tool.

## Matrix

Bold marks the directory the vendor treats as native. Every directory listed is one the agent *reads*.

| Agent | ID | Level | Project directories | User directories | Same name in both scopes |
|---|---|---|---|---|---|
| Claude Code | `claude-code` | **Tested** | **`.claude/skills`** | **`~/.claude/skills`** | **User wins** |
| OpenCode | `opencode` | **Tested** | **`.opencode/skills`**, `.claude/skills`, `.agents/skills` | **`~/.config/opencode/skills`**, `~/.claude/skills`, `~/.agents/skills` | Project wins |
| OpenAI Codex | `codex` | **Tested** | **`.agents/skills`** | **`~/.agents/skills`** | Both listed |
| GitHub Copilot | `github-copilot` | **Tested** | **`.github/skills`**, `.claude/skills`, `.agents/skills` | **`~/.copilot/skills`**, `~/.agents/skills` | Project wins |
| Gemini CLI | `gemini-cli` | **Tested** | **`.gemini/skills`**, `.agents/skills` | **`~/.gemini/skills`**, `~/.agents/skills` | Project wins |
| Windsurf (Devin Desktop) | `windsurf` | Documented | **`.devin/skills`**, `.windsurf/skills`, `.agents/skills` | **`~/.config/devin/skills`**, `~/.agents/skills` | Not stated |
| Cline | `cline` | **Tested** | **`.cline/skills`**, `.clinerules/skills`, `.claude/skills`, `.agents/skills` | **`~/.cline/skills`**, `~/.agents/skills` | **User wins** |
| Roo Code | `roo` | Documented | **`.roo/skills`**, `.agents/skills` | **`~/.roo/skills`**, `~/.agents/skills` | Project wins |
| Cursor | `cursor` | Reported | `.agents/skills` | `~/.cursor/skills` | Not stated |
| Continue | — | Unsupported | — | — | — |

### Real checks

Two scripts ask the real programs which skills they see. `scripts/verify-agents.sh` checks a skill that Prowess installed. `scripts/probe-agents.sh` runs in a container and checks every folder in the matrix, for projects and for the user, and which copy wins.

| Agent | Version | OS | Date | How |
|---|---|---|---|---|
| Claude Code | 2.1.337 | Windows 11 x64 | 2026-12-22 | `claude -p "/context"`; copies compared with a temporary settings folder |
| OpenCode | 2.3.2 | Windows 11 x64 | 2026-12-22 | `GET /api/skill`; copies compared with a temporary settings folder |
| OpenAI Codex | 0.179.0 | Debian 12 x64 | 2026-12-22 | `codex debug prompt-input` |
| GitHub Copilot CLI | 1.0.129 | Debian 12 x64 | 2026-12-22 | `copilot skill list` |
| Gemini CLI | 0.74.1 | Debian 12 x64 | 2026-12-22 | `gemini skills list` |
| Cline CLI | 3.0.77 | Debian 12 x64 | 2026-12-22 | `cline config --json` |

Not checked: the Copilot and Cline extensions for editors, which may differ from their command-line versions. Windsurf, Roo Code and Cursor have no command that lists skills without an account, as far as we know.

Notes:
- **Gemini CLI:** its docs say it was replaced by Antigravity CLI on 2026-06-18. The adapter stays for existing installs.
- **Cursor:** its documentation URL now redirects to a different host, so paths come from `gh` and Vercel's tool, which disagree on the user directory. We follow `gh`.
- **Continue:** other tools list `.continue/skills`, but the Continue docs we read describe rules, not skills. We do not offer it.
- **Cline:** reads `.agents/skills` too, which its documentation does not mention.
- **Trust:** Gemini CLI and Cline ignore project skills until you trust the folder in the agent.
- **Codex:** also reads `.codex/skills` in projects and the home folder, which its documentation does not mention. Prowess does not use it. Codex follows symlinks and reads every parent up to the repository root.

## Capability support

| Capability | Status |
|---|---|
| `SKILL.md` per the Agent Skills specification | Native in every supported agent |
| Extra vendor frontmatter (`context`, `hooks`, `paths` …) | Preserved byte for byte, not interpreted |
| `allowed-tools` | Preserved; experimental in the specification, enforcement varies |
| Metadata conversion between agents | Not needed for the agents above; not implemented |
| MCP servers | [Supported](#mcp-servers) |
| Plugins | [Supported](#plugins) |
| Hooks outside of plugins | Not supported |

## MCP servers

| Agent | Account | Project | Off without removing | Checked |
|---|---|---|---|---|
| Claude Code | `~/.claude.json` | `.mcp.json`, and its own entry for the project | No | 2.1.337, Windows |
| OpenCode | `~/.config/opencode/opencode.json` | `opencode.json` | Yes | 2.3.2, Windows |
| OpenAI Codex | `~/.codex/config.toml` | `.codex/config.toml` | Yes | 0.179.0, Debian |
| GitHub Copilot | `~/.copilot/mcp-config.json` | `.github/mcp.json`, `.mcp.json` | No | 1.0.129, Debian |
| Gemini CLI | `~/.gemini/settings.json` | `.gemini/settings.json` | No | 0.74.1, Debian |
| Cline | its own settings file | — | Yes | 3.0.77, Debian |
| Windsurf (Devin) | its own settings file | `.devin/mcp_config.json` | Yes | By documentation only |
| Cursor | `~/.cursor/mcp.json` | `.cursor/mcp.json` | No | By documentation only |

*Checked* on 2026-12-23 means that the real program listed or connected to a server that Prowess had added, with its variables. `scripts/verify-servers.sh` repeats this in a container for Codex, Copilot, Gemini and Cline. Roo Code is archived, so servers are not offered for it.

## Plugins

| Agent | List | On and off | Install, update, remove | Checked |
|---|---|---|---|---|
| Claude Code | Yes | Yes | Yes, for the user or a project | 2.1.337, Windows |
| OpenAI Codex | Yes | Yes, in `config.toml` | Yes | 0.165 alpha, Windows |
| GitHub Copilot | Yes | Yes | Yes | 1.0.129, Windows |
| Gemini CLI (extensions) | Yes | Yes | Yes | 0.74.1, Windows |
| OpenCode | Yes | No | No | By documentation only |

*Checked* on 2026-12-23 means that the real program did what Prowess asked, in a home folder of its own. `crates/prowess-engine/tests/plugins.rs` repeats it for every agent on the search path, and CI has all four.

- **Online accounts:** plugins that Claude or ChatGPT bring along from your account are listed. They can only be changed there, and so can connectors: neither has an interface for other programs.
- **Copilot:** a plugin from a marketplace in a local folder is used where it is. Removing it only turns it off.
- **Gemini CLI:** ignores extensions that its own command has not installed.
- **Claude Code:** downloads its official marketplace again before it installs from it, which takes minutes on a slow connection.

## Choosing where to install

Given the agents you want and the directories each one reads, Prowess picks the smallest set of directories that covers all of them. Ties go to fewer duplicate sightings, then to the shared `.agents/skills`.

| Agents requested | Written to |
|---|---|
| Claude Code | `.claude/skills` |
| Claude Code, OpenCode | `.claude/skills` |
| Codex, OpenCode | `.agents/skills` |
| Claude Code, Codex, OpenCode | `.claude/skills`, `.agents/skills` |

## Operating systems

| OS | Status |
|---|---|
| Windows 11 x64 | Developed and tested here |
| Linux x64 | All tests pass in a Debian 12 container with git 2.39; four agents checked, see above |
| macOS arm64 | All tests pass in CI; no agent was run there |
| Windows ARM64, Linux ARM64, macOS x64 | Never built. The release workflow covers Linux ARM64 only |

## Sources

[Claude Code](https://code.claude.com/docs/en/skills) · [Codex](https://learn.chatgpt.com/docs/build-skills) · [Copilot](https://docs.github.com/en/copilot/concepts/agents/about-agent-skills) · [Gemini CLI](https://geminicli.com/docs/cli/skills/) · [OpenCode](https://opencode.ai/docs/skills) · [Windsurf/Devin](https://docs.devin.ai/desktop/cascade/skills) · [Cline](https://docs.cline.bot/features/skills) · [Roo Code](https://roocodeinc.github.io/Roo-Code/features/skills) · [Specification](https://agentskills.io/specification)

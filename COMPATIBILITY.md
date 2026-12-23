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
| Cursor | `cursor` | Documented | **`.cursor/skills`**, `.agents/skills`, `.claude/skills`, `.codex/skills` | **`~/.cursor/skills`**, `~/.agents/skills`, `~/.claude/skills`, `~/.codex/skills` | Not stated |
| Antigravity | `antigravity` | Documented | **`.agents/skills`** | **`~/.gemini/config/skills`** | Project wins |
| Kilo Code | `kilo` | **Tested** | **`.kilo/skills`**, `.kilocode/skills`, `.agents/skills` | **`~/.kilo/skills`**, `~/.kilocode/skills`, `~/.config/kilo/skills`, `~/.agents/skills` | Project wins |
| Kiro | `kiro` | Documented | **`.kiro/skills`** | **`~/.kiro/skills`** | Project wins |
| Amp | `amp` | Documented | **`.agents/skills`**, `.claude/skills` | **`~/.config/agents/skills`**, `~/.agents/skills`, `~/.config/amp/skills`, `~/.claude/skills` | **User wins** |
| Goose | `goose` | **Tested** | **`.agents/skills`**, `.goose/skills`, `.claude/skills` | **`~/.agents/skills`**, `~/.claude/skills`, `~/.config/agents/skills` | Project wins |
| JetBrains Junie | `junie` | Documented | **`.junie/skills`**, `.agents/skills` | **`~/.junie/skills`**, `~/.agents/skills` | Project wins |
| Factory Droid | `droid` | Documented | **`.factory/skills`**, `.agents/skills`, `.agent/skills` | **`~/.factory/skills`**, `~/.agents/skills`, `~/.agent/skills` | Project wins |
| Qwen Code | `qwen-code` | Documented | **`.qwen/skills`**, `.agents/skills` | **`~/.qwen/skills`**, `~/.agents/skills` | Project wins |
| OpenClaw | `openclaw` | **Tested** | **`.agents/skills`** | **`~/.openclaw/skills`**, `~/.agents/skills` | **User wins** |
| Hermes Agent | `hermes` | Documented | **`.hermes/skills`**, `.agents/skills` | **`~/.hermes/skills`**, on Windows `~/AppData/Local/hermes/skills` | Project wins |
| Pi | `pi` | Documented | **`.pi/skills`**, `.agents/skills` | **`~/.pi/agent/skills`**, `~/.agents/skills` | Project wins |
| Augment | `augment` | Documented | **`.augment/skills`**, `.claude/skills`, `.agents/skills` | **`~/.augment/skills`**, `~/.claude/skills`, `~/.agents/skills` | **User wins** |
| OpenHands | `openhands` | Documented | **`.agents/skills`**, `.openhands/skills` | **`~/.agents/skills`**, `~/.openhands/skills` | Project wins |
| Kimi Code | `kimi` | Documented | **`.kimi-code/skills`**, `.agents/skills` | **`~/.kimi-code/skills`**, `~/.agents/skills` | Project wins |
| Grok Build | `grok` | **Tested** | **`.grok/skills`**, `.agents/skills`, `.claude/skills` | **`~/.grok/skills`**, `~/.agents/skills` | Project wins |
| Mistral Vibe | `mistral-vibe` | Documented | **`.vibe/skills`**, `.agents/skills` | **`~/.vibe/skills`**, `~/.agents/skills` | Project wins |
| Qoder | `qoder` | **Tested** | **`.qoder/skills`** | **`~/.qoder/skills`** | Not stated |
| Crush | `crush` | Documented | **`.crush/skills`**, `.agents/skills`, `.claude/skills`, `.cursor/skills` | **`~/.config/crush/skills`**, `~/.agents/skills`, `~/.config/agents/skills`, `~/.claude/skills` | Not stated |
| Zed | `zed` | Documented | **`.agents/skills`** | **`~/.agents/skills`** | Project wins |
| Warp | `warp` | Documented | **`.agents/skills`**, `.warp/skills`, `.claude/skills` and eight more | **`~/.agents/skills`**, `~/.warp/skills`, `~/.claude/skills` and eight more | Both listed |
| Trae | `trae` | Documented | **`.trae/skills`** | **`~/.trae/skills`** | Not stated |
| CodeBuddy | `codebuddy` | Documented | **`.codebuddy/skills`** | **`~/.codebuddy/skills`** | Project wins |
| MiniMax Code | `minimax` | Documented | **`.minimax/skills`**, `.claude/skills`, `.agents/skills` | **`~/.minimax/skills`**, `~/.claude/skills`, `~/.agents/skills`, `~/.codex/skills` | **User wins** |
| Oh My Pi | `oh-my-pi` | Documented | **`.omp/skills`**, `.claude/skills`, `.agents/skills` | **`~/.omp/agent/skills`**, `~/.agents/skills` | Project wins |
| MiMo Code | `mimo` | Documented | **`.mimocode/skills`**, `.agents/skills` | **`~/.config/mimocode/skills`**, `~/.mimocode/skills`, `~/.agents/skills` | Project wins |
| DeepSeek Harness | `deepseek` | Documented | **`.dsh/skills`**, `.agents/skills` | **`~/.dsh/skills`**, `~/.agents/skills` | Project wins |
| ZCode | `zcode` | Documented | **`.zcode/skills`** | **`~/.zcode/skills`** | Not stated |
| Continue | — | Unsupported | — | — | — |

### Real checks

Three scripts ask the real programs what they see. `scripts/verify-agents.sh` checks a skill that Prowess installed. `scripts/probe-agents.sh` runs in a container and checks every folder in the matrix, for projects and for the user, and which copy wins. `scripts/verify-more-agents.sh` checks skills and MCP servers for eight of the newer agents.

| Agent | Version | OS | Date | How |
|---|---|---|---|---|
| Claude Code | 2.1.337 | Windows 11 x64 | 2026-12-22 | `claude -p "/context"`; copies compared with a temporary settings folder |
| OpenCode | 2.3.2 | Windows 11 x64 | 2026-12-22 | `GET /api/skill`; copies compared with a temporary settings folder |
| OpenAI Codex | 0.179.0 | Debian 12 x64 | 2026-12-22 | `codex debug prompt-input` |
| GitHub Copilot CLI | 1.0.129 | Debian 12 x64 | 2026-12-22 | `copilot skill list` |
| Gemini CLI | 0.74.1 | Debian 12 x64 | 2026-12-22 | `gemini skills list` |
| Cline CLI | 3.0.77 | Debian 12 x64 | 2026-12-22 | `cline config --json` |
| Kilo Code | 7.11.2 | Debian 12 x64 | 2026-12-23 | `kilo debug skill`, user folder only |
| Qoder CLI | 1.2.3 | Debian 12 x64 | 2026-12-23 | `qoder skills list`, user folder only |
| Grok Build | 1.0.116 | Debian 12 x64 | 2026-12-23 | `grok inspect --json`, user folder only |
| OpenClaw | 2026.12.18 | Debian 12 x64 | 2026-12-23 | `openclaw skills list --json`, user folder only |
| Goose | 1.64.0 | Debian 12 x64 | 2026-12-23 | Its own list of skills, user folder only |

Not checked: the Copilot and Cline extensions for editors, which may differ from their command-line versions. The other agents marked *Documented* have no command that lists skills without an account that we know of, or were not run.

Notes:
- **Gemini CLI:** its docs say it was replaced by Antigravity CLI on 2026-06-18. The adapter stays for existing installs.
- **From Gemini CLI to Antigravity:** `prowess migrate` follows [Google's guide](https://antigravity.google/docs/cli/gcli-migration). It copies skills to `~/.gemini/config/skills`, which the app and the CLI both read; the CLI alone also reads the old `~/.gemini/skills`. Servers with the older protocol (SSE) stay behind, because Antigravity does not support it, and so do those that need a variable, because its documentation does not say that it replaces them. `GEMINI.md` works unchanged. Hooks are not brought along, and for extensions there is `agy plugin import gemini`. Not tried with the real Antigravity.
- **Continue:** other tools list `.continue/skills`, but the Continue docs we read describe rules, not skills. We do not offer it.
- **Cline:** reads `.agents/skills` too, which its documentation does not mention.
- **Trust:** Gemini CLI and Cline ignore project skills until you trust the folder in the agent.
- **Codex:** also reads `.codex/skills` in projects and the home folder, which its documentation does not mention. Prowess does not use it. Codex follows symlinks and reads every parent up to the repository root.

### Which agents count as installed

An agent is offered if its program, its desktop app or its editor extension is on the computer. A settings folder alone does not count: it stays behind when an agent is removed, and other tools create some for agents nobody has. `prowess agents` calls that *only settings*. You can still name any agent with `--agent`, or turn it on in the app.

### An agent of your own

`prowess agents add`, or *Add an agent* in the app, describes a program that is not in this list: a folder for skills, a JSON file with `mcpServers`, or both, each for your account and for projects. Prowess treats it like the others and cannot know whether the program reads them. Servers are written with `type`, as for Claude Code. Those that need a variable are refused unless you say that the program replaces `${NAME}`. The description is kept on this computer. A project whose skills are in such a folder can be used only by those who have described it too.

## Capability support

| Capability | Status |
|---|---|
| `SKILL.md` per the Agent Skills specification | Native in every supported agent; Claude Desktop reads it only from your account |
| Extra vendor frontmatter (`context`, `hooks`, `paths` …) | Preserved byte for byte, not interpreted |
| `allowed-tools` | Preserved; experimental in the specification, enforcement varies |
| Metadata conversion between agents | Not needed for the agents above; not implemented |
| MCP servers | [Supported](#mcp-servers) |
| Plugins | [Supported](#plugins) |
| Hooks outside of plugins | Shown and checked for Claude Code, Codex, Gemini CLI, Copilot CLI, Cursor, Windsurf (Devin), Droid, Qwen Code, Kiro, Cline, Augment, Qoder, CodeBuddy, Grok Build and Hermes. Never changed. From their documentation, December 2026. OpenCode has none, only plugins |

## MCP servers

| Agent | Account | Project | Off without removing | Checked |
|---|---|---|---|---|
| Claude Code | `~/.claude.json` | `.mcp.json`, and its own entry for the project | No | 2.1.337, Windows |
| Claude Desktop | its own `claude_desktop_config.json` | — | No | By [documentation](https://modelcontextprotocol.io/docs/develop/connect-local-servers) only; on Windows with a copy of a real file |
| OpenCode | `~/.config/opencode/opencode.json` | `opencode.json` | Yes | 2.3.2, Windows |
| OpenAI Codex | `~/.codex/config.toml` | `.codex/config.toml` | Yes | 0.179.0, Debian |
| GitHub Copilot | `~/.copilot/mcp-config.json` | `.github/mcp.json`, `.mcp.json` | No | 1.0.129, Debian |
| Gemini CLI | `~/.gemini/settings.json` | `.gemini/settings.json` | No | 0.74.1, Debian |
| Cline | its own settings file | — | Yes | 3.0.77, Debian |
| Windsurf (Devin) | its own settings file | `.devin/mcp_config.json` | Yes | By documentation only |
| Cursor | `~/.cursor/mcp.json` | `.cursor/mcp.json` | No | By documentation only |
| Antigravity | `~/.gemini/config/mcp_config.json` | `.agents/mcp_config.json` | Yes | By documentation only |
| Kilo Code | `~/.config/kilo/kilo.jsonc` | `kilo.jsonc` | Yes | 7.11.2, Debian |
| Kiro | `~/.kiro/settings/mcp.json` | `.kiro/settings/mcp.json` | Yes | By documentation only |
| Amp | `~/.config/amp/settings.json` | `.amp/settings.json` | No | By documentation only |
| Goose | its own `config.yaml` | — | Yes | 1.64.0, Debian; shown by `goose info -v`, not started |
| JetBrains Junie | `~/.junie/mcp/mcp.json` | `.junie/mcp/mcp.json` | No | By documentation only |
| Factory Droid | `~/.factory/mcp.json` | `.factory/mcp.json` | Yes | 1.40.0, Debian |
| Qwen Code | `~/.qwen/settings.json` | `.qwen/settings.json` | No | 0.31.0, Debian |
| OpenClaw | `~/.openclaw/openclaw.json` | — | Yes | 2026.12.18, Debian; listed, not started |
| Hermes Agent | its own `config.yaml` | — | Yes | By documentation only |
| Pi | `~/.pi/agent/mcp.json` | `.pi/mcp.json` | Yes | 1.11.0, Debian |
| Augment | `~/.augment/settings.json` | `.augment/settings.json` | Yes | December 2026, Debian; listed, not started |
| OpenHands | `~/.openhands/mcp.json` | — | Yes | By documentation only |
| Kimi Code | `~/.kimi-code/mcp.json` | `.kimi-code/mcp.json` | Yes | By documentation only |
| Grok Build | `~/.grok/config.toml` | `.grok/config.toml` | Yes | 1.0.116, Debian; listed, not started |
| Mistral Vibe | `~/.vibe/config.toml` | `.vibe/config.toml` | Yes | By documentation only |
| Qoder | `~/.qoder/settings.json` | `.qoder/settings.json` | Yes | 1.2.3, Debian |
| Crush | `~/.config/crush/crush.json` | `crush.json` | Yes | By documentation only |
| Zed | its own `settings.json` | `.zed/settings.json` | Yes | By documentation only |
| Warp | `~/.warp/.mcp.json` | `.warp/.mcp.json` | No | By documentation only |
| Trae | its own `mcp.json` | `.trae/mcp.json` | No | By documentation only |
| CodeBuddy | `~/.codebuddy/.mcp.json` | `.mcp.json` | No | 2.191.6, Debian, 2026-12-24 |
| MiniMax Code | `~/.minimax/mcp.json` | `.mcp.json` | Yes | By documentation only; needs an account |
| Oh My Pi | `~/.omp/agent/mcp.json` | `.omp/mcp.json` | Yes | 19.8.12, Debian, 2026-12-24 |
| MiMo Code | `~/.config/mimocode/mimocode.jsonc` | `mimocode.json` | Yes | By documentation and source only |

*Checked* on 2026-12-23 means that the real program listed or connected to a server that Prowess had added, with its variables. `scripts/verify-servers.sh` repeats this in a container for Codex, Copilot, Gemini and Cline. `scripts/verify-more-agents.sh` does the same for Droid, Qwen Code, Kilo Code, OpenClaw, Pi, Qoder, Augment, Grok, CodeBuddy and Oh My Pi. Roo Code is archived, so servers are not offered for it. DeepSeek Harness keeps servers as patches in a YAML of its own, and ZCode does not say how it writes one on the web, so neither is offered.

- **Claude Desktop:** the file takes only programs, and the app reads it only when it starts. Websites are added in its settings, under Connectors. It keeps skills in your account, and extensions (`.mcpb`) in a place of its own; Prowess manages neither. Variables are not replaced as far as its documentation says, so a server that needs one is refused. The Code tab of the app also loads these servers, but the `claude` command does not. For the Windows package, a copy that Windows keeps for it alone counts first, if there is one. That comes from reports of users, not from the documentation.
- **Qwen Code:** its documentation says that `disabled` turns a server off. The program starts it anyway, so Prowess offers no switch.
- **Kilo Code:** replaces variables only in your own settings, not in those of a project. Prowess says so when it matters.
- **OpenClaw and CodeBuddy:** replace only variables with a name in large letters.
- **MiniMax Code:** a server in the `.mcp.json` of a project starts only after `mcode mcp approve <name>`. MiMo Code also takes over servers from Claude Code by itself.
- **Trae:** its documentation does not name the file for your account. The place comes from other tools and may be wrong.
- **Goose and Hermes:** their settings are YAML. Prowess changes only the lines of the server and keeps comments. If the file is written in an unusual way, it changes nothing and says so.

## Plugins

| Agent | List | On and off | Install, update, remove | Checked |
|---|---|---|---|---|
| Claude Code | Yes | Yes | Yes, for the user or a project | 2.1.337, Windows |
| OpenAI Codex | Yes | Yes, in `config.toml` | Yes | 0.165 alpha, Windows |
| GitHub Copilot | Yes | Yes | Yes | 1.0.129, Windows |
| Gemini CLI (extensions) | Yes | Yes | Yes | 0.74.1, Windows |
| OpenCode | Yes | No | No | By documentation only |
| Factory Droid | Yes | No, Droid has no command for it | Yes | 1.40.0, Debian |
| Qwen Code (extensions) | Yes | Yes | Yes | 0.31.0, Debian |
| Grok Build | Yes | Yes | Install and remove; plugins are pinned, so an update means installing again | 1.0.116, Debian |
| Qoder | Yes | Yes | Yes | 1.2.3, Debian |

*Checked* on 2026-12-23 means that the real program did what Prowess asked, in a home folder of its own. `crates/prowess-engine/tests/plugins.rs` repeats it for Claude Code, Codex, Copilot and Gemini CLI if they are on the search path, and CI has all four. The other four were checked by hand. Prowess does not manage the plugins of the remaining agents, and shows a dash for them.

- **Online accounts:** plugins that Claude or ChatGPT bring along from your account are listed. They can only be changed there, and so can connectors: neither has an interface for other programs.
- **Copilot:** a plugin from a marketplace in a local folder is used where it is. Removing it only turns it off.
- **Gemini CLI:** ignores extensions that its own command has not installed.
- **Claude Code:** downloads its official marketplace again before it installs from it, which takes minutes on a slow connection.

### Plugins that Prowess makes

One made with `prowess plugin new`, with a skill and a server, was installed from its folder on 2026-12-24, and the agent listed both: Claude Code, Codex 0.180.0 and GitHub Copilot 1.0.129, in a Debian container. Codex refuses version 1.1.0 of the shared format, so 1.0.0 is written.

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
| Linux ARM64 | All tests pass, and the app is installed and started, each time a version is released; no agent was run there |
| Windows ARM64 | The same, from 0.10.0 on |
| Fedora x64 and ARM64 | The app is installed and started from its `.rpm` in a Fedora 43 container, from 0.10.0 on |
| macOS x64 | Never built |

## Sources

[Claude Code](https://code.claude.com/docs/en/skills) · [Codex](https://learn.chatgpt.com/docs/build-skills) · [Copilot](https://docs.github.com/en/copilot/concepts/agents/about-agent-skills) · [Gemini CLI](https://geminicli.com/docs/cli/skills/) · [OpenCode](https://opencode.ai/docs/skills) · [Windsurf/Devin](https://docs.devin.ai/desktop/cascade/skills) · [Cline](https://docs.cline.bot/features/skills) · [Roo Code](https://roocodeinc.github.io/Roo-Code/features/skills) · [Specification](https://agentskills.io/specification)

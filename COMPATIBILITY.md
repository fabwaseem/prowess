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
| OpenAI Codex | `codex` | Documented | **`.agents/skills`** | **`~/.agents/skills`** | Both listed |
| GitHub Copilot | `github-copilot` | Documented | **`.github/skills`**, `.claude/skills`, `.agents/skills` | **`~/.copilot/skills`**, `~/.agents/skills` | Not stated |
| Gemini CLI | `gemini-cli` | Documented | **`.gemini/skills`**, `.agents/skills` | **`~/.gemini/skills`**, `~/.agents/skills` | Project wins |
| Windsurf (Devin Desktop) | `windsurf` | Documented | **`.devin/skills`**, `.windsurf/skills`, `.agents/skills` | **`~/.config/devin/skills`**, `~/.agents/skills` | Not stated |
| Cline | `cline` | Documented | **`.cline/skills`**, `.clinerules/skills`, `.claude/skills` | **`~/.cline/skills`** | **User wins** |
| Roo Code | `roo` | Documented | **`.roo/skills`**, `.agents/skills` | **`~/.roo/skills`**, `~/.agents/skills` | Project wins |
| Cursor | `cursor` | Reported | `.agents/skills` | `~/.cursor/skills` | Not stated |
| Continue | — | Unsupported | — | — | — |

### Real checks

`scripts/verify-agents.sh` installs a skill into a temporary project and asks the agent which skills it has loaded.

| Agent | Version | OS | Date | How |
|---|---|---|---|---|
| Claude Code | 2.1.337 | Windows 11 x64 | 2026-12-22 | `claude -p "/context"` listed it as a project skill |
| OpenCode | 2.3.2 | Windows 11 x64 | 2026-12-22 | `GET /api/skill` returned its path |

These checks cover project installs. User folders and the last column of the matrix still rest on documentation.

Notes:
- **Gemini CLI:** its docs say it was replaced by Antigravity CLI on 2026-06-18. The adapter stays for existing installs.
- **Cursor:** its documentation URL now redirects to a different host, so paths come from `gh` and Vercel's tool, which disagree on the user directory. We follow `gh`.
- **Continue:** other tools list `.continue/skills`, but the Continue docs we read describe rules, not skills. We do not offer it.
- **Cline:** other tools place Cline skills in `.agents/skills`. Cline's docs do not list that directory.
- **Codex:** follows symlinks and reads every parent up to the repository root.

## Capability support

| Capability | Status |
|---|---|
| `SKILL.md` per the Agent Skills specification | Native in every supported agent |
| Extra vendor frontmatter (`context`, `hooks`, `paths` …) | Preserved byte for byte, not interpreted |
| `allowed-tools` | Preserved; experimental in the specification, enforcement varies |
| Metadata conversion between agents | Not needed for the agents above; not implemented |
| Hooks, plugins, MCP servers | Out of scope for Phases 1–4 |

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
| Linux x64 | All tests pass in a Debian 12 container with git 2.39; no agent was run there |
| macOS arm64 | In the CI matrix; never run |
| Windows ARM64, Linux ARM64, macOS x64 | Never built. The release workflow covers Linux ARM64 only |

## Sources

[Claude Code](https://code.claude.com/docs/en/skills) · [Codex](https://learn.chatgpt.com/docs/build-skills) · [Copilot](https://docs.github.com/en/copilot/concepts/agents/about-agent-skills) · [Gemini CLI](https://geminicli.com/docs/cli/skills/) · [OpenCode](https://opencode.ai/docs/skills) · [Windsurf/Devin](https://docs.devin.ai/desktop/cascade/skills) · [Cline](https://docs.cline.bot/features/skills) · [Roo Code](https://roocodeinc.github.io/Roo-Code/features/skills) · [Specification](https://agentskills.io/specification)

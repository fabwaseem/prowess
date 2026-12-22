# Prowess

A package manager for AI agent skills. It installs `SKILL.md` folders for Claude Code, Codex, OpenCode, Copilot, Gemini CLI and others, and can always tell you what is installed, where it came from, and which copy your agent will use.

> **Early version, not released.** The command line works and is tested on Windows and Linux.

```console
$ prowess install anthropics/skills/internal-comms --agent claude,opencode
install internal-comms c82f95b from github:anthropics/skills
    for claude-code, opencode
    .claude/skills/internal-comms
in D:\code\my-project
Go ahead? [y/N] y
Done. Undo with `prowess rollback`.
```

One folder, because both agents read `.claude/skills`.

## Why use it

- **It does not lose your work.** Edited skills are never overwritten unless you say so, and then a backup is kept. Every change can be undone. A crash half way is repaired by the next command.
- **It explains conflicts.** Claude Code prefers your personal copy of a skill, OpenCode prefers the project's. `prowess doctor` says which one each agent uses.
- **It reads skills before you install them.** The audit covers instructions as well as code, shows file and line, and blocks the few patterns with no innocent use. It cannot prove a skill is safe.
- **It gives everyone the same skills.** `prowess.lock` records commit and checksum.
- **It is only a program.** No account, no background process, no telemetry. It never runs anything from a skill.

## Install

You need `git`, and [Rust](https://rustup.rs) 1.89 or newer to build it. There are no ready-made downloads yet.

```sh
cargo install --locked --path crates/prowess-cli
```

## Use

| | |
|---|---|
| `prowess inspect owner/repo` | See what a source offers |
| `prowess install owner/repo/skill` | Install into this project; `--global` for your account |
| `prowess install owner/repo@^1.2 --all` | Everything in a source, within a version range |
| `prowess install` | Restore what the lockfile lists |
| `prowess adopt` | Take over what `npx skills` installed |
| `prowess outdated`, `update` | Check, then update |
| `prowess status` | Has anything been edited or gone missing? |
| `prowess audit`, `validate` | Look for danger; check against the specification |
| `prowess doctor` | Find out why something does not work |
| `prowess rollback` | Undo the last change |
| `prowess source add owner/repo`, then `search words` | Search offline |

`prowess help <command>` has the rest. For PowerShell completions:

```powershell
prowess completions powershell | Out-String | Invoke-Expression
```

### In CI

```sh
prowess install --frozen   # exactly the lockfile, or fail
prowess status             # exit 5 if files differ from it
prowess audit              # exit 4 on high or critical findings
```

Exit codes and JSON output are described in [API.md](API.md).

## Supported agents

Claude Code and OpenCode are checked against the real program. Codex, Copilot, Gemini CLI, Windsurf, Cline and Roo Code follow their documentation. Cursor's folders come from other tools and may be wrong. Details: [COMPATIBILITY.md](COMPATIBILITY.md).

## Alternatives

[`npx skills`](https://github.com/vercel-labs/skills) supports many more agents. [APM](https://github.com/microsoft/apm) has manifests, dependencies and policy. [`gh skill`](https://cli.github.com/manual/gh_skill) is built into the GitHub CLI. The [comparison](docs/research/LANDSCAPE.md) says where each is stronger.

## Project

[Roadmap](ROADMAP.md) · [Features](FEATURES.md) · [Architecture](ARCHITECTURE.md) · [Security](SECURITY.md) · [Decisions](DECISIONS.md) · [Contributing](CONTRIBUTING.md)

## Licence

[PolyForm Shield 1.0.0](LICENSE.md). You may read, use, change and share Prowess, at work too, but not to provide a product that competes with it. The source is public, but this is not an open-source licence.

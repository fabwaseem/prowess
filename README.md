<div align="center">

<img src="apps/desktop/icon.svg" width="112" alt="Prowess logo">

# Prowess

**The package manager for AI agent skills.**

Install, update, check and organise `SKILL.md` skills for Claude Code, OpenAI Codex, GitHub Copilot, Gemini CLI, OpenCode, Cline and more, from one desktop app or the command line.

[![Release](https://img.shields.io/github/v/release/fabwaseem/prowess?color=c77700)](https://github.com/fabwaseem/prowess/releases)
[![CI](https://github.com/fabwaseem/prowess/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/fabwaseem/prowess/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
![Windows, macOS and Linux](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-555)

[Install](#install) · [Quick start](#quick-start) · [Supported agents](#supported-agents) · [Commands](#commands) · [FAQ](#faq) · [Docs](#documentation)

</div>

![The Prowess desktop app, listing AI agent skills and which agents can use each one](docs/images/skills.png)

## What is Prowess?

Agent skills are folders with a `SKILL.md` file that teach an AI coding agent how to do something. Every agent looks for them in different places, and nothing tells you which copy is used, where it came from, or whether it is safe.

Prowess does. It installs skills from GitHub repositories, websites and local folders, puts them where your agents look, records the exact version, and can undo every change.

> [!NOTE]
> Prowess is young. The command line is released and tested on Windows, macOS and Linux. The desktop app, the MCP server, and the commands `suggestions`, `create` and `pack` are finished here and will be part of version 0.2.0. Until then, build from source to use them.

## Features

- **One place for all agents.** See every installed skill and which agents can use it. Where agents share a folder, one copy serves them all.
- **Safety check before installing.** Prowess reads instructions as well as scripts, shows the file and line of anything suspicious, and blocks the few patterns that have no innocent use. It never runs code from a skill.
- **Undo for everything.** Skills you edited are not overwritten unless you say so, and then a backup is kept. If a change is interrupted, the next command repairs it.
- **Reproducible projects.** `prowess.toml` lists the skills a project needs. `prowess.lock` records the commit and checksum, so everyone on a team gets the same ones.
- **Versions and dependencies.** Ask for a version range, update when you want to, and let skills require other skills.
- **Conflict detection.** Claude Code prefers your personal copy of a skill, OpenCode the project's. `prowess doctor` tells you which one each agent uses.
- **Policies for teams.** [Rules](docs/PROJECT-FILE.md#policies) limit sources, versions and risk, on your computer and in CI.
- **MCP server.** Agents can search for skills and suggest them. Only you can install them.
- **Private.** No account and no telemetry.

## Install

Prowess needs [`git`](https://git-scm.com/downloads).

### Command line

Download the file for your system from the [latest release](https://github.com/fabwaseem/prowess/releases/latest), unpack it, and put `prowess` in a folder on your `PATH`.

| System | File |
|---|---|
| Windows (x64) | `prowess-…-x86_64-pc-windows-msvc.zip` |
| macOS (Apple silicon) | `prowess-…-aarch64-apple-darwin.tar.gz` |
| Linux (x64) | `prowess-…-x86_64-unknown-linux-gnu.tar.gz` |
| Linux (ARM64) | `prowess-…-aarch64-unknown-linux-gnu.tar.gz` |

Or build it with [Rust](https://rustup.rs) 1.89 or newer:

```sh
cargo install --locked --git https://github.com/fabwaseem/prowess prowess-cli
```

<details>
<summary>Check that a download is genuine</summary>

<br>

Compare it with `SHA256SUMS` from the same release, or ask GitHub whether it was built in this repository:

```sh
gh attestation verify <file> --repo fabwaseem/prowess
```

The programs are not signed with a Microsoft or Apple certificate, so your system may warn you the first time.

</details>

### Desktop app

From version 0.2.0 on, the [releases](https://github.com/fabwaseem/prowess/releases) will also have the desktop app, which tells you about new versions and installs them when you agree:

| System | File | First start |
|---|---|---|
| Windows (x64) | `…-setup.exe` | Choose **More info**, then **Run anyway** |
| macOS 14.5 or newer (Apple silicon) | `….dmg` | Open it once, then allow it in **System Settings → Privacy & Security** |
| Ubuntu 22.04, Debian 13 or newer | `….deb` | |

Until then, you can [run it from source](apps/desktop/README.md).

## Quick start

See what a repository offers, then install a skill for the agents you use:

```console
$ prowess inspect anthropics/skills
$ prowess install anthropics/skills/internal-comms --agent claude,opencode
install internal-comms c82f95b from github:anthropics/skills
    for claude-code, opencode
    .claude/skills/internal-comms
in D:\code\my-project
Go ahead? [y/N] y
Done. Undo with `prowess rollback`.
```

Add `--global` to install for all your projects. Do you have skills already? `prowess list` shows them, and `prowess adopt` takes over those that `npx skills` or `gh skill` installed.

## Supported agents

| Agent | Support |
|---|---|
| [Claude Code](https://code.claude.com/docs) | Tested |
| [OpenAI Codex](https://github.com/openai/codex) | Tested |
| [GitHub Copilot](https://github.com/features/copilot/cli) | Tested |
| [Gemini CLI](https://github.com/google-gemini/gemini-cli) | Tested |
| [OpenCode](https://opencode.ai) | Tested |
| [Cline](https://cline.bot) | Tested |
| Windsurf, Roo Code | Follows their documentation |
| Cursor | Folders reported by other tools, may be wrong |

*Tested* means that the real program listed a skill Prowess had installed. Versions, folders and methods are in [COMPATIBILITY.md](COMPATIBILITY.md).

## Commands

| Command | What it does |
|---|---|
| `prowess inspect owner/repo` | Show what a source offers |
| `prowess install owner/repo/skill` | Install a skill into this project, or with `--global` for your account |
| `prowess install owner/repo@^1.2 --all` | Install everything in a source, within a version range |
| `prowess install web:example.com --all` | Install from a website that publishes skills |
| `prowess list`, `status` | Show what is installed, and what was edited or is missing |
| `prowess outdated`, `update` | Look for new versions, then update |
| `prowess disable`, `enable` | Hide a skill from agents for a while |
| `prowess rollback` | Undo the last change |
| `prowess audit`, `validate` | Look for danger, or check against the specification |
| `prowess doctor` | Find out why something does not work |
| `prowess tree`, `why` | Show which skills need which |
| `prowess adopt` | Take over skills that another tool installed |
| `prowess source add owner/repo`, `search words` | Search your sources offline |
| `prowess recommend` | Find skills that fit this project |
| `prowess suggestions` | Accept or dismiss what your agents asked for |
| `prowess create`, `pack` | Write a skill, or prepare skills for a website |

`prowess help <command>` explains each one.

### Share skills with your team

```sh
prowess init       # write prowess.toml
prowess install    # install what it lists, and write prowess.lock
```

Commit both files. The format is described in [Project file and policies](docs/PROJECT-FILE.md).

### Use it in CI

On GitHub, one step checks that the skills match `prowess.lock`, follow your policy and show no serious danger signs:

```yaml
- uses: fabwaseem/prowess@main
```

The options are in [action.yml](action.yml). Anywhere else, use the commands:

```sh
prowess install --frozen              # exactly what the lockfile says, or fail
prowess status                        # exit 5 if files differ from it
prowess audit --sarif prowess.sarif   # exit 4 on high or critical findings
prowess policy                        # exit 4 if a rule is broken
```

GitHub code scanning can read `prowess.sarif`. For exit codes and JSON output, see [API.md](API.md).

### Let your agent suggest skills (MCP)

```sh
claude mcp add prowess -- prowess mcp
```

A connected agent can search your sources, read a skill's safety check, and suggest it. The suggestion waits until you accept it in the app or with `prowess suggestions`. This was tested with Claude Code. Other agents that speak MCP need `prowess mcp` as the command.

![Skills suggested by AI agents, waiting for approval in Prowess](docs/images/suggestions.png)

## FAQ

### Where do Claude Code, Codex and other agents look for skills?

Claude Code reads `.claude/skills` in a project and `~/.claude/skills` for your account. Codex reads `.agents/skills` and `~/.agents/skills`. [COMPATIBILITY.md](COMPATIBILITY.md) lists the folders of every supported agent.

### Can I use the same skill in several agents?

Yes. `prowess install owner/repo/skill --agent claude,codex` puts it in as few folders as those agents need.

### Is it safe to install agent skills from the internet?

Treat a skill like code from a stranger: it can tell your agent what to do. Prowess checks a skill before it is installed and shows what it found, but no check can prove that a skill is safe. Read what it does first. [SECURITY.md](SECURITY.md) explains what Prowess protects against and what it cannot.

### How is it different from `npx skills`, `gh skill` or APM?

[`npx skills`](https://github.com/vercel-labs/skills) supports many more agents, [`gh skill`](https://cli.github.com/manual/gh_skill) comes with the GitHub CLI, and [APM](https://github.com/microsoft/apm) also manages other things than skills. Our [comparison](docs/research/LANDSCAPE.md) says where each is stronger.

### Does Prowess send any data?

No usage data. It contacts the sources you use. The desktop app also asks GitHub for new versions of itself, unless you turn that off.

## Documentation

- [Features](FEATURES.md) and [roadmap](ROADMAP.md)
- [Project file and policies](docs/PROJECT-FILE.md)
- [Compatibility](COMPATIBILITY.md)
- [Exit codes and JSON output](API.md)
- [Architecture](ARCHITECTURE.md) and [decisions](DECISIONS.md)
- [Changelog](CHANGELOG.md)

## Contributing

Bug reports, ideas and pull requests are welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md). Please report security problems as described in [SECURITY.md](SECURITY.md), not in a public issue.

## License

[MIT](LICENSE) © 2026 Waseem Anjum

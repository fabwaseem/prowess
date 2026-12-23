<div align="center">

<img src="apps/desktop/icon.svg" width="112" alt="Prowess logo">

# Prowess

**The package manager for AI agent skills, plugins and MCP servers.**

Find, install, update, check and remove `SKILL.md` skills and MCP servers for Claude Code, OpenAI Codex, GitHub Copilot, Gemini CLI, OpenCode, Cline and more, from one desktop app or the command line.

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

![Popular AI agent skills in the Prowess desktop app, sorted by installs, with topics and filters](docs/images/discover.png)

## Features

- **One place for all agents.** See every installed skill and which agents can use it. Where agents share a folder, one copy serves them all.
- **Discover.** More than 100,000 skills, the most installed first, with topics, filters and sorting, and a search over the repositories and websites you add.
- **MCP servers too.** Add a server once and give it to every agent, each in its own format. Take it from the official registry, or paste what its instructions say. Keys go into environment variables, not into files that get shared.
- **Plugins and their connectors.** See the plugins of Claude Code, Codex, Copilot, Gemini CLI and OpenCode in one list, and what each one brings. Turn them on and off, and look inside a new one before the agent installs it.
- **What belongs together stays together.** Prowess shows which skills and MCP servers work together, and removes or restores them as one.
- **Safety check before installing.** Prowess reads instructions as well as scripts, shows the file and line of anything suspicious, and blocks the few patterns that have no innocent use. It never runs code from a skill.
- **Undo for everything.** Skills you edited are not overwritten unless you say so, and then a backup is kept. If a change is interrupted, the next command repairs it.
- **Reproducible projects.** `prowess.toml` lists the skills and MCP servers a project needs. `prowess.lock` records the commit and checksum, so everyone on a team gets the same ones.
- **Versions and dependencies.** Ask for a version range, update when you want to, and let skills require other skills.
- **Conflict detection.** Claude Code prefers your personal copy of a skill, OpenCode the project's. `prowess doctor` tells you which one each agent uses.
- **Policies for teams.** [Rules](docs/PROJECT-FILE.md#policies) limit sources, versions and risk of skills and MCP servers, on your computer and in CI.
- **Works with your agent.** Over MCP, agents can search for skills and suggest them. Only you can install them.
- **Private.** No account and no telemetry.

## Install

Prowess needs [`git`](https://git-scm.com/downloads).

### Command line

It comes with the desktop app below. For the command line alone, download the file for your system from the [latest release](https://github.com/fabwaseem/prowess/releases/latest), unpack it, and put `prowess` in a folder on your `PATH`.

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

The [latest release](https://github.com/fabwaseem/prowess/releases/latest) also has the desktop app. It tells you about new versions and installs them when you agree. The `prowess` command comes with it: on Windows and Linux it works in every terminal you open afterwards, and on macOS it is `/Applications/Prowess.app/Contents/MacOS/prowess`.

| System | File | First start |
|---|---|---|
| Windows (x64) | `…-setup.exe` | Choose **More info**, then **Run anyway** |
| macOS 14.5 or newer (Apple silicon) | `….dmg` | Open it once, then allow it in **System Settings → Privacy & Security** |
| Ubuntu 22.04, Debian 13 or newer | `….deb` | |

On other systems you can [run it from source](apps/desktop/README.md).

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

Add `--global` to install for all your projects. Do you have skills already? `prowess list` shows them, and `prowess adopt` takes over those that `npx skills` or `gh skill` installed. The desktop app does that by itself for every skill that is exactly what its source has.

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
| `prowess popular`, `popular react` | List the most installed skills, or those that fit your words |
| `prowess list`, `status` | Show what is installed, and what was edited or is missing |
| `prowess outdated`, `update` | Look for new versions, then update |
| `prowess disable`, `enable` | Hide a skill from agents for a while |
| `prowess remove` | Remove a skill; `--all-copies` also takes those of other tools, `--with-servers` the MCP servers that go with it |
| `prowess rollback` | Undo the last change |
| `prowess server …` | [Manage MCP servers](#manage-mcp-servers) |
| `prowess plugin …` | [Manage plugins](#manage-plugins) |
| `prowess audit`, `validate` | Look for danger, or check against the specification |
| `prowess doctor` | Find out why something does not work; `--fix` deletes dead links |
| `prowess tree`, `why` | Show which skills need which |
| `prowess adopt` | Take over skills that another tool installed |
| `prowess source add owner/repo`, `search words` | Search your sources offline |
| `prowess recommend` | Find skills that fit this project |
| `prowess suggestions` | Accept or dismiss what your agents asked for |
| `prowess create`, `pack` | Write a skill, or prepare skills for a website |

`prowess help <command>` explains each one.

### Manage MCP servers

```sh
prowess server search github                                  # the official MCP registry
prowess server add io.github.owner/server --agent claude,codex
prowess server add notes -- npx -y notes-mcp@1.2.0            # a program of your choice
prowess server share notes --agent gemini                     # give it to another agent
prowess server list                                           # who has what
prowess server undo
```

Prowess shows which files it will change, leaves everything else in them as it is, and warns about servers without a fixed version or with a key in plain text. It works with Claude Code, Codex, GitHub Copilot, Gemini CLI, OpenCode, Cline, Windsurf and Cursor; [COMPATIBILITY.md](COMPATIBILITY.md#mcp-servers) says which of them were tested.

### Manage plugins

![Plugins of Claude Code and Codex in the Prowess desktop app, with what each one brings](docs/images/plugins.png)

```sh
prowess plugin list                                           # of every agent, and what is in them
prowess plugin search review
prowess plugin install code-review@claude-plugins-official    # shows what it brings, then asks
prowess plugin disable code-review
prowess plugin remove code-review
```

A plugin can run commands by itself, so Prowess shows its hooks, servers and danger signs before you agree. Your agent then does the work with its own command. That means it needs to be installed, and `prowess rollback` cannot undo it. [COMPATIBILITY.md](COMPATIBILITY.md#plugins) says what works with which agent.

### Share skills with your team

```sh
prowess init       # write prowess.toml
prowess install    # install what it lists, and write prowess.lock
```

Commit both files. MCP servers can be listed there too, so everyone gets the same ones for every agent. The format is described in [Project file and policies](docs/PROJECT-FILE.md).

### Use it in CI

On GitHub, one step checks that skills and MCP servers match your project files, follow your policy and show no serious danger signs:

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

No usage data. It contacts the sources you use, and the MCP registry when you search it. The list of skills is one file on GitHub, the same for everybody, and is searched on your computer. The desktop app also looks up the sources of skills that other tools installed, and asks GitHub for new versions of itself; both can be turned off.

## Documentation

- [Features](FEATURES.md) and [roadmap](ROADMAP.md)
- [Project file and policies](docs/PROJECT-FILE.md)
- [Compatibility](COMPATIBILITY.md)
- [Exit codes and JSON output](API.md)
- [Architecture](ARCHITECTURE.md) and [decisions](DECISIONS.md)
- [Changelog](CHANGELOG.md)

### Where do the install counts come from?

From [skills.sh](https://www.skills.sh), which counts installs made with `npx skills`. Once a day a [workflow](.github/workflows/catalogue.yml) reads its public pages and checks the skills listed there. Each repository is read again about once a week. A high number says that a skill is popular, not that it is safe.

## Contributing

Bug reports, ideas and pull requests are welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md). Please report security problems as described in [SECURITY.md](SECURITY.md), not in a public issue.

## License

[MIT](LICENSE) © 2026 Waseem Anjum

<div align="center">

<img src="apps/desktop/icon.svg" width="112" alt="Prowess logo">

# Prowess

**One place for everything your AI agents use: skills, MCP servers and plugins.**

Find, install, update, check and remove them for Claude Code, OpenAI Codex, GitHub Copilot, Gemini CLI, OpenCode, Cursor and 31 more agents, from one desktop app or the command line.

[![Website](https://img.shields.io/badge/website-prowess.fabwaseem.com-17324d)](https://prowess.fabwaseem.com)
[![Release](https://img.shields.io/github/v/release/fabwaseem/prowess?color=c77700)](https://github.com/fabwaseem/prowess/releases)
[![CI](https://github.com/fabwaseem/prowess/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/fabwaseem/prowess/actions/workflows/ci.yml)
[![License: AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-blue)](LICENSE)
![Windows, macOS and Linux](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-555)

[Website](https://prowess.fabwaseem.com) · [Install](#install) · [Quick start](#quick-start) · [Supported agents](#supported-agents) · [Commands](#commands) · [FAQ](#faq) · [Docs](#documentation)

</div>

![Home of the Prowess desktop app: skills, MCP servers and plugins side by side, what needs attention, and what each AI agent has](docs/images/home.png)

## What is Prowess?

Three things extend an AI coding agent:

| | What it is | What Prowess does with it |
|---|---|---|
| **Skills** | Folders with a `SKILL.md` file that teach an agent how to do something | Installs them from GitHub, websites and folders, for every agent at once, and keeps them up to date |
| **MCP servers** | Programs and online services that an agent can use as tools | Adds them once and writes them into the settings of each agent, in its own format |
| **Plugins** | Packages for one agent, with skills, commands, hooks, servers and connectors in them | Shows what is inside before the agent installs them, and lists those of all agents together |

Every agent keeps these in different places, and nothing tells you what is there, where it came from, or whether it is safe. Prowess does.

## Features

**Discover**

- **Skills.** More than 100,000, the most installed first, and a search over the repositories and websites you add.
- **MCP servers.** Everything in the official MCP registry, more than 100,000, sorted by the stars of its publisher's repository, with filters for verified publishers, no key needed, and online or local. Or paste what a server's instructions say, whichever agent they are for.
- **Plugins.** The public lists for Claude Code, Codex, Copilot, Gemini CLI, Qwen Code, Grok Build and Factory Droid, and the marketplaces you have added.
- **The same everywhere.** Topics, filters and sorting work alike, and `prowess discover` looks through all three.

![Skills in the Prowess desktop app, the most installed first, with topics, filters and danger signs](docs/images/discover-skills.png)

![MCP servers of the official registry in the Prowess desktop app, sorted by GitHub stars, with topics and filters](docs/images/discover-servers.png)

**Manage**

- **One place for all agents.** See everything that is installed and which agent has it. Give a skill or a server to one more agent with a click, and turn plugins off, or servers where the agent allows it, without losing them.
- **What belongs together stays together.** Prowess shows which skills and MCP servers work together, and removes or restores them as one.
- **Undo.** Changes to skills and MCP servers can be taken back. Skills you edited are not overwritten unless you say so, and then a backup is kept. If a change is interrupted, the next command repairs it.
- **Versions and dependencies.** Ask for a version range, update when you want to, and let skills require other skills.
- **Conflict detection.** Claude Code prefers your personal copy of a skill, OpenCode the project's. `prowess doctor` tells you which one each agent uses.

![A skill in the Prowess desktop app: which agents can use it, its instructions, files and safety check](docs/images/skill.png)

**Stay safe**

- **Checked before it is installed.** Prowess reads instructions, scripts, commands and hooks, shows the file and line of anything suspicious, and blocks the few patterns that have no innocent use. It never runs code from a skill.
- **Keys stay out of shared files.** The keys of a server go into environment variables wherever the agent can read them.
- **Policies for teams.** [Rules](docs/PROJECT-FILE.md#policies) limit sources, versions and risk, on your computer and in CI.
- **Private.** No account and no telemetry. Lists are searched on your computer.

**Work together**

- **Reproducible projects.** `prowess.toml` lists the skills and MCP servers a project needs. `prowess.lock` records the commit and checksum, so everyone on a team gets the same ones.
- **Works with your agent.** Over MCP, agents can search for skills, MCP servers and plugins, and suggest them. Only you can install them.

## Install

Prowess needs [`git`](https://git-scm.com/downloads).

### Command line

It comes with the desktop app below. For the command line alone, on macOS (Apple silicon) and Linux with [Homebrew](https://brew.sh):

```sh
brew tap fabwaseem/prowess https://github.com/fabwaseem/prowess
brew install fabwaseem/prowess/prowess
```

On Windows with [Scoop](https://scoop.sh):

```sh
scoop bucket add prowess https://github.com/fabwaseem/prowess
scoop install prowess/prowess
```

Or download the file for your system from the [latest release](https://github.com/fabwaseem/prowess/releases/latest), unpack it, and put `prowess` in a folder on your `PATH`.

| System | File |
|---|---|
| Windows (x64) | `prowess-…-x86_64-pc-windows-msvc.zip` |
| Windows (ARM64) | `prowess-…-aarch64-pc-windows-msvc.zip` |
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
| Windows (x64, ARM64) | `…-setup.exe` | Choose **More info**, then **Run anyway** |
| macOS 14.5 or newer (Apple silicon) | `….dmg` | Open it once, then allow it in **System Settings → Privacy & Security** |
| Ubuntu 22.04, Debian 13 or newer | `….deb` | |
| Fedora | `….rpm` | |

On other systems you can [run it from source](apps/desktop/README.md).

## Quick start

The app begins with what your agents have, what stands out, and what to do next. In a terminal, this shows the same and changes nothing:

```sh
prowess start
```

To find something new in the app, choose **Skills**, **MCP servers** or **Plugins** under *Discover*. In a terminal, look through all three at once:

```sh
prowess discover postgres
```

Install a skill, add a server, or install a plugin:

```sh
prowess install anthropics/skills/internal-comms --agent claude,codex
prowess server add io.github.owner/server --agent claude,codex
prowess plugin install code-review@claude-plugins-official
```

You see the plan before anything changes:

```console
$ prowess install anthropics/skills/internal-comms --agent claude,opencode
install internal-comms c82f95b from github:anthropics/skills
    for claude-code, opencode
    .claude/skills/internal-comms
in D:\code\my-project
Go ahead? [y/N] y
Done. Undo with `prowess rollback`.
```

Add `--global` for all your projects. What you have already shows up by itself: `prowess list`, `prowess server list` and `prowess plugin list`. `prowess adopt` takes over skills that `npx skills` or `gh skill` installed. The desktop app does that by itself for every skill that is exactly what its source has.

## Supported agents

37 agents, and any other that you [describe](#commands) yourself. All but Claude Desktop have skills here, and all but Roo Code, DeepSeek Harness and ZCode their MCP servers. The app shows only those installed on your computer.

| | Agents |
|---|---|
| **Tested** | [Claude Code](https://code.claude.com/docs), [OpenAI Codex](https://github.com/openai/codex), [GitHub Copilot](https://github.com/features/copilot/cli), [Gemini CLI](https://github.com/google-gemini/gemini-cli), [OpenCode](https://opencode.ai), [Cline](https://cline.bot), Kilo Code, Goose, OpenClaw, Grok Build, Qoder |
| **MCP servers tested, skills follow the documentation** | Factory Droid, Qwen Code, Pi, Augment, CodeBuddy, Oh My Pi |
| **Follow the documentation** | Claude Desktop (MCP servers only), Cursor, Windsurf, Antigravity, Kiro, Amp, JetBrains Junie, Hermes Agent, OpenHands, Kimi Code, Mistral Vibe, Crush, Zed, Warp, Trae, MiniMax Code, MiMo Code, DeepSeek Harness, ZCode, Roo Code |
| **Plugins too** | Claude Code, Codex, Copilot, Gemini CLI, Qwen Code, Qoder, Grok Build, Factory Droid; shown only for OpenCode |

*Tested* means that the real program listed what Prowess had installed. Versions, folders, methods and gaps are in [COMPATIBILITY.md](COMPATIBILITY.md).

## Commands

| Command | What it does |
|---|---|
| `prowess discover words` | Look for skills, MCP servers and plugins; `--only servers` for one kind, `--trending` for what grows the fastest |
| `prowess server …` | [Manage MCP servers](#manage-mcp-servers) |
| `prowess plugin …` | [Manage plugins](#manage-plugins) |

For skills:

| Command | What it does |
|---|---|
| `prowess inspect owner/repo` | Show what a source offers |
| `prowess install owner/repo/skill` | Install a skill into this project, or with `--global` for your account |
| `prowess install owner/repo@^1.2 --all` | Install everything in a source, within a version range |
| `prowess install web:example.com --all` | Install from a website that publishes skills |
| `prowess popular`, `popular react` | List the most installed skills, or those that fit your words |
| `prowess list`, `status` | Show what is installed, and what was edited or is missing |
| `prowess migrate gemini-cli antigravity` | Give one agent the skills and MCP servers that another one has |
| `prowess give pdf docx --agent codex` | Give installed skills to one more agent |
| `prowess outdated`, `update` | Look for new versions, then update |
| `prowess disable`, `enable` | Hide a skill from agents for a while |
| `prowess remove` | Remove a skill; `--all-copies` also takes those of other tools, `--with-servers` the MCP servers that go with it |
| `prowess rollback` | Undo the last change |
| `prowess audit`, `validate` | Look for danger, or check against the specification |
| `prowess doctor` | Find out why something does not work; `--fix` deletes dead links |
| `prowess tree`, `why` | Show which skills need which |
| `prowess adopt` | Take over skills that another tool installed |
| `prowess source add owner/repo`, `search words` | Search your sources offline |
| `prowess recommend` | Find skills that fit this project |
| `prowess set` | Turn skills, servers and plugins on and off together |
| `prowess instructions` | See which agent reads which `AGENTS.md` or `CLAUDE.md`, and share one with all |
| `prowess agents`, `prowess agents add <name>` | Which agents are here; describe one that Prowess does not know |
| `prowess grep <words>` | Search what is installed, also inside the files |
| `prowess label` | Your own favourites, tags and notes |
| `prowess setup save <file>`, `prowess setup load <file>` | Take everything of your account to another computer, without the keys |
| `prowess report` | Facts for a bug report, without anything private |
| `prowess suggestions` | Accept or dismiss what your agents asked for |
| `prowess create`, `pack` | Write a skill, or prepare skills for a website |

`prowess help <command>` explains each one, and so does [the full list](docs/COMMANDS.md).

### Manage MCP servers

```sh
prowess server search github                                  # the official MCP registry
prowess server add io.github.owner/server --agent claude,codex
prowess server add notes -- npx -y notes-mcp@1.2.0            # a program of your choice
prowess server share notes --agent gemini                     # give it to another agent
prowess server remove notes tracker                          # several at once, with one yes
prowess server list                                           # who has what
prowess server try notes                                      # does it work, and what does it bring?
prowess server undo
```

Prowess shows which files it will change, leaves everything else in them as it is, and warns about servers without a fixed version or with a key in plain text. `server check` asks npm, PyPI and GitHub whether your servers are still maintained, and [OSV](https://osv.dev) whether their packages were reported as malicious. `server try` starts a server only after your yes, uses none of its tools, and also checks the skills that it brings. All this works with 34 agents, among them Claude Code, Codex, GitHub Copilot, OpenCode, Cline and Cursor; [COMPATIBILITY.md](COMPATIBILITY.md#mcp-servers) says which of them were tested.

### See what fills the context

```sh
prowess context                                               # for every agent on this computer
prowess context --agent claude --all
```

Every skill, server and plugin adds to what an agent reads before you have asked it anything. `prowess context` estimates how much, by what each agent's documentation says it lists, and says when Claude Code or Codex has more skills than its list has room for. Servers are counted once `prowess server try` has tested them. The app shows the same on the page Context.

### Manage plugins

![Plugins for Claude Code in the Prowess desktop app, the most popular first](docs/images/discover-plugins.png)

```sh
prowess plugin list                                           # of every agent, and what is in them
prowess plugin search review
prowess plugin install code-review@claude-plugins-official    # shows what it brings, then asks
prowess plugin disable code-review
prowess plugin remove code-review
```

A plugin can run commands by itself, so Prowess shows its hooks, servers and danger signs before you agree. Your agent then does the work with its own command. That means it needs to be installed, and `prowess rollback` cannot undo it. [COMPATIBILITY.md](COMPATIBILITY.md#plugins) says what works with which agent.

### Share a setup with your team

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

With [pre-commit](https://pre-commit.com), the same checks run before each commit, with the `prowess` that you have installed:

```yaml
repos:
  - repo: https://github.com/fabwaseem/prowess
    rev: v0.10.0
    hooks: [{ id: prowess-audit }, { id: prowess-policy }, { id: prowess-status }]
```

`prowess bom` writes a list of everything installed as CycloneDX or SPDX.

GitHub code scanning can read `prowess.sarif`. For exit codes and JSON output, see [API.md](API.md).

### Let your agent suggest things (MCP)

```sh
claude mcp add prowess -- prowess mcp
```

A connected agent can search your sources, the MCP registry and the plugins for your agents, read a skill's safety check, and suggest what would help. The suggestion waits until you accept it in the app or with `prowess suggestions`. This was tested with Claude Code. Other agents that speak MCP need `prowess mcp` as the command.

To teach an agent the command line as well, give it the skill from this repository. It tells the agent to show you every plan first:

```sh
prowess install fabwaseem/prowess/prowess --global
```

## FAQ

### Where do Claude Code, Codex and other agents look for skills?

Claude Code reads `.claude/skills` in a project and `~/.claude/skills` for your account. Codex reads `.agents/skills` and `~/.agents/skills`. [COMPATIBILITY.md](COMPATIBILITY.md) lists the folders of every supported agent.

### Can I use the same skill in several agents?

Yes. `prowess install owner/repo/skill --agent claude,codex` puts it in as few folders as those agents need.

### Is it safe to install skills, MCP servers and plugins from the internet?

Treat them like code from a stranger. A skill tells your agent what to do, and a server or plugin can do whatever you can. Prowess checks each one before it is installed and shows what it found, but no check can prove that something is safe. Read what it does first. [SECURITY.md](SECURITY.md) explains what Prowess protects against and what it cannot.

### How is it different from `npx skills`, `gh skill` or APM?

[`npx skills`](https://github.com/vercel-labs/skills) supports many more agents, [`gh skill`](https://cli.github.com/manual/gh_skill) comes with the GitHub CLI, and [APM](https://github.com/microsoft/apm) also manages other things than skills. [CC Switch](https://github.com/farion1231/cc-switch) is the better choice for changing model providers and keys. Our comparisons, of [package managers](docs/research/LANDSCAPE.md) and of [apps](docs/research/FUTURE.md#other-tools), say where each is stronger.

### Does Prowess send any data?

No usage data. The lists of skills and MCP servers are files on GitHub, the same for everybody, and are searched on your computer. Prowess contacts the sources you use, and the MCP registry when you choose a server or run `prowess server search`. The desktop app also looks up the sources of skills that other tools installed, and asks GitHub for new versions of itself; both can be turned off.

## Documentation

On the website: [prowess.fabwaseem.com/docs](https://prowess.fabwaseem.com/docs). Or here:

- [First steps](docs/GUIDE.md) and [all commands](docs/COMMANDS.md)
- [Write, test and publish a skill](docs/WRITING.md)
- [Features](FEATURES.md) and [roadmap](ROADMAP.md)
- [Project file and policies](docs/PROJECT-FILE.md)
- [Links that open Prowess](docs/LINKS.md)
- [Compatibility](COMPATIBILITY.md)
- [Exit codes and JSON output](API.md)
- [Architecture](ARCHITECTURE.md) and [decisions](DECISIONS.md)
- [Changelog](CHANGELOG.md)

### Where do the install counts and stars come from?

The counts of skills come from [skills.sh](https://www.skills.sh), which counts installs made with `npx skills`. Once a day a [workflow](.github/workflows/catalogue.yml) reads its public pages and checks the skills listed there. Each repository is read again about once a week.

*Trending* is what has grown the most for its size in the last week counted. For the 600 most installed skills that is the week on skills.sh, for plugins of Claude Code the difference between two of the [counts that Anthropic publishes](https://github.com/anthropics/claude-plugins-official/tree/stats). For everything else it is the difference between our own daily lists, installs for skills and GitHub stars for servers.

The MCP registry counts nothing. Prowess shows the GitHub stars of a server's repository, but only if the repository belongs to whoever published the server; *verified* means that GitHub has checked that organisation. The install counts of Claude Code plugins are published by Anthropic.

A high number says that something is popular, not that it is safe.

## Founder

<img src="https://github.com/fabwaseem.png?size=160" width="80" align="left" alt="Waseem Anjum">

**[Waseem Anjum](https://fabwaseem.com)** founded and builds Prowess. Full stack and AI automation engineer in Lahore, Pakistan, working on AI agents, MCP servers and web products.

[Website](https://fabwaseem.com) · [GitHub](https://github.com/fabwaseem) · [LinkedIn](https://www.linkedin.com/in/fabwaseem/) · [X](https://x.com/fabwaseeem) · [YouTube](https://www.youtube.com/@fabwaseem)

<br clear="left">

## Contributing

Bug reports, ideas and pull requests are welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md). Please report security problems as described in [SECURITY.md](SECURITY.md), not in a public issue.

## License

Copyright © 2026 [Waseem Anjum](https://fabwaseem.com). Prowess is free software under the [GNU Affero General Public License, version 3](LICENSE).

You may use, study, change and share it. If you share it or a changed version, or let others use a changed version over a network, you have to give them its source code under the same licence and keep the copyright notices. That holds however the copy was made, also by an AI tool: see [NOTICE](NOTICE) and [AGENTS.md](AGENTS.md). It comes without any warranty.

Versions up to 0.6.2 were released under the MIT licence, and those copies stay under it.

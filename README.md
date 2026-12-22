<p align="center"><img src="apps/desktop/icon.svg" width="104" alt=""></p>
<h1 align="center">Prowess</h1>
<p align="center">See, install and check the skills of all your AI agents in one place.<br>For Windows, macOS and Linux. Open source, without an account.</p>

![The Prowess app: every skill, the agents that can use it, and the files of one](docs/images/skills.png)

A package manager for AI agent skills. It installs `SKILL.md` folders for Claude Code, Codex, OpenCode, Copilot, Gemini CLI and others, and can always tell you what is installed, where it came from, and which copy your agent will use.

> **Early version.** The command line works and is tested on Windows, Linux and macOS. The desktop app is newer.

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
- **It gives everyone the same skills.** `prowess.toml` says what a project wants, `prowess.lock` records commit and checksum. Skills can require other skills.
- **It can enforce rules.** A [policy](docs/PROJECT-FILE.md#policies) limits sources, versions and risk, for a project or a whole organisation.
- **It is only a program.** No account, no background process, no telemetry. The app asks GitHub once a day for a new version, unless you turn that off. It never runs anything from a skill.

## Install

You need `git`.

**The desktop app** will be on the [releases page](https://github.com/fabwaseem/prowess/releases) from version 0.2.0 on: `-setup.exe` for Windows, `.dmg` for macOS 14.5 or newer on Apple silicon, and `.deb` for Ubuntu 22.04 and Debian 13 or newer. It tells you when there is a new version, and installs it when you say so. The packages are not signed by Microsoft or Apple. On Windows, choose **More info**, then **Run anyway**. On macOS, open it once, then allow it under **Privacy & Security** in the settings. Until then, [run it from source](apps/desktop/README.md).

**The command line.** Published versions are on the [releases page](https://github.com/fabwaseem/prowess/releases), for Windows and Linux on x64, and Linux and macOS on ARM. Unpack one and put `prowess` in a folder on your `PATH`. The programs are not signed, so Windows and macOS may warn you; `SHA256SUMS` and `gh attestation verify <file> --repo fabwaseem/prowess` show that a download was built here.

To build it yourself, use [Rust](https://rustup.rs) 1.89 or newer:

```sh
cargo install --locked --path crates/prowess-cli
```

## Use

| | |
|---|---|
| `prowess inspect owner/repo` | See what a source offers |
| `prowess install owner/repo/skill` | Install into this project; `--global` for your account |
| `prowess install owner/repo@^1.2 --all` | Everything in a source, within a version range |
| `prowess install web:vercel.com --all` | From a website that publishes skills |
| `prowess init`, then `prowess install` | List a project's skills in `prowess.toml`, and install them |
| `prowess tree`, `why` | See which skills need which |
| `prowess disable`, `enable` | Take a skill away from the agents for a while |
| `prowess adopt` | Take over what `npx skills` or `gh skill` installed |
| `prowess outdated`, `update` | Check, then update |
| `prowess status` | Has anything been edited or gone missing? |
| `prowess audit`, `validate` | Look for danger; check against the specification |
| `prowess doctor` | Find out why something does not work |
| `prowess rollback` | Undo the last change |
| `prowess policy` | Check what is installed against the rules |
| `prowess source add owner/repo`, then `search words` | Search offline |
| `prowess recommend` | Search those sources for what this project uses |
| `prowess suggestions` | Accept or dismiss what your agents asked for |
| `prowess create name -d "what and when"` | Start a skill of your own |
| `prowess pack skills --out site` | Prepare a folder of skills for a website |

`prowess help <command>` has the rest. For PowerShell completions:

```powershell
prowess completions powershell | Out-String | Invoke-Expression
```

### Let your agent ask for skills

![What agents ask for, next to all skills](docs/images/suggestions.png)

```sh
claude mcp add prowess -- prowess mcp
```

A connected agent can search the sources you added, look at a skill's safety check, and suggest it. It cannot install anything through this connection: a suggestion waits until you accept it with `prowess suggestions` or in the desktop app. Checked with Claude Code; other agents that speak MCP need `prowess mcp` as the command.

### In CI

```sh
prowess install --frozen   # exactly the lockfile, or fail
prowess status             # exit 5 if files differ from it
prowess audit --sarif prowess.sarif   # exit 4 on high or critical findings
prowess policy             # exit 4 if a rule is broken
```

`prowess.sarif` can be given to GitHub code scanning. Exit codes and JSON output are described in [API.md](API.md).

## Supported agents

Claude Code, OpenCode, Codex, Copilot, Gemini CLI and Cline are checked against the real programs. Windsurf and Roo Code follow their documentation. Cursor's folders come from other tools and may be wrong. Details: [COMPATIBILITY.md](COMPATIBILITY.md).

## Alternatives

[`npx skills`](https://github.com/vercel-labs/skills) supports many more agents. [APM](https://github.com/microsoft/apm) has manifests, dependencies and policy. [`gh skill`](https://cli.github.com/manual/gh_skill) is built into the GitHub CLI. The [comparison](docs/research/LANDSCAPE.md) says where each is stronger.

## Project

[Roadmap](ROADMAP.md) · [Project file and policies](docs/PROJECT-FILE.md) · [Features](FEATURES.md) · [Architecture](ARCHITECTURE.md) · [Security](SECURITY.md) · [Decisions](DECISIONS.md) · [Contributing](CONTRIBUTING.md)

## Licence

[MIT](LICENSE).

# Features

`[x]` built, with an automated test · `[~]` partly built, the text says what is missing · `[ ]` not built.

## Installing (Phase 1)

- [x] Sources: GitHub, GitLab, any git URL over HTTPS or SSH, local folders, and `.skill`, `.zip` and `.tar.gz` files. HTTPS was also tried by hand against GitHub; SSH and GitLab only have their parsing tested
- [x] One skill, several, or every skill in a source
- [x] Follow a branch, a tag, a commit or a version range such as `^1.2`
- [x] Smallest set of folders that covers the chosen agents
- [x] Show the plan first; `--dry-run`; approval required
- [x] Refuse to replace edited skills, unmanaged folders and links
- [x] Adopt a folder whose content is already identical
- [~] Interactive choice when a source has several skills: built and tried by hand in a Linux terminal, no automated test
- [x] `adopt` skills that `npx skills` installed, without changing them, also older versions
- [x] Download only the skills that are needed
- [x] `adopt` skills that `gh skill` installed. Its notes in `SKILL.md` are removed; `rollback` brings them back. Tested with files in its format, not with the program itself

## Keeping (Phase 1)

- [x] `list`, `info`, `remove`, including skills from other tools in the lists
- [x] `outdated` and `update`, with changed files and *new* findings shown
- [x] `disable` and `enable` a skill without forgetting it
- [x] Notice moved tags, skills gone from their source, and unreachable sources
- [x] Lockfile with commit and checksum; `install --frozen` for CI
- [x] `status`: compare every installed file with the lockfile
- [x] `history` and `rollback`, which can itself be rolled back
- [x] Recovery from an error or crash at any step
- [x] Several processes at once
- [x] `prowess.toml`, kept in step by every command, comments included (Phase 3)
- [x] Skills that require others: one version for everyone, or a message that names who wants what (Phase 3)
- [x] `tree` and `why` (Phase 3)
- [x] Several projects in one repository: `--recursive` (Phase 2)
- [ ] Optional requirements, changelogs, importing `apm.yml` (Phase 3)

## Checking (Phase 1)

- [x] `validate` against the Agent Skills specification
- [x] `audit` of prose and code for installed skills, sources and folders
- [x] Critical findings block installation
- [x] `doctor`: which copy of a skill each agent uses, damaged installs, and broken links, which `--fix` deletes
- [x] `inspect` a source without installing
- [x] Policies for an organisation and a project, with exceptions that expire (Phase 4)
- [x] Packages of MCP servers that were reported as malicious, from OSV, also those of plugins. Tried with a real report. There is no such list for skills and plugins that is checked and names repositories
- [x] Hooks outside of plugins: shown and checked, with the scripts they start. Written after the documentation of 15 agents, and not tried with each of them
- [x] Take over `apm.yml` and `skills-lock.json`. Tried with an `apm.yml` for real packages
- [x] Recommendations for a project across skills, servers and plugins
- [x] Write a skill in the app, with a check while typing
- [x] Test whether a skill starts when it should. Tried with Claude Code
- [x] Publish a new version: check, notes and tag in one command
- [x] Share a set with somebody who has other agents
- [x] How a skill is made, skills that compete, and what is new in an update
- [x] Make a plugin from skills and servers. Tried: Claude Code installs it, and it fits the published schemas of Agent Plugins 1.1
- [x] Keys of servers in the system's safe. Tried for real on Windows and with GNOME Keyring on Linux; on macOS only by the tests, with a stand-in
- [x] A second opinion from a model. Tried for real with Claude Code; Ollama after its documentation, against a stand-in
- [x] Memories and later tasks of agents, and a search for what is left of something that was removed. Tried with Claude Code; the others after their documentation. Not looked at: databases, scheduled tasks of the system, `crontab`
- [x] `bom`: everything installed as CycloneDX 1.6 or SPDX 2.3. Checked with the validators of both
- [x] Hooks for `pre-commit`. Tried with the real one
- [x] SARIF for GitHub code scanning (Phase 4). Checked by a test, not yet uploaded to GitHub
- [ ] Quality score, author-defined checks, and rules measured on labelled samples (Phase 4)
- [x] A GitHub Action that checks a repository, `action.yml` (Phase 4)

## Finding (Phase 1)

- [x] `search` over repositories and websites you add, without a network
- [x] Websites that publish an Agent Skills index, version 0.2.0: `web:example.com`. Tried by hand with Cloudflare and Vercel, on Windows and Linux (Phase 5)
- [x] `recommend` from the project's own files, each with its evidence (Phase 4)
- [x] Every skill that skills.sh has counted, every server of the MCP registry and five public lists of plugins, each with topics, filters and sorting
- [x] `discover`: one search over all three
- [x] Trending: what has grown the most for its size in a week, for skills, MCP servers and Claude Code plugins, where the numbers exist
- [ ] Registries with versions (Phase 5)

## MCP servers

- [x] List, add, share, replace, remove, switch on and off, and undo, for 34 agents. Not every agent can switch a server off
- [x] Change, share or remove several skills, servers or plugins at once
- [x] Find servers whose package or source is deprecated, archived or blocked, for npm and PyPI. Age alone is not taken as a sign. Containers, websites and NuGet are not covered
- [x] From the official registry, a command, an address, or pasted settings of any agent
- [x] The registry as a list, by GitHub stars where the publisher owns the repository
- [x] Keys as environment variables; warnings about open versions, shells, plain keys and unencrypted addresses
- [x] Skills and servers that belong together, removed and restored as one
- [x] Test a server after a yes: whether it works, its tools and what they take, and why it fails. Servers that still use the old way to connect with server-sent events cannot be tested
- [x] First start: what was found, what stands out, and what to do next, in the app and with `prowess start`
- [x] Context cost: what each skill, server and plugin adds to the start of a conversation, for each agent, estimated, with a warning when the list of skills is too long. Servers inside plugins are not counted
- [x] Skills that a server brings: listed, checked, and compared with the last test
- [x] In `prowess.toml`, for everyone on a project; in `status`, `doctor`, `audit` and SARIF
- [x] Policies for servers: allowed sources, exact versions, risk, exceptions

## Plugins

- [x] List the plugins of nine agents with everything they bring
- [x] Turn on and off, install, update and remove with the agent's own command, for eight agents. Not every one of them can do all of it
- [x] Contents and danger signs before an install, and a comparison afterwards
- [x] Five public lists for seven agents, and the marketplaces the user has added
- [x] Policies: sources, commits, severity, agents
- [~] Connectors: shown, with a link to the account where they are managed. No agent lets another program change them
- [x] Install counts from Anthropic, stars from Gemini's gallery
- [ ] Plugins in `prowess.toml`
- [ ] Changing the plugins of OpenCode and Cline

## Agents

- [x] Give one agent the skills and MCP servers of another, such as Antigravity those of Gemini CLI. Plugins, hooks and instructions are not part of it
- [x] 37 agents in the table, detected by their program, app or extension
- [x] Own agents: a folder for skills and a JSON file for servers, for the user and in projects
- [x] Skills checked against the real programs of eleven agents
- [x] Default agents for the user or for a project: `agents --set-default`
- [ ] The other agents checked the same way. Some need an account

See [COMPATIBILITY.md](COMPATIBILITY.md).

## Command line (Phase 1)

- [x] `--json` for every command except `completions`, stable exit codes
- [x] `--quiet`, `--verbose`; no colour when piped or with `NO_COLOR`
- [x] Text from skills cannot send control codes to the terminal
- [x] Completions for PowerShell, Bash, Zsh and Fish
- [~] Progress: one line per step, no percentages

## Later

- [x] Instructions for agents, such as `AGENTS.md`: who reads which, edit, compare, share and put back, for the account or a project. Which files each agent reads is from its documentation, not from a test
- [x] Plugins that a project needs, listed in `prowess.toml`
- [x] What an MCP server says about its tools now and did not say at the last test
- [x] One search over everything installed, also inside the files (`prowess grep`, Ctrl K)
- [x] Own favourites, tags and notes for skills, servers and plugins
- [x] `prowess://` links for skills, servers and plugins. They show, after a question, and never install
- [x] Moving to another computer: a setup in a file, a folder or a private repository, without keys. Loading never replaces what is there. It goes to a user account, not into a project
- [x] Sets: skills, MCP servers and plugins under one name, turned on and off together, for the account or a project
- [~] Desktop application, with equal pages for skills, MCP servers and plugins: see, inspect, compare, find, install, update, share between agents, disable, remove and undo; taking over skills by itself; projects; suggestions from agents; own skills. Packages exist from 0.2.0 on; see [what is missing](docs/roadmap/phase-6.md) (Phase 6)
- [x] MCP server with which an agent searches for skills, servers and plugins and suggests them, and a person decides. The connection was checked with Claude Code 2.1.337 (Phase 7)
- [x] `create` a skill, and `pack` a folder of them for any website (Phase 5)

What comes next is in the [roadmap](ROADMAP.md), and everything we could add in the [list of ideas](docs/roadmap/ideas.md).

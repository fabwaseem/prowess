# The project file, required skills and policies

## `prowess.toml`

What a project wants, written by people. `prowess.lock` records exactly what that led to. Commit both.

```toml
agents = ["claude-code", "codex"]   # optional: who gets the skills, for everyone on the project

[skills]
pdf = "anthropics/skills"           # newest version of the default branch
review = "owner/repository@^1.2"    # newest version tag in this range
tables = "https://git.example.com/team/skills.git#v2.0.0"
wrangler = "web:developers.cloudflare.com"   # a website that publishes skills
ours = "./skills/ours"              # a folder in this project

[servers]                           # MCP servers, see below
docs = "https://mcp.example.com/mcp"
browser = { command = "npx", args = ["-y", "@playwright/mcp@1.2.3"] }
```

The format is stable. What stands in a file today will mean the same in every later version of Prowess, and new keys may be added. If that ever has to change, the file says `format = 2` at its top, and a version that does not know it stops instead of guessing. Without the line it is format 1.

`prowess init` writes one from what is installed. It is optional: without it, the lockfile is enough.

| Command | With a `prowess.toml` |
|---|---|
| `install` | Installs what is listed and missing, or listed with another source or version |
| `install --prune` | Also removes what is not listed |
| `install --frozen` | Uses the lockfile only, and fails with `out-of-date` if the two disagree |
| `install <source>`, `remove`, `adopt`, `rollback` | Change the file to match. Your comments and order stay |
| `agents --project --set-default claude,codex` | Sets `agents`. Applies to skills installed from then on |

A repository can hold several projects, each in a folder with its own `prowess.toml`. `install`, `status` and `policy` take `--recursive` to go through all of them. Hidden folders and `node_modules`, `target`, `vendor`, `dist` and `build` are left out.

## MCP servers

`[servers]` lists what the agents of the project should be connected to. `prowess install` writes it into the file of each agent, in that agent's own format.

```toml
[servers]
docs = "https://mcp.example.com/mcp"
tracker = { url = "https://mcp.example.com/mcp", headers = { Authorization = "Bearer ${TRACKER_TOKEN}" } }
old = { url = "https://example.com/sse", sse = true }
notes = { command = "npx", args = ["-y", "notes-mcp@1.2.0"], env = { NOTES_DIR = "docs" } }
```

- `${NAME}` is an environment variable that everyone sets for themselves. Prowess never writes a key into this file: a server with one in plain text is added to the agent, and left out here.
- There is no entry in `prowess.lock`, because the line says all there is to know. Name an exact version of a package to get the same one everywhere. `install --frozen` installs the servers too.
- `server add`, `share`, `remove` and `undo` in the project change the file to match. `rollback` takes back skills and servers that were installed together.
- `status` exits 5 if no agent has a listed server, or if one has something else under its name.
- `install --prune` also removes servers that are not listed, but only if the file has a `[servers]` table. What Claude Code keeps for you alone in this project stays.

## Plugins

`[plugins]` lists what each agent needs, by the names that its own commands use.

```toml
[plugins]
claude-code = ["review-kit@claude-plugins-official"]
```

- `prowess install` shows what is in each plugin that is missing, asks, and lets the agent install it: for the project if the agent can do that, or else for you. `prowess rollback` cannot undo it.
- Only agents that are on this computer get theirs.
- No version is pinned. The marketplace decides what there is, so look at what is shown.
- `--prune` leaves plugins alone.
- A plugin that you install for the whole project with Prowess is added to the list, and one that you remove is taken off.
- A server that you turned off in an agent stays off. Cline has no servers for a single project, so it is left out.

## Skills that need other skills

An author lists them in `SKILL.md`, separated by spaces or commas:

```yaml
---
name: release-notes
description: Writes release notes. Use when preparing a release.
metadata:
  prowess-requires: changelog owner/repository/git-history@^1.2
---
```

| Form | Meaning |
|---|---|
| `changelog` | A skill in the same source, at the same version |
| `owner/repository/skill@^1.2` | A skill from GitHub or, with `gitlab:`, GitLab |
| `skill=https://git.example.com/x.git#^1.2` | A skill from any other git address |

`metadata` is part of the Agent Skills format, so other tools ignore the line.

- Required skills are installed for the same agents, shown in the plan like all others, and removed when nothing needs them any more.
- A folder can hold only one version. The newest one that suits everybody is taken. If there is none, nothing changes and the message names who wants what.
- Prowess does not go back to an older version of a skill to find one with easier requirements. Ask for that version yourself.
- A downloaded skill cannot require a folder on your computer, and cannot change where another skill comes from.
- `prowess tree` shows the whole picture, `prowess why <skill>` explains one.

## Policies

A policy says what may be installed. `allow`, `block`, `pin`, `fail-on` and `agents` count for plugins too; exceptions do not.

```toml
allow = ["my-org/*", "anthropics/skills", "git:https://git.my-org.com/*"]
block = ["my-org/experiments"]
pin = true                  # only version tags and commits
fail-on = "high"            # audit findings from this severity on
agents = ["claude-code"]    # only these may get skills and plugins
mode = "enforce"            # or "warn"

[[exceptions]]
skill = "deploy"
rule = "pipe-to-shell"      # an audit rule, or: source, pin, agent
reason = "Official installer, read on 2026-12-01"
expires = "2027-06-30"
```

MCP servers have their own rules. Without them, any server is allowed.

```toml
[servers]                   # [policy.servers] in prowess.toml
allow = ["https://*.my-org.com/*", "npm:@my-org/*", "docker:ghcr.io/my-org/*"]
block = ["npm:some-package"]
pin = true                  # packages need an exact version
fail-on = "high"

[[exceptions]]
server = "notes"            # instead of `skill`
rule = "pin"
reason = "Our own, still changing"
expires = "2027-06-30"
```

A pattern starts with `https://`, `http://`, `npm:`, `pypi:`, `nuget:`, `docker:` or `command:`. A package is only recognised if it is started in the plain way, such as `npx -y name@1.2.3`. With another registry, unknown options or a program from a folder it counts as `command:…`, so an `allow` list does not let it through. `prowess policy --json` shows how a server is named when it is refused.

- **Organisation:** `~/.prowess/policy.toml`, or the file that `PROWESS_POLICY` names. If the variable is set and the file is missing, nothing can be installed.
- **Project:** the same settings under `[policy]` in `prowess.toml`.

A skill or server has to pass both. Nothing in a project can loosen the organisation's policy, and neither `--force` nor `--allow-critical` skips either one.

A website has no versions to pin, so `pin = true` rules all of them out.

Every install, update and rollback is checked, and `prowess policy` checks what is there already. It exits 4 when something is not allowed, so it works in CI.

`*` stands for any text and case does not matter. `block` recognises the usual ways to write a GitHub or GitLab address, but a copy under another name gets past it. Use `allow` where it matters.

A policy is a rule for people who want to follow it. Someone who controls the computer can remove the file or use another tool.

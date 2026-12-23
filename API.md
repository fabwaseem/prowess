# Interfaces

## Exit codes

| Code | Meaning |
|---|---|
| 0 | Success, nothing needs attention |
| 1 | The operation failed |
| 2 | Wrong usage |
| 3 | Approval was needed and not given |
| 4 | Blocked by a security finding or a policy, or `audit` or `policy` found something |
| 5 | Drift: `status` found changes, `outdated` found updates, `update` skipped a skill, or fetched content did not match the lockfile |

When several apply, 1 wins. A remote that could not be checked is always 1.

## JSON output

`--json` prints exactly one document on stdout. Progress and warnings go to stderr.

```json
{ "schema": 1, "command": "list", "ok": true, "data": { } }
```

```json
{ "schema": 1, "command": "install", "ok": false, "error": { "code": "blocked", "message": "…", "hint": "…" } }
```

`error.code` is one of: `usage`, `invalid-source`, `choice-needed`, `not-found`, `source`, `invalid-skill`, `no-agents`, `not-installed`, `disabled`, `settings`, `conflict`, `blocked`, `approval-needed`, `declined`, `checksum`, `stale`, `busy`, `history`, `lockfile`, `manifest`, `out-of-date`, `needed`, `no-common-version`, `policy`, `catalog`, `project`, `io`, `exists`, `too-many`, `installed`, `rollback-failed`, `plugin`, `registry`, `server-file`, `server-left`. For wrong usage, `command` is `null`.

Within schema 1, fields may be added but not removed or changed. `ok` is true when the command did its job, so `outdated` with updates is `ok: true` and exit 5.

`discover` answers with `skills`, `servers` and `plugins`, each `{ "total", "results" }`, and with `failed` for the lists that could not be had. It then exits with 1, and the others are there anyway. A result has `week` if it is known how many installs or stars came in the last week counted, for plugins inside `offer`. With `--trending` there are only those that have grown.

`server share`, `remove`, `enable` and `disable`, and `plugin update`, `remove`, `enable` and `disable`, answer for one name as they always did, and for several with `changes`, a list of the same.

`server try` answers with `plan` (what was started), `works`, `advice` and `report`: `tools`, `skills` (`null` if it offers none), `gone`, `findings`, and `trouble` with a `kind` if it does not work. It then exits with 1, although `ok` is true: the test was done.

## MCP

`prowess mcp` is a server over standard input and output, for the project it is started in. It speaks protocol version 2026-07-28 and, with `initialize`, 2025-11-25, 2025-06-18, 2025-03-26 and 2024-11-05.

| Tool | Arguments | Effect |
|---|---|---|
| `search_skills` | `query` | Searches the added sources, without a network |
| `inspect_skill` | `source`, `name` | Files and findings of one skill; downloads it from that source |
| `list_skills` | | What is installed for the project and the user |
| `suggest_skill` | `source`, `name`, `reason`, `for` | Leaves a suggestion. At most 20 wait at a time |
| `search_servers` | `query` | Searches the list of the official MCP registry |
| `suggest_server` | `name`, `reason`, `for` | Leaves a suggestion for a server on that list |
| `search_plugins` | `query` | Searches the plugins for the agents on this computer |
| `suggest_plugin` | `name`, `agent`, `reason` | Leaves a suggestion for a plugin on that list |

`source` has to be one the user has added. No tool takes a path or an address, and none installs, changes or removes anything. The words of a search stay on this computer: the lists are downloaded whole. Tools answer with JSON in a text block.

## Environment

| Variable | Effect |
|---|---|
| `PROWESS_HOME` | Moves all state |
| `PROWESS_POLICY` | The organisation's policy. The file has to exist |
| `PROWESS_MCP_REGISTRY` | Another MCP registry than the official one |
| `PROWESS_CATALOGUE` | Another address for the list of skills, in the format of `skills.json` |
| `PROWESS_SERVERS` | Another address for the list of MCP servers, in the format of `servers.json` |
| `PROWESS_PACKAGES` | Another address for `server check`; `npm/`, `pypi/` and `github/` are added to it, each in the format of the original |
| `PROWESS_PLUGINS` | Another address for the lists of plugins; `<agent>.json` and `<agent>-installs.json` are added to it |
| `NO_COLOR` | Disables colour |
| `CLAUDE_CONFIG_DIR` | Honoured for Claude Code's user directory |

## Rust

The crates are internal until `1.0`. `prowess-engine` is the intended embedding point.

## Registry protocol (Phase 5)

Reading is built, as `web:<host>`. It uses the [Agent Skills discovery draft](https://github.com/cloudflare/agent-skills-discovery-rfc): `GET /.well-known/agent-skills/index.json`, with `name`, `type`, `description`, `url` and `digest` per skill. Any static host can be a registry.

Version 0.2.0 of the draft is read; the older one has no checksums and is refused. `prowess pack` writes such an index with one `.tar.gz` per skill; the same skills always give the same bytes. It refuses skills that break the specification or have a critical finding, and leaves archives of skills that are gone.

Not built: what the draft lacks, namely versions, search, publishing and deprecation, which would be an optional API next to it:

| Endpoint | Purpose |
|---|---|
| `GET /v1/skills?q=&cursor=&limit=` | Search, cursor pagination |
| `GET /v1/skills/{publisher}/{name}` | Metadata and versions |
| `GET /v1/skills/{publisher}/{name}/{version}` | One immutable version with digest |
| `POST /v1/skills/{publisher}/{name}/{version}` | Publish, authenticated |
| `GET /v1/advisories?since=` | Withdrawn and malicious versions |

Errors follow RFC 9457. Rate limits use `429` with `Retry-After`. A client that only knows the well-known index still works.

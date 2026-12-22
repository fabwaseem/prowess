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

`error.code` is one of: `usage`, `invalid-source`, `choice-needed`, `not-found`, `source`, `invalid-skill`, `no-agents`, `not-installed`, `disabled`, `settings`, `conflict`, `blocked`, `approval-needed`, `declined`, `checksum`, `stale`, `busy`, `history`, `lockfile`, `manifest`, `out-of-date`, `needed`, `no-common-version`, `policy`, `catalog`, `project`, `io`, `rollback-failed`. For wrong usage, `command` is `null`.

Within schema 1, fields may be added but not removed or changed. `ok` is true when the command did its job, so `outdated` with updates is `ok: true` and exit 5.

## Environment

| Variable | Effect |
|---|---|
| `PROWESS_HOME` | Moves all state |
| `PROWESS_POLICY` | The organisation's policy. The file has to exist |
| `NO_COLOR` | Disables colour |
| `CLAUDE_CONFIG_DIR` | Honoured for Claude Code's user directory |

## Rust

The crates are internal until `1.0`. `prowess-engine` is the intended embedding point.

## Registry protocol (Phase 5)

Reading is built, as `web:<host>`. It uses the [Agent Skills discovery draft](https://github.com/cloudflare/agent-skills-discovery-rfc): `GET /.well-known/agent-skills/index.json`, with `name`, `type`, `description`, `url` and `digest` per skill. Any static host can be a registry.

Version 0.2.0 of the draft is read; the older one has no checksums and is refused. Not built: what the draft lacks, namely versions, search, publishing and deprecation, which would be an optional API next to it:

| Endpoint | Purpose |
|---|---|
| `GET /v1/skills?q=&cursor=&limit=` | Search, cursor pagination |
| `GET /v1/skills/{publisher}/{name}` | Metadata and versions |
| `GET /v1/skills/{publisher}/{name}/{version}` | One immutable version with digest |
| `POST /v1/skills/{publisher}/{name}/{version}` | Publish, authenticated |
| `GET /v1/advisories?since=` | Withdrawn and malicious versions |

Errors follow RFC 9457. Rate limits use `429` with `Retry-After`. A client that only knows the well-known index still works.

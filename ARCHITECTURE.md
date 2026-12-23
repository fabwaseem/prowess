# Architecture

## Shape

```mermaid
flowchart TB
  subgraph clients [Clients]
    CLI[prowess-cli]
    DESK[Desktop app · early]
    MCP[MCP server]
  end
  ENG[prowess-engine<br/>plans, transactions, lockfile, history, doctor, catalogue]
  AG[prowess-agents<br/>adapters, detection, placement]
  SRC[prowess-source<br/>source parsing, git, discovery]
  AUD[prowess-audit<br/>rules, findings]
  CORE[prowess-core<br/>SKILL.md, validation, file sets, checksums]
  CLI --> ENG
  DESK -.-> ENG
  MCP --> ENG
  ENG --> AG & SRC & AUD & CORE
  SRC --> CORE
  AUD --> CORE
```

Eight crates, not the sixteen in the original sketch. A crate exists where a dependency boundary is real: `core` does no I/O beyond reading a directory, `audit` never touches the network, only `source` runs `git`, only `plugins` runs an agent, and only `engine` writes to agent directories. New crates arrive with the phase that needs them.

| Crate | Owns | Must not |
|---|---|---|
| `prowess-core` | `SKILL.md` parsing, validation, `FileSet`, checksum, safe paths | Know about agents, git or lockfiles |
| `prowess-agents` | What each agent reads, detection, placement | Write files |
| `prowess-servers` | MCP servers in the files of each agent, the MCP registry, pasted settings, and testing a server | Decide what gets added |
| `prowess-plugins` | Plugins in the files of each agent, public lists, danger signs, the agents' own commands | Write what an agent keeps for itself |
| `prowess-source` | `owner/repo@ref` parsing, fetching, finding skills in a tree | Decide what gets installed |
| `prowess-audit` | Rules, severities, confidence | Execute anything, block anything |
| `prowess-engine` | Every state change and every policy decision | Print or prompt |
| `prowess-cli` | Arguments, prompts, rendering, exit codes | Contain package logic |

## Plan, then apply

Every mutating command builds a plan, shows it, and applies it only after approval. The plan is plain data, so `--dry-run`, `--json`, the prompt and a future desktop wizard all show the same thing.

```mermaid
sequenceDiagram
  participant U as User
  participant C as CLI
  participant E as Engine
  participant S as Source
  U->>C: prowess install owner/repo/skill
  C->>S: resolve ref, fetch commit
  S-->>C: files read from git objects
  C->>E: plan
  E->>E: validate, audit, choose directories, detect conflicts
  E-->>C: plan with findings
  C->>U: show plan, ask
  U->>C: yes
  C->>E: apply
  E->>E: stage, verify, journal, swap, write lockfile
  E-->>C: transaction id
```

## Plugins belong to the agents

A plugin is spread over an agent's cache, its settings and its own records, and only the agent knows all of it. So Prowess reads those files, but changes plugins with the agent's own command. Codex has none for turning a plugin on or off, so there one line of `config.toml` is edited.

An install looks at the files of the plugin at one commit first. Afterwards Prowess reads the agent's records again, because a command that reports success is no proof, and compares the installed files with those that were shown. None of this is in the journal: `rollback` does not cover it, and the plan says so.

## Reading from git without a checkout

A checkout can run filters, create symlinks and collide on case-insensitive disks. We never do one. The source crate fetches the file list of a single commit into a bare cache repository, then only the `SKILL.md` files, then only the skills that are needed. Content is read with `git cat-file --batch`. Servers that cannot send part of a commit send all of it. Paths are validated before anything reaches the disk.

We use the user's `git` executable, not `git2`: it already has their credentials, proxies and SSH setup. Only `https`, `ssh` and `file` transports are allowed, prompts are disabled, and submodules are never fetched.

## Transactions

```mermaid
stateDiagram-v2
  [*] --> Staged: journal opened, new files written beside the target, checksum verified
  Staged --> Prepared: steps added to the journal
  Prepared --> Applied: old directory renamed to backup, new one renamed in
  Applied --> Committed: lockfile replaced, journal marked committed
  Committed --> [*]: backups moved to history, staging removed
  Staged --> RolledBack: error or crash
  Prepared --> RolledBack: error or crash
  Applied --> RolledBack: error or crash
  RolledBack --> [*]
```

- Staging lives next to the skills directory, on the same volume, so each swap is a rename.
- One OS file lock per scope serialises writers. The OS releases it if a process dies.
- If a journal is found at the next start in state *prepared*, the change is undone. In state *committed*, cleanup is finished.
- Several directories cannot be swapped in one atomic step. A crash can leave a mixed state on disk until the next Prowess command repairs it.
- `rollback` is itself a transaction, so it can be rolled back.

## Files on disk

| Path | Contents |
|---|---|
| `<project>/prowess.toml` | What the project wants, and its policy. Commit it. |
| `<project>/prowess.lock` | Project lockfile. Commit it. |
| `~/.prowess/prowess.lock` | Lockfile for global installs |
| `~/.prowess/cache/git/` | Bare repositories. Safe to delete. |
| `~/.prowess/state/<scope>/` | Lock, journal, history with backups |
| `~/.prowess/catalog.db` | Search index. Safe to delete. |

`PROWESS_HOME` relocates all of it.

## Lockfile

```toml
version = 1

[[skills]]
name = "react-expert"
source = "github:owner/repository"
path = "skills/react-expert"
requested = "^1.2"
revision = "3f2c…40 hex"
version = "1.2.0"
checksum = "sha256:…"
agents = ["claude-code", "codex"]
targets = [".agents/skills", ".claude/skills"]
```

- Entries are sorted and carry no timestamps, so merges stay small.
- `requested` is what the user asked for; `revision` is what they got. `update` moves the second within the first.
- A disabled skill has its folders under `disabled` instead of `targets`, so that `enable` can put them back.
- `version` is copied from the matching tag or from `metadata.version`. It is the author's claim and is never used for trust.
- Unknown lockfile versions are refused, not guessed at.

### Checksum

SHA-256 over files sorted by path bytes, each fed as `path NUL length NUL content`, with CRLF turned into LF in files that have no NUL byte. This is the framing Vercel documents for `skills-lock.json` v2 and our tests use its published vectors. One difference: we also cover `metadata.json`, which that algorithm skips. `.git` and `__pycache__` are never installed or hashed.

Line-ending normalisation means a teammate on Windows with `autocrlf` does not see false edits.

## Errors

Libraries return typed errors (`thiserror`) carrying the path or source involved and, where one exists, the next step. The CLI maps them to exit codes in [API.md](API.md).

## Concurrency

The Phase 1 engine is synchronous. Work that benefits runs on a small, bounded pool of threads: resolving many remotes, hashing many skills. The web client is synchronous too (D-021).

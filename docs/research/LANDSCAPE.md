# Competitive landscape

Researched 2026-12-22 from repositories, `--help` output, issue trackers and vendor docs. Star and issue counts are GitHub API values on that date and will age. "Not stated" means the source we read did not say; it does not mean the feature is absent.

> **Updated 2026-12-23:** this page compares four package managers. It missed the desktop apps, above all CC Switch and Skills Manager. [What to build next](FUTURE.md) has them.

## Summary

| | Vercel `skills` | Microsoft APM | `gh skill` | SkillKit |
|---|---|---|---|---|
| Version read | 1.12.2 | 1.0.0 | gh 2.102.0 (2.108.0 current) | 1.24.0 |
| Language / runtime | TypeScript, Node ≥ 22.20 | Python, also native binaries | Go, inside `gh` | TypeScript, Node |
| Licence | MIT | Apache-2.0 | MIT | Apache-2.0 |
| Stars / open issues | 44,638 / 747 | 4,643 / 408 | part of `cli/cli` | 1,600 / 51 |
| Scope | Skills | Skills, plugins, MCP, hooks, prompts, agents | Skills on GitHub | Skills, plus format translation |
| Agents | 78 listed | 10 listed | 48 listed | 46 listed |
| Discovery | skills.sh index, well-known URLs | Marketplaces, git | GitHub code search | 31 bundled sources |
| Manifest | `package.json` `skills` array | `apm.yml` | none | not verified |
| Lockfile | `skills-lock.json` v2: commit and content hash | `apm.lock.yaml`: commit and per-file hashes | Shares Vercel's global lock; provenance injected into `SKILL.md` | not verified |
| Transitive dependencies | npm packages only | yes | no | not verified |
| Version ranges | git ref pins | git semver | `--pin` | not verified |
| Local-edit handling | Reports `modified` | Drift detection | **Update deletes added files** ([cli#14647](https://github.com/cli/cli/issues/14647)) | not verified |
| Rollback command | none documented | none documented | none | not verified |
| Install-time scan | Remote audit via skills.sh, public GitHub only | Hidden Unicode only, offline | none | Built-in scan |
| Policy | config file | `apm-policy.yml`, inherited | none | not verified |
| Telemetry | On by default | not verified | `gh` policy | not verified |

SkillKit's last push was 2026-06-02. Its lockfile and policy behaviour was not examined, so those cells are left open rather than guessed.

## What each one teaches us

### Vercel `skills`
- **Adopt:** source syntax (`owner/repo`, `/tree/` URLs, git URLs), exit code 1 on failed checks, archive size caps, refusing cross-host submodules, the documented content-hash algorithm with test vectors.
- **Improve:** audits are remote and off when telemetry is off, so private repositories get none. Ours run locally for every source.
- **Demand signals:** most-reacted open issues are lockfile restore (#549, 50), versioning (#11, 32), enable/disable (#634, 27), manifest plus shared cache (#165, 25), custom paths (#222, 23). Some have since shipped but stay open.
- **Avoid:** skipping `metadata.json` in the hash. A changed file there would go unnoticed.

### Microsoft APM
The strongest competitor. It has a manifest, lockfile, transitive resolution, inherited policy, CycloneDX/SPDX export and Dependabot support.
- **Adopt:** lockfile fields named by users are *self-asserted* and never used for trust; warn-then-block policy rollout; policies that children may tighten but not loosen.
- **Improve:** its scan "looks for hidden characters, not intent". We add behavioural rules with evidence and confidence.
- **Do not chase:** managing MCP, hooks and plugins. Competing on breadth would lose; competing on skills depth is realistic. *Revised: users asked for one place for everything, so MCP servers came with 0.2.0 and plugins with 0.5.0 (D-039).*

### `gh skill`
- **Adopt:** installing once per shared directory; `preview` before install.
- **Improve:** `update` exits 0 when a repository cannot be resolved ([cli#15092](https://github.com/cli/cli/issues/15092)); no remove command ([cli#13706](https://github.com/cli/cli/issues/13706)); byte-identical duplicates rejected as conflicts ([cli#14827](https://github.com/cli/cli/issues/14827)).
- **Avoid:** writing provenance into `SKILL.md`. It changes the file the author published, so the installed copy no longer matches its source.

### SkillKit
- **Adopt:** stack-aware recommendations and an easy first run.
- **Avoid:** translating formats that agents no longer need. Most targets now read `SKILL.md` directly.

### Anthropic skills and the Agent Skills specification
`anthropics/skills` is a content repository, not a package manager. The specification defines what is *inside* a skill directory. It does not define install locations, versions, dependencies or registries. Those gaps are where package managers differ.

## Registries and discovery

- **skills.sh** is Vercel's index, ranked by installs.
- **Cloudflare's discovery RFC** (draft 0.2.0) defines `/.well-known/agent-skills/index.json` with a SHA-256 digest per artifact. Phase 5 builds on this instead of a new protocol.
- Aggregator sites publish very large, inconsistent catalogue counts. We do not repeat them.

## Security research

| Finding | Source |
|---|---|
| 157 confirmed malicious of 98,380 skills (0.16%) | [arXiv 2602.06547](https://arxiv.org/abs/2602.06547) |
| 84.2% of the vulnerabilities in those were in `SKILL.md`, 8.5% in scripts | same, v1 |
| Static patterns alone had about 1% precision for *malicious* skills at corpus scale | same, v1 |
| 26.1% of 31,132 skills had at least one *vulnerability* pattern | [arXiv 2601.10338](https://arxiv.org/html/2601.10338v1) |
| Static patterns alone: precision 71.4%, recall 91.2% on 200 labelled skills | same |
| Main techniques: links to hosted malware, obfuscated exfiltration, instructions to disable protections | [arXiv 2605.28588](https://arxiv.org/html/2605.28588) |

Design consequences: scan the prose, not only the scripts; report evidence, never a verdict; block only on the few patterns with almost no benign use. Several of these figures were read through summaries of long papers and should be rechecked before being quoted elsewhere.

## Where Prowess can be better

1. **It knows which copy the agent will load.** Precedence differs by agent (see [COMPATIBILITY.md](../../COMPATIBILITY.md)). No documentation we read for the other tools covers this.
2. **It writes the fewest copies.** Claude Code and OpenCode both read `.claude/skills`, so one copy serves both.
3. **It never loses your edits.** Every change is a journalled transaction with a backup and `rollback`.
4. **It shows what an update changes before applying it**, including security findings that are new in that update.
5. **It audits locally**, private repositories included, with no telemetry.
6. **One native binary**, no Node or Python.

## Where we are behind

No community, no hosted index and fewer agents. MCP servers and plugins were missing when this was written; they came with 0.2.0 and 0.5.0. APM already answers "manifest plus lockfile plus policy". If the six points above do not matter to users, this project has no reason to exist, so Phase 1 is built around proving them.

# Decisions

Newest last. Changing one means adding an entry that replaces it.

| ID | Decision | Why | Cost |
|---|---|---|---|
| D-001 | Use the Agent Skills format unchanged | Every target agent reads it | No place for our own metadata in `SKILL.md` |
| D-002 | Never modify a skill's files | The installed copy can be compared with its source | Provenance lives only in the lockfile |
| D-003 | Six crates, split at real boundaries | Sixteen would add ceremony without isolation | Some may split later |
| D-004 | Run the user's `git`; read objects, never check out | Reuses credentials; avoids filters, hooks and symlinks | Needs `git` installed |
| D-005 | Synchronous engine with bounded threads in Phase 1 | Work is subprocesses and disk; an async runtime adds build and start-up cost for no gain yet | Revisit with HTTP in Phase 5 |
| D-006 | Lockfile is the truth; SQLite is a disposable index | One answer after a crash | History is not queryable with SQL |
| D-007 | `rusqlite` locally instead of SQLx | One process, one file, synchronous. SQLx stays the candidate for the registry server | Differs from the brief |
| D-008 | Copies, not symlinks | Windows needs extra rights for links, and each copy can be verified | More disk; placement keeps the count low |
| D-009 | Adopt Vercel's documented hash framing, without its exclusions | Tested algorithm with public vectors; covers `metadata.json` | Hashes differ when that file exists |
| D-010 | Default to the default branch, pinned to a commit | Many skill repositories have no useful tags | `update` follows a moving branch |
| D-011 | No manifest in Phase 1; the lockfile records what was requested | A manifest is only worth it with dependencies | Phase 3 adds one |
| D-012 | Block installs only on Critical | High false-positive rates teach people to click through | High findings rely on the reader |
| D-013 | PolyForm Shield 1.0.0, replacing MIT OR Apache-2.0 before anything was published | Nobody may turn the code into a competing product, while users can still inspect it | Not open source: fewer contributors, and some package collections will not accept it |
| D-014 | The name is Prowess; the working name was SkillForge | SkillForge is taken on crates.io and by an established GitHub project. Prowess was free on crates.io, npm and PyPI on 2026-12-22 | Trademarks and domains are unchecked, and nothing is reserved yet |
| D-015 | No telemetry | Trust matters more than usage numbers | We rely on issues for feedback |
| D-016 | Installs always name a source | Removes dependency confusion as a class | No `install react` shortcut |

## Differences from the original brief

- Fewer crates (D-003), no Tokio, Reqwest, Axum, SQLx or Petgraph in Phase 1 (D-005, D-007). Each arrives with the feature that needs it.
- `--all` means every skill in the source. Every detected agent is already the default.
- Adapters are entries in one table, not separate packages. They differ only in data so far.

# Testing

## Layers

| Layer | What it proves | Where |
|---|---|---|
| Unit | Parsing, rules, placement | Beside the code |
| Property | Unsafe paths never pass; checksums ignore order | `prowess-core` |
| Engine | Transactions against real temporary directories | `prowess-engine/src/tests.rs` |
| Failure injection | Old or new state after an error or crash at every step, and during recovery | `prowess-engine/src/tests.rs` |
| Command line | Exit codes, JSON and prompts of the real binary | `prowess-cli/tests` |
| Desktop | The window against made-up answers, and its commands against real folders | `apps/desktop/src/App.test.tsx`, `src-tauri/src/tests.rs` |
| Agents | The real agent lists the installed skill, or connects to the server | `scripts/verify-agents.sh`, `scripts/verify-servers.sh`, `scripts/verify-more-agents.sh`, every week with the newest versions (`agents.yml`), and by hand |
| Plugins | The real agents install, switch and remove one in a made-up home | `prowess-engine/tests/plugins.rs`; in CI for four agents |
| Lists | What the daily lists of skills and servers say about each entry | `scripts/catalogue/*.test.mjs` |
| Benchmarks | Targets in PERFORMANCE.md | `prowess-engine/benches`, `scripts/bench-cli.sh` |

## Rules

- Tests never touch the real home directory. The engine takes its paths as input; the CLI tests set `PROWESS_HOME` and a fake home.
- Tests never use the network. Git tests create local repositories and use `file://`.
- Every security rule has a test that fires and a harmless near miss that does not.
- A bug fix starts with a failing test.
- A phase is not done while a test is failing or skipped without a written reason.

## Platforms

CI runs Windows, Linux and macOS. An adapter moves to *Tested* only after `verify-agents.sh` passes with the version recorded in COMPATIBILITY.md.

## Not covered in Phase 1

Disk-full conditions are approximated by injected failures. Power loss is approximated by stopping between steps, which does not test the drive's own cache.

# Contributing

## Set up

Install stable Rust and `git`, then:

```sh
cargo build
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

All four must pass. CI runs the same commands.

## Good first contributions

**Add or correct an agent.** Edit the table in `crates/prowess-agents/src/registry.rs`. Link the vendor page that states the directories. Without one, mark it `Reported`.

**Add an audit rule.** Edit `crates/prowess-audit/src/rules.rs`. Include one example that must fire and one near miss that must not. A rule can be *Critical* only if you can argue it has almost no benign use.

## Expectations

- Package logic goes in the engine, never in the CLI.
- No `unsafe`. No new dependency without a line in the pull request saying what it saves.
- Anything that changes files goes through a transaction.
- Error messages say what happened, to which file, and what to do next.
- Commits follow [Conventional Commits](https://www.conventionalcommits.org).
- Decisions that are hard to reverse get an entry in DECISIONS.md.

## Licence of contributions

Prowess uses [PolyForm Shield](LICENSE.md). You keep the copyright in what you contribute. By contributing you allow the project's owner to use it and to license it to others under PolyForm Shield or any other terms.

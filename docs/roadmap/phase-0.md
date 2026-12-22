# Phase 0: Research and architecture

**Complexity:** M · **Depends on:** —

## Objective

Base decisions on what tools and agents do today, not on assumptions.

## Features

- Competitor study from source, help output and issues
- Agent directory and precedence matrix from vendor docs
- Threat model from published measurements
- Architecture, lockfile and transaction design

## Technical tasks

- Read each competitor's docs and top issues
- Compare agent tables between tools and against vendors
- Write planning documents and decision log

## Acceptance criteria

- Every compatibility claim has a source or is marked *Reported*
- Each deviation from the brief is in DECISIONS.md

## Testing

- Links and claims reviewed against the fetched sources

## Risks

- Vendor docs move or are wrong → evidence levels, retest in Phase 2

## Done when

All planning documents exist and Phase 1 can start without open blockers.

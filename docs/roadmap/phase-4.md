# Phase 4: Security and quality

**Complexity:** L · **Depends on:** Phase 1

**Done:** policies, SARIF, `recommend`, and a finding for skills that read secrets and send data.

**Left:** quality score, `test`, `install --smart`, a GitHub Action (needs a release first), and rule precision measured on a labelled sample.

## Objective

Help people decide, with reasons they can check.

## Features

- `policy.toml`: allowed and blocked sources, required pins, failing severity, restricted targets
- Policy from an organisation that a project can tighten but not loosen
- Reviewed exceptions with a reason and an expiry
- Quality score from specification, clarity, structure and maintenance, kept apart from risk
- `recommend` and `install --smart` from project files, each with its evidence
- `test`: author-defined checks
- SARIF output and a GitHub Action

## Technical tasks

- Measure rule precision on a labelled public sample and publish it
- Combine signals: reading credentials *and* sending data scores above either alone
- Detect stacks from manifests such as `package.json`, `Cargo.toml` and `pyproject.toml`
- Warn-only mode before blocking

## Acceptance criteria

- Published false-positive rate per rule
- Every score and recommendation lists its inputs
- A project policy cannot weaken the one above it

## Testing

- Labelled corpus in CI with precision and recall thresholds
- Policy merge tests

## Risks

- Score seen as endorsement → no badges, risk always beside it
- Attackers tune to our rules → say so, keep limits visible

## Done when

A team can enforce a policy in CI and explain each failure from the report alone.

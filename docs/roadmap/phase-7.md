# Phase 7: Enterprise and ecosystem

**Complexity:** XL · **Depends on:** Phase 5

**Done:** the MCP server, `prowess mcp`, with search, inspect, list and suggest. Suggestions are answered with `prowess suggestions` or in the desktop app. Claude Code 2.1.337 connects to it; the tools themselves were called by tests and scripts, not yet by a model. There is no tool that applies a plan, see D-023.

**Left:** everything else.

## Objective

Provenance and control for organisations, and safe automation for agents.

## Features

- Signatures and build provenance with Sigstore
- Registry federation and mirrors
- MCP server with narrow tools: search, inspect, plan; applying a plan needs human approval
- Team synchronisation and organisation reports
- TypeScript SDK
- SBOM export

## Technical tasks

- Trust roots and key rotation
- MCP tools that accept only names and plan IDs, never paths
- Verified publisher rules that are written down and can be appealed

## Acceptance criteria

- An unsigned or wrongly signed package is refused when policy requires it
- An agent cannot install anything through MCP without a person approving that plan

## Testing

- Signature failure cases
- Prompt-injection tests against the MCP server

## Risks

- Demand is unproven → talk to five organisations first

## Done when

One organisation runs signed skills from a private registry under policy in production.

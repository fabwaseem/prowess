// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { test } from "node:test";
import { AGENTS, SHOWN, filesFor, skillFolders } from "./agents.ts";

// What `prowess install --global --dry-run --agent …` prints for the same agents.
test("skills go where the program puts them", () => {
  const cases: [string, string[]][] = [
    ["claude-code cursor opencode", ["~/.claude/skills"]],
    ["claude-code codex cursor opencode", ["~/.claude/skills", "~/.agents/skills"]],
    ["codex gemini-cli kiro", ["~/.kiro/skills", "~/.agents/skills"]],
    ["cursor", ["~/.agents/skills"]],
    ["claude-code kiro", ["~/.claude/skills", "~/.kiro/skills"]],
  ];
  for (const [agents, folders] of cases) assert.deepEqual(skillFolders(agents.split(" ")), folders, agents);
  assert.deepEqual(skillFolders([]), []);
});

test("a server goes into the settings of each agent", () => {
  assert.deepEqual(filesFor("server", "docs", ["codex", "cursor"]), ["~/.codex/config.toml", "~/.cursor/mcp.json"]);
});

test("30 agents, each once and with a logo", () => {
  assert.equal(new Set(AGENTS.map(({ id }) => id)).size, 30);
  assert.equal(AGENTS.filter(({ plugins }) => plugins).length, 8);
  for (const { id } of AGENTS) assert.ok(existsSync(new URL(`../public/logos/${id}.svg`, import.meta.url)), id);
  for (const id of SHOWN) assert.ok(AGENTS.some((agent) => agent.id === id), id);
});

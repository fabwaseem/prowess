// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { test } from "node:test";
import facts from "./facts.json" with { type: "json" };
import { CATALOGUE, factsOf, isSerious } from "./catalogue.ts";

test("every fact belongs to something in the demo", () => {
  const known = Object.entries(CATALOGUE).flatMap(([kind, items]) => items.map(({ name }) => `${kind}/${name}`));
  for (const key of Object.keys(facts)) assert.ok(known.includes(key), key);
});

test("the demo never says less than the safety check did", () => {
  for (const { name } of CATALOGUE.plugins) assert.ok(factsOf("plugins", name).version, name);
  const serious = CATALOGUE.skills.filter(({ name }) => factsOf("skills", name).signs.some(isSerious)).map(({ name }) => name);
  assert.deepEqual(serious, ["media-use"]);
  for (const { name, id, runs, version } of CATALOGUE.servers) assert.ok(id && runs && version, name);
});

test("the agents of the demo have a logo in one colour", () => {
  for (const id of ["claude-code", "codex", "github-copilot", "cursor", "opencode"]) assert.ok(existsSync(new URL(`../public/logos/mono/${id}.svg`, import.meta.url)), id);
});

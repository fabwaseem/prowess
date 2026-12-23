// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import assert from "node:assert/strict";
import { test } from "node:test";
import { SETS, samples } from "./measure.mjs";

const answer = (rows, total) => ({ ok: true, status: 200, json: async () => ({ num_rows_total: total, rows }) });
const row = (label, more = {}) => ({ row: { label, content: "text", ...more }, truncated_cells: [] });
const wait = async () => {};

async function all(set, options) {
  const lines = [];
  for await (const line of samples(set, { wait, ...options })) lines.push(JSON.parse(line));
  return lines;
}

test("all pages are read, and a busy website is asked again", async () => {
  const asked = [];
  const get = async (address) => {
    asked.push(new URL(address).searchParams.get("offset"));
    if (asked.length === 1) return { ok: false, status: 429 };
    const rows = asked.length === 2 ? Array(100).fill(row("benign")) : [row("malicious", { script_content: "x" })];
    return answer(rows, 101);
  };
  const lines = await all(SETS.scripts, { get });
  assert.deepEqual(asked, ["0", "0", "100"]);
  assert.equal(lines.length, 101);
  assert.deepEqual(lines[100], { group: "all", bad: true, files: { "SKILL.md": "text", "scripts/all.txt": "x" } });
});

test("a label that is not known, or a text that was cut, stops it", async () => {
  await assert.rejects(all(SETS.scripts, { get: async () => answer([row("maybe")], 1) }), /not a label/);
  const cut = { ...row("benign"), truncated_cells: ["content"] };
  await assert.rejects(all(SETS.scripts, { get: async () => answer([cut], 1) }), /was cut/);
});

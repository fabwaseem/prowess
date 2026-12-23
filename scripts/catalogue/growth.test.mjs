// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import assert from "node:assert/strict";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join as pathOf } from "node:path";
import { test } from "node:test";
import { dayOf, grow, remember, remembered } from "./growth.mjs";
import { growth, twoOf } from "./plugins.mjs";

test("growth needs a week, and more than rounding can do", () => {
  assert.equal(dayOf("2026-12-24") - dayOf("2026-12-17"), 7);
  assert.deepEqual(grow(undefined, 40, 100), [100, 40, null]);
  assert.deepEqual(grow([100, 40, 9], 50, 103), [100, 40, 9], "too early to say");
  assert.deepEqual(grow([100, 40, 9], 54, 114), [114, 54, 7], "for seven of the fourteen days");
  assert.deepEqual(grow([100, 40, 9], 40, 107), [107, 40, null]);
  assert.deepEqual(grow([100, 40, 9], 30, 107), [107, 30, null]);
  assert.deepEqual(grow([100, 9300, null], 9400, 107, true), [107, 9400, null], "9.3K and 9.4K can be nearly the same");
  assert.deepEqual(grow([100, 9300, null], 9900, 107, true), [107, 9900, 600]);
});

test("what was counted is there the next day", () => {
  const folder = mkdtempSync(pathOf(tmpdir(), "growth-"));
  const file = pathOf(folder, "h.json");
  assert.equal(remembered(file).size, 0);
  const counts = new Map([["b", [1, 2, null]], ['a "x"', [1, 3, 4]]]);
  remember(file, counts);
  assert.deepEqual(remembered(file), counts);
  rmSync(folder, { recursive: true });
});

test("plugins are compared with their numbers of a week before", () => {
  const at = (day) => ({ sha: `s${day}`, date: `2026-12-${day}T06:00:00Z` });
  assert.deepEqual(twoOf([at(18), at(17), at(11), "never looked at"]), [at(18), at(11)]);
  assert.throws(() => twoOf([at(18), at(17)]), /no older/);
  const of = (...counts) => ({ plugins: counts.map((count, i) => ({ plugin: `p${i}@m`, unique_installs: count })) });
  assert.deepEqual(growth(of(30, 5, 9, 80), of(10, 5, 11), 14), [{ plugin: "p0@m", week: 10 }]);
});

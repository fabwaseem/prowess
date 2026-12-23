// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

// How much something has grown in seven days, from what was counted before.
// Nobody publishes that for all skills and servers, so the lists remember an
// older count of each: `[day, count, growth]`, with the day as a number.
import { existsSync, readFileSync, writeFileSync } from "node:fs";

const DAY = 86_400_000;
/** Less than this says little about a week. */
const LEAST = 6;

export const dayOf = (date) => Math.floor(Date.parse(date) / DAY);

/** Large counts are only known as `9.3K` or `4.9M`. */
const step = (count) => (count >= 1e6 ? 1e5 : count >= 1e3 ? 100 : 1);

/** What to remember about one thing from now on. */
export function grow(before, count, day, rounded = false) {
  if (!before) return [day, count, null];
  const days = day - before[0];
  if (days < LEAST) return before;
  const gain = count - before[1];
  // What rounding alone can do is no growth.
  const least = rounded ? 2 * step(count) : 1;
  return [day, count, gain >= least ? Math.round((gain * 7) / days) : null];
}

export function remembered(file) {
  if (!existsSync(file)) return new Map();
  const { version, counts } = JSON.parse(readFileSync(file, "utf8"));
  if (version !== 1) throw new Error(`${file} is of another version`);
  return new Map(counts.map(([key, ...rest]) => [key, rest]));
}

export function remember(file, counts) {
  const rows = [...counts].sort(([a], [b]) => (a < b ? -1 : 1)).map(([key, one]) => JSON.stringify([key, ...one]));
  writeFileSync(file, `{"version":1,"counts":[\n${rows.join(",\n")}\n]}\n`);
}

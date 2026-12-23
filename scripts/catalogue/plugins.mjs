// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

// How often each plugin for Claude Code was installed in the last seven days:
//
//   node scripts/catalogue/plugins.mjs folder
//
// Anthropic publishes how often each was installed at all, about once a week,
// and keeps the older numbers in the history of that file.
import { writeFileSync } from "node:fs";
import { join as pathOf } from "node:path";
import { pathToFileURL } from "node:url";

const REPOSITORY = "anthropics/claude-plugins-official";
const FILE = "stats/plugin-installs.json";
const DAY = 86_400_000;

/** The newest version, and the last one that is about a week older. */
export function twoOf(versions) {
  const [newest] = versions;
  const older = versions.find(({ date }) => Date.parse(newest?.date) - Date.parse(date) >= 6 * DAY);
  if (!older) throw new Error("there are no older numbers");
  return [newest, older];
}

/** Those that have grown. */
export function growth(now, before, days) {
  const known = new Map(before.plugins.map(({ plugin, unique_installs: count }) => [plugin, count]));
  return now.plugins.flatMap(({ plugin, unique_installs: count }) => {
    const week = Math.round(((count - known.get(plugin)) * 7) / days);
    return week > 0 ? [{ plugin, week }] : [];
  });
}

async function ask(address) {
  const headers = { "user-agent": "prowess-catalogue (+https://github.com/fabwaseem/prowess)" };
  if (process.env.GH_TOKEN && address.startsWith("https://api.github.com/")) headers.authorization = `Bearer ${process.env.GH_TOKEN}`;
  const response = await fetch(address, { headers, signal: AbortSignal.timeout(60_000) });
  if (!response.ok) throw new Error(`${address} answered ${response.status}`);
  return response.json();
}

async function main(folder) {
  const commits = await ask(`https://api.github.com/repos/${REPOSITORY}/commits?sha=stats&path=${FILE}&per_page=20`);
  const versions = commits.map(({ sha, commit }) => ({ sha, date: commit.committer.date }));
  const [newest, older] = twoOf(versions);
  const [now, before] = await Promise.all(
    [newest, older].map(({ sha }) => ask(`https://raw.githubusercontent.com/${REPOSITORY}/${sha}/${FILE}`)),
  );
  const plugins = growth(now, before, (Date.parse(newest.date) - Date.parse(older.date)) / DAY);
  const rows = plugins.map((one) => JSON.stringify(one)).join(",\n");
  writeFileSync(pathOf(folder, "plugin-growth.json"), `{"version":1,"made":"${newest.date.slice(0, 10)}","plugins":[\n${rows}\n]}\n`);
  console.log(`${plugins.length} of ${now.plugins.length} plugins have grown`);
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  const [folder] = process.argv.slice(2);
  if (!folder) throw new Error("usage: plugins.mjs <folder>");
  await main(folder);
}

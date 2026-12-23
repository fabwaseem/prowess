// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

// Measures the danger signs on samples that other people have labelled.
//
//   node scripts/measure/measure.mjs <set> [--limit <rows>]
//
// The samples are text of real malicious skills. They stay in the memory of
// this program: nothing is written to the disk, and nothing in them is run.
// The website cannot be asked for one version of a set, so the report has a
// checksum over all rows. The same checksum means the same samples.

import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { pathToFileURL } from "node:url";

const ROWS = "https://datasets-server.huggingface.co/rows";
const PAGE = 100;
const PAUSE = 250;

export const SETS = {
  // Many sources brought together, without labels that only a scanner gave.
  collected: {
    dataset: "ProtectSkills/MaliciousSkillBench",
    config: "primary",
    read: (row) => ({
      group: String(row.source_name),
      bad: labelled(row.label, "1", "0"),
      files: { "SKILL.md": String(row.skill_text) },
    }),
  },
  // Real skills, and the same with something bad put into them.
  scripts: {
    dataset: "zenith6888/SkillsBench-1650",
    config: "default",
    read: (row) => ({
      group: "all",
      bad: labelled(row.label, "malicious", "benign"),
      files: {
        "SKILL.md": String(row.content),
        ...(row.script_content ? { "scripts/all.txt": String(row.script_content) } : {}),
      },
    }),
  },
};

function labelled(label, bad, harmless) {
  const text = String(label).toLowerCase();
  if (text !== bad && text !== harmless) throw new Error(`not a label that is known: ${label}`);
  return text === bad;
}

async function ask(address, get, wait) {
  for (let attempt = 1; ; attempt++) {
    const answer = await get(address);
    if (answer.ok) return answer.json();
    if (attempt === 6 || (answer.status !== 429 && answer.status < 500)) {
      throw new Error(`${address} answered with ${answer.status}`);
    }
    await wait(PAUSE * 4 ** attempt);
  }
}

const sleep = (time) => new Promise((done) => setTimeout(done, time));

/** Every sample, one after another. A row that was cut would be another sample, so it stops there. */
export async function* samples(set, { limit = Infinity, get = fetch, wait = sleep, hash } = {}) {
  let total = limit;
  for (let offset = 0; offset < total; offset += PAGE) {
    const query = new URLSearchParams({ dataset: set.dataset, config: set.config, split: set.split ?? "train", offset, length: Math.min(PAGE, total - offset) });
    const page = await ask(`${ROWS}?${query}`, get, wait);
    total = Math.min(limit, page.num_rows_total);
    for (const { row, truncated_cells: cut } of page.rows) {
      if (cut?.length) throw new Error(`a row was cut: ${cut}`);
      const sample = set.read(row);
      const line = JSON.stringify(sample);
      hash?.update(line).update("\n");
      yield line;
    }
    if (page.rows.length === 0) break;
    await wait(PAUSE);
  }
}

async function main([name, flag, rows]) {
  const set = SETS[name];
  if (!set) {
    console.error(`Which set? ${Object.keys(SETS).join(", ")}`);
    process.exit(2);
  }
  const counter = spawn("cargo", ["run", "--release", "--quiet", "-p", "prowess-audit", "--example", "measure"], { stdio: ["pipe", "pipe", "inherit"] });
  let text = "";
  counter.stdout.on("data", (part) => (text += part));
  const ended = new Promise((done) => counter.on("close", done));
  const hash = createHash("sha256");
  for await (const line of samples(set, { limit: flag === "--limit" ? Number(rows) : undefined, hash })) {
    if (!counter.stdin.write(`${line}\n`)) await new Promise((done) => counter.stdin.once("drain", done));
  }
  counter.stdin.end();
  if ((await ended) !== 0) process.exit(1);
  console.log(JSON.stringify({ dataset: set.dataset, samples: `sha256:${hash.digest("hex")}`, ...JSON.parse(text) }, null, 2));
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) await main(process.argv.slice(2));

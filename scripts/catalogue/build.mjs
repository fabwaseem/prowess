// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

// Makes the lists of skills that the app shows:
//
//   node scripts/catalogue/build.mjs path/to/prowess folder
//
// `skills.json` has every skill that somebody installed and skills.sh counted.
// `skills-first.json` has the most installed of them, to show until the large
// file is there. `catalogue.json` has only the most installed, for Prowess 0.3 and older. If
// the folder has a `skills.json`, only a part of it is read again. `history.json`
// is for the next time (see growth.mjs).
//
// How often a skill was installed comes from skills.sh (see pages.mjs).
// Everything else comes from the repositories themselves: names, descriptions,
// folders, and what `prowess audit` finds. No code from them runs.
import { execFile } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join as pathOf } from "node:path";
import { pathToFileURL } from "node:url";
import { promisify } from "node:util";
import { dayOf, grow, remember, remembered } from "./growth.mjs";
import { Enough, installsOn, officials, page, ranking, repositoriesIn, sitemaps, slug } from "./pages.mjs";

/** Fewer than this means the site has changed, not the world. */
const LEAST = 300;
const LEAST_REPOSITORIES = 1000;
const AT_ONCE = 12;
/** Each repository is read again after about this many days. */
const ROUND = 7;
/** After so many failures in a row its skills are taken off the list. */
const PATIENCE = 3;
const MINUTES = Number(process.env.CATALOGUE_MINUTES ?? 300);
const LONGEST = 240;
/** Some 200 KB compressed, which takes seconds on a slow line. */
const FIRST = 2000;
const LONGEST_IN_OLD = 400;
const LEVELS = ["info", "low", "medium", "high", "critical"];
const run = promisify(execFile);

function short(text, longest) {
  const letters = [...text.replace(/\s+/g, " ").trim()];
  return letters.length > longest ? `${letters.slice(0, longest).join("")}…` : letters.join("");
}

const worst = (findings) => LEVELS[Math.max(-1, ...findings.map(({ severity }) => LEVELS.indexOf(severity)))] ?? null;

/** What one repository has of the skills that were counted. */
export function counted(skills, installs) {
  const seen = new Set();
  const list = [];
  for (const { name, description, place, findings } of skills) {
    const count = installs.get(slug(name));
    if (count === undefined || !description || seen.has(name)) continue;
    seen.add(name);
    list.push({ name, description: short(description, LONGEST_IN_OLD), path: place, installs: count, danger: worst(findings) });
  }
  return list.sort((a, b) => b.installs - a.installs || a.name.localeCompare(b.name));
}

/** Which repositories to read today: the ranked, the new, then the oldest. */
export function choose(all, known, ranked) {
  const fresh = all.filter((source) => !known.has(source));
  const old = all.filter((source) => known.has(source) && !ranked.has(source));
  // The order of `all` is kept among those of the same day.
  old.sort((a, b) => known.get(a).checked.localeCompare(known.get(b).checked));
  return [...new Set([...ranked, ...fresh, ...old.slice(0, Math.ceil(old.length / ROUND))])];
}

/** The same list with only the most installed. */
export function onlyFirst(repositories, many = FIRST) {
  const installs = repositories.flatMap(({ skills }) => skills.map((skill) => skill.installs)).sort((a, b) => b - a);
  // Whole ranks only, or the app would sort others in between later.
  const least = installs.length > many ? installs[many - 1] + 1 : 0;
  return repositories
    .map((repository) => ({ ...repository, skills: repository.skills.filter((skill) => skill.installs >= least) }))
    .filter(({ skills }) => skills.length > 0);
}

/** With exact counts where there are some, and how often each was installed in a week. */
export function withGrowth(source, skills, exact, history) {
  return skills.map((skill) => {
    const key = `${source} ${skill.name}`;
    const ranked = exact.get(key);
    const week = ranked?.week ?? history.get(key)?.[2];
    return { ...skill, installs: ranked?.installs ?? skill.installs, ...(week > 0 && { week }) };
  });
}

/** The short list that older versions of Prowess understand. */
export function mostInstalled(rows, repositories) {
  const skills = rows.flatMap(({ source, name, installs, official }) => {
    const found = repositories.get(source.toLowerCase())?.skills.find((skill) => skill.name === name);
    return found ? [{ ...found, source: `github:${source}`, installs, official }] : [];
  });
  return skills.sort((a, b) => b.installs - a.installs || a.name.localeCompare(b.name));
}

async function audit(program, source) {
  // Thrown away at once: thousands of repositories do not fit on the disk.
  const home = mkdtempSync(pathOf(tmpdir(), "prowess-"));
  const options = { maxBuffer: 64 * 1024 * 1024, timeout: 180_000, env: { ...process.env, PROWESS_HOME: home } };
  try {
    // Findings make it fail, which is not a problem here.
    const { stdout } = await run(program, ["audit", source, "--json"], options).catch((error) => {
      if (error.stdout) return error;
      throw error;
    });
    const answer = JSON.parse(stdout);
    if (!answer.ok) throw new Error(answer.error?.message);
    return answer.data.skills;
  } finally {
    // What was read is good, even if the rest cannot be thrown away.
    await rm(home, { recursive: true, force: true, maxRetries: 3 }).catch((error) => console.error(error.message));
  }
}

async function read(program, source, before, today) {
  try {
    const html = await page(source);
    const installs = html ? installsOn(html, source) : new Map();
    // Without a count nobody has it, so there is nothing to download.
    const skills = installs.size > 0 ? counted(await audit(program, source), installs) : [];
    return { checked: today, failed: 0, skills };
  } catch (error) {
    if (error instanceof Enough) throw error;
    console.error(`could not read ${source}: ${String(error.message).split("\n")[0]}`);
    const failed = (before?.failed ?? 0) + 1;
    return { checked: today, failed, skills: failed < PATIENCE ? (before?.skills ?? []) : [] };
  }
}

function load(file) {
  if (!existsSync(file)) return new Map();
  const list = JSON.parse(readFileSync(file, "utf8"));
  if (list.version !== 2) throw new Error(`${file} is of another version`);
  // How much each has grown is worked out anew.
  const plain = (skills) => skills.map(({ week: _, ...skill }) => skill);
  return new Map(list.repositories.map(({ source, skills, ...rest }) => [source, { ...rest, skills: plain(skills) }]));
}

/** By the day on which each was counted, which is not today for most. */
function growths(repositories, before) {
  const all = [...repositories].flatMap(([source, { checked, failed, skills }]) =>
    skills.map(({ name, installs }) => {
      const key = `${source} ${name}`;
      const known = before.get(key);
      // One that could not be read has its old count.
      return [key, failed > 0 && known ? known : grow(known, installs, dayOf(checked), true)];
    }),
  );
  return new Map(all);
}

/** One item per line, so that a new version is a small change. */
function save(file, head, key, items) {
  const start = JSON.stringify(head).slice(0, -1);
  writeFileSync(file, `${start},"${key}":[\n${items.map((item) => JSON.stringify(item)).join(",\n")}\n]}\n`);
  JSON.parse(readFileSync(file, "utf8"));
}

async function main(program, folder) {
  const until = Date.now() + MINUTES * 60_000;
  const today = new Date().toISOString().slice(0, 10);
  const file = pathOf(folder, "skills.json");
  const known = load(file);

  const rows = ranking(await page(""));
  if (rows.length < LEAST) throw new Error(`only ${rows.length} skills on the start page`);
  const makers = officials(await page("official"));
  const places = sitemaps(await page("sitemap.xml"));
  // The skills first: their order is by popularity.
  places.sort((a, b) => Number(b.includes("skills")) - Number(a.includes("skills")) || a.localeCompare(b));
  const all = repositoriesIn(...(await Promise.all(places.map(page))));
  if (all.length < LEAST_REPOSITORIES) throw new Error(`only ${all.length} repositories in the sitemaps`);

  const ranked = new Set(rows.map((row) => row.source.toLowerCase()));
  const waiting = choose(all, known, ranked);
  const planned = waiting.length;
  let enough;
  const work = async () => {
    while (!enough && waiting.length > 0 && Date.now() < until) {
      const source = waiting.shift();
      try {
        known.set(source, await read(program, source, known.get(source), today));
      } catch (error) {
        enough = error;
      }
      if (waiting.length % 100 === 0) console.log(`${waiting.length} of ${planned} repositories left`);
    }
  };
  await Promise.all(Array.from({ length: AT_ONCE }, work));
  if (enough && !(enough instanceof Enough)) throw enough;
  if (enough) console.error(`stopped early: ${enough.message}`);

  // What the site no longer lists goes, too.
  const listed = new Set([...all, ...ranked]);
  const repositories = new Map([...known].filter(([source]) => listed.has(source)));
  const popular = mostInstalled(rows, repositories);
  if (popular.length < LEAST) throw new Error(`only ${popular.length} skills could be read`);
  const exact = new Map(rows.map((row) => [`${row.source.toLowerCase()} ${row.name}`, row]));
  const history = growths(repositories, remembered(pathOf(folder, "history.json")));
  const items = [...repositories]
    .sort(([a], [b]) => (a < b ? -1 : 1))
    .map(([source, { checked, failed, skills }]) => ({
      source,
      checked,
      failed,
      official: makers.has(source.split("/")[0]) || rows.some((row) => row.official && row.source.toLowerCase() === source),
      skills: withGrowth(source, skills, exact, history).map((skill) => ({
        ...skill,
        description: short(skill.description, LONGEST),
      })),
    }));
  const head = { made: today, installsFrom: "skills.sh" };
  save(file, { version: 2, ...head }, "repositories", items);
  remember(pathOf(folder, "history.json"), history);
  save(pathOf(folder, "skills-first.json"), { version: 2, ...head }, "repositories", onlyFirst(items));
  save(pathOf(folder, "catalogue.json"), { version: 1, ...head }, "skills", popular);
  const many = items.reduce((sum, item) => sum + item.skills.length, 0);
  console.log(`${many} skills from ${items.length} repositories, ${planned - waiting.length} of them read today`);
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  const [program, folder] = process.argv.slice(2);
  if (!folder) throw new Error("usage: build.mjs <prowess> <folder>");
  await main(program, folder);
}

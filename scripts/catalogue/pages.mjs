// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

// Reads the public pages of skills.sh: the sitemaps, the start page, the list
// of official publishers and one page per repository. Its robots.txt allows
// these and forbids /api/ and /search, which are never asked. Its terms
// welcome caching.

const SITE = "https://www.skills.sh/";
const AGENT = "prowess-catalogue (+https://github.com/fabwaseem/prowess)";
/** Between two pages, so that nobody else has to wait because of this. */
const PAUSE = 400;
const FORBIDDEN = new Set(["api", "search", "internal", "debug-security", "site", "topic", "agent", "package", "docs"]);
const REPOSITORY = /^\w[\w.-]*\/\w[\w.-]*$/;

/** The site asks us to stop. */
export class Enough extends Error {}

let next = 0;
/** The text of a page, or nothing if there is none. */
export async function page(path) {
  const wait = next - Date.now();
  next = Math.max(next, Date.now()) + PAUSE;
  if (wait > 0) await new Promise((done) => setTimeout(done, wait));
  const response = await fetch(SITE + path, { headers: { "user-agent": AGENT }, signal: AbortSignal.timeout(30_000) });
  if (response.status === 429 || response.status === 403) throw new Enough(`${SITE}${path} answered ${response.status}`);
  if (response.status === 404) return undefined;
  if (!response.ok) throw new Error(`${SITE}${path} answered ${response.status}`);
  return response.text();
}

const places = (xml) => [...xml.matchAll(/<loc>https:\/\/www\.skills\.sh\/([^<]*)<\/loc>/g)].map(([, place]) => place);

/** The other sitemaps that the first one names. */
export const sitemaps = (xml) => places(xml).filter((place) => /^sitemap-(owners|skills-\d+)\.xml$/.test(place));

/** Every repository in some sitemaps. The first are the most popular. */
export function repositoriesIn(...maps) {
  const found = maps.flatMap(places).map((place) => place.split("/").slice(0, 2).join("/").toLowerCase());
  return [...new Set(found)].filter((source) => REPOSITORY.test(source) && !FORBIDDEN.has(source.split("/")[0]));
}

/** What the scripts of a page get handed over. */
function handedOver(html) {
  const parts = [...html.matchAll(/self\.__next_f\.push\(\[1,("(?:[^"\\]|\\.)*")\]\)/g)];
  return parts.map(([, part]) => JSON.parse(part)).join("");
}

function listAfter(html, key) {
  const text = handedOver(html);
  const start = text.indexOf(`"${key}":[`);
  if (start < 0) throw new Error(`the page has no ${key} any more`);
  const from = start + key.length + 3;
  return JSON.parse(text.slice(from, end(text, from)));
}

/** Where the list that starts at `from` ends. */
function end(text, from) {
  let depth = 0;
  let quoted = false;
  for (let at = from; at < text.length; at++) {
    const c = text[at];
    if (quoted) {
      if (c === "\\") at++;
      else if (c === '"') quoted = false;
    } else if (c === '"') quoted = true;
    else if (c === "[" || c === "{") depth++;
    else if ((c === "]" || c === "}") && --depth === 0) return at + 1;
  }
  throw new Error("a list on the page is cut off");
}

/** The ranking on the start page, with exact counts, also of the last whole week. */
export function ranking(html) {
  const good = listAfter(html, "initialSkills").filter(
    ({ source, name, installs }) =>
      REPOSITORY.test(source) && typeof name === "string" && Number.isSafeInteger(installs) && installs >= 0,
  );
  return good.map(({ source, name, installs, weeklyInstalls, isOfficial }) => {
    // The oldest week comes first: new skills start with zeros.
    const week = Array.isArray(weeklyInstalls) ? weeklyInstalls.at(-1) : undefined;
    return { source, name, installs, official: isOfficial === true, week: Number.isSafeInteger(week) && week >= 0 ? week : null };
  });
}

/** Those who publish skills for their own products, in lower case. */
export const officials = (html) => new Set(listAfter(html, "owners").map(({ owner }) => String(owner).toLowerCase()));

/** Names are compared the way the site writes them in its addresses. */
export const slug = (name) => name.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");

/** The skills on the page of a repository and how often each was installed. */
export function installsOn(html, source) {
  const counts = new Map();
  for (const [, place, inside] of html.matchAll(/<a [^>]*href="\/([^"]+)"[^>]*>(.*?)<\/a>/gs)) {
    const parts = place.split("/");
    if (parts.length !== 3 || parts.slice(0, 2).join("/").toLowerCase() !== source.toLowerCase()) continue;
    const count = /<span[^>]*>([\d.,]+)([KMB]?)<\/span>/.exec(inside);
    if (!count) continue;
    const size = { "": 1, K: 1e3, M: 1e6, B: 1e9 }[count[2]];
    counts.set(slug(decodeURIComponent(parts[2])), Math.round(Number(count[1].replaceAll(",", "")) * size));
  }
  return counts;
}

// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

// Makes the list of MCP servers that the app shows:
//
//   GH_TOKEN=… node scripts/catalogue/servers.mjs folder
//
// `servers.json` has every server of the official MCP registry in its newest
// version: enough to look for one. What it takes to use it is asked of the
// registry itself when somebody chooses it. The stars come from GitHub.
// `servers-first.json` has only those with the most stars, to show until the
// large file is there. `server-history.json` is for the next time (see growth.mjs).
import { readFileSync, writeFileSync } from "node:fs";
import { join as pathOf } from "node:path";
import { pathToFileURL } from "node:url";
import { dayOf, grow, remember, remembered } from "./growth.mjs";

const REGISTRY = "https://registry.modelcontextprotocol.io/v0.1/servers?version=latest&limit=100";
const GITHUB = "https://api.github.com/graphql";
const AGENT = "prowess-catalogue (+https://github.com/fabwaseem/prowess)";
/** Fewer than this means the registry has changed, not the world. */
const LEAST = Number(process.env.SERVERS_LEAST ?? 1000);
/** For a try with only some of them. */
const PAGES = Number(process.env.SERVERS_PAGES ?? Infinity);
/** Some 100 KB compressed, which takes seconds on a slow line. */
const FIRST = 1000;
const TRIES = 5;
/** GitHub counts per hour, so waiting longer than that helps nobody. */
const PATIENCE = 65 * 60_000;
const LONGEST = 240;
/** What GitHub answers in one go. */
const REPOSITORIES = 100;
/** More makes it angry. */
const AT_ONCE = 1;
const REPOSITORY = /^https:\/\/github\.com\/([\w-]+)\/([\w.-]+?)(?:\.git)?\/?$/;
const KINDS = { npm: "npm", pypi: "pypi", nuget: "nuget", oci: "docker" };

const short = (text) => {
  const letters = [...String(text ?? "").replace(/\s+/g, " ").trim()];
  return letters.length > LONGEST ? `${letters.slice(0, LONGEST).join("")}…` : letters.join("");
};

/** How long GitHub wants to be left alone, in milliseconds, if it says so. */
export function pause({ status, headers }, now = Date.now()) {
  if (status !== 403 && status !== 429) return undefined;
  if (headers.get("retry-after")) return Number(headers.get("retry-after")) * 1000;
  // Without a time, its documentation asks for a minute at least.
  if (headers.get("x-ratelimit-remaining") !== "0") return 60_000;
  return Math.max(0, Number(headers.get("x-ratelimit-reset")) * 1000 - now) + 1000;
}

async function ask(address, options = {}) {
  for (let turn = 1; ; turn++) {
    try {
      const headers = { "user-agent": AGENT, ...options.headers };
      const response = await fetch(address, { ...options, headers, signal: AbortSignal.timeout(60_000) });
      if (response.ok) return await response.json();
      const why = (await response.text()).replace(/\s+/g, " ").slice(0, 200);
      const error = new Error(`${new URL(address).host} answered ${response.status}: ${why}`);
      throw Object.assign(error, { wait: pause(response) });
    } catch (error) {
      if (turn === TRIES || error.wait > PATIENCE) throw error;
      console.log(`${error.message}. Trying again`);
      await new Promise((done) => setTimeout(done, error.wait ?? 2000 * 2 ** turn));
    }
  }
}

/** What the list says about a server, or nothing if it is not to be used any more. */
export function row({ server, _meta: meta }) {
  const official = meta?.["io.modelcontextprotocol.registry/official"];
  if (official?.status !== "active" || !/^[\w.-]+\/[\w.-]+$/.test(server.name)) return undefined;
  const remotes = (server.remotes ?? []).filter(({ url }) => url);
  const packages = (server.packages ?? []).filter((one) => KINDS[one.registryType]);
  const inputs = [
    ...remotes.flatMap(({ headers, variables }) => [...(headers ?? []), ...Object.values(variables ?? {})]),
    ...packages.flatMap((one) => one.environmentVariables ?? []),
  ];
  return {
    name: server.name,
    title: short(server.title) || null,
    description: short(server.description),
    runs: [...new Set([...(remotes.length > 0 ? ["remote"] : []), ...packages.map((one) => KINDS[one.registryType])])],
    key: inputs.some((input) => input.isSecret && input.isRequired),
    updated: String(official.updatedAt ?? "").slice(0, 10),
    repository: REPOSITORY.exec(server.repository?.url ?? "")?.slice(1, 3).join("/") ?? null,
  };
}

/**
 * Whether the publisher of a server is who has the repository. The registry
 * proves the name of a server, but anybody can point to a famous repository.
 */
export function belongs(name, owner) {
  const [publisher] = name.toLowerCase().split("/");
  if (publisher.startsWith("io.github.")) return publisher.slice("io.github.".length) === owner.login.toLowerCase();
  const domain = publisher.split(".").reverse().join(".");
  if (!URL.canParse(owner.websiteUrl ?? "")) return false;
  const site = new URL(owner.websiteUrl).hostname.replace(/^www\./, "");
  return site === domain || site.endsWith(`.${domain}`) || domain.endsWith(`.${site}`);
}

/** With what GitHub knows. The most stars first. */
export function ranked(rows, repositories) {
  const servers = rows.map(({ repository, ...rest }) => {
    const found = repositories.get(repository?.toLowerCase());
    const own = !!found && belongs(rest.name, found.owner);
    return {
      ...rest,
      repository,
      stars: own ? found.stargazerCount : null,
      verified: own && found.owner.isVerified === true,
    };
  });
  return servers.sort((a, b) => (b.stars ?? -1) - (a.stars ?? -1) || (a.name < b.name ? -1 : 1));
}

/** Adds the new stars of a week to each server. Returns what to remember. */
export function grown(servers, before, day) {
  const starred = servers.filter(({ stars }) => stars !== null);
  return new Map(
    starred.map((server) => {
      const known = grow(before.get(server.name), server.stars, day);
      if (known[2]) server.week = known[2];
      return [server.name, known];
    }),
  );
}

async function everyServer() {
  const rows = new Map();
  let cursor;
  let pages = 0;
  do {
    const page = await ask(REGISTRY + (cursor ? `&cursor=${encodeURIComponent(cursor)}` : ""));
    for (const one of page.servers.map(row)) if (one) rows.set(one.name, one);
    const next = page.metadata?.nextCursor;
    if (next && next === cursor) throw new Error("the registry gave the same page twice");
    cursor = next;
    if (++pages % 20 === 0) console.log(`${rows.size} servers so far`);
  } while (cursor && pages < PAGES);
  return [...rows.values()];
}

async function onGitHub(names) {
  const found = new Map();
  const parts = [];
  for (let at = 0; at < names.length; at += REPOSITORIES) parts.push(names.slice(at, at + REPOSITORIES));
  const work = async () => {
    for (let part = parts.shift(); part; part = parts.shift()) {
      const wanted = part.map((name, index) => {
        const [owner, repository] = name.split("/").map((word) => JSON.stringify(word));
        return `r${index}: repository(owner: ${owner}, name: ${repository}) { stargazerCount owner { login ... on Organization { websiteUrl isVerified } } }`;
      });
      const answer = await ask(GITHUB, {
        method: "POST",
        headers: { authorization: `Bearer ${process.env.GH_TOKEN}` },
        body: JSON.stringify({ query: `{ ${wanted.join("\n")} }` }),
      });
      // Repositories that are gone are errors, and the others are there anyway.
      if (!answer.data) throw new Error(`GitHub: ${answer.errors?.[0]?.message ?? answer.message}`);
      part.forEach((name, index) => {
        const repository = answer.data[`r${index}`];
        if (repository) found.set(name.toLowerCase(), repository);
      });
    }
  };
  await Promise.all(Array.from({ length: AT_ONCE }, work));
  return found;
}

function save(file, servers) {
  const made = new Date().toISOString().slice(0, 10);
  // One per line, so that a new version is a small change.
  writeFileSync(file, `{"version":1,"made":"${made}","servers":[\n${servers.map((one) => JSON.stringify(one)).join(",\n")}\n]}\n`);
  JSON.parse(readFileSync(file, "utf8"));
}

async function main(folder) {
  const rows = await everyServer();
  if (rows.length < LEAST) throw new Error(`only ${rows.length} servers in the registry`);
  const names = [...new Set(rows.flatMap(({ repository }) => repository ?? []))];
  const servers = ranked(rows, await onGitHub(names));
  const file = pathOf(folder, "server-history.json");
  const history = grown(servers, remembered(file), dayOf(new Date().toISOString()));
  remember(file, history);
  save(pathOf(folder, "servers.json"), servers);
  save(pathOf(folder, "servers-first.json"), servers.slice(0, FIRST));
  console.log(`${servers.length} servers, ${servers.filter((one) => one.stars !== null).length} of them with stars`);
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  const [folder] = process.argv.slice(2);
  if (!folder || !process.env.GH_TOKEN) throw new Error("usage: GH_TOKEN=… servers.mjs <folder>");
  await main(folder);
}

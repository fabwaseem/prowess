// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import assert from "node:assert/strict";
import { test } from "node:test";
import { choose, counted, mostInstalled, onlyFirst } from "./build.mjs";
import { withGrowth } from "./build.mjs";
import { installsOn, officials, ranking, repositoriesIn, sitemaps } from "./pages.mjs";

const page = (key, list) => {
  const text = `5e:["$","x",null,{"${key}":${JSON.stringify(list)},"total":2}]`;
  const [a, b] = [text.slice(0, 40), text.slice(40)];
  return `<script>self.__next_f.push([1,${JSON.stringify(a)}])</script><script>self.__next_f.push([1,${JSON.stringify(b)}])</script>`;
};
const map = (...places) => places.map((place) => `<url><loc>https://www.skills.sh/${place}</loc></url>`).join("\n");

test("reads the ranking and leaves out what is not a repository", () => {
  const rows = ranking(
    page("initialSkills", [
      { source: "a/b", skillId: "x", name: 'x "]', installs: 5, weeklyInstalls: [1, 2], isOfficial: true },
      { source: "a/../b", skillId: "y", name: "y", installs: 4 },
      { source: "--upload-pack=x", name: "z", installs: 3 },
      { source: "a/b", name: "w", installs: "many" },
    ]),
  );
  assert.deepEqual(rows, [{ source: "a/b", name: 'x "]', installs: 5, official: true, week: 2 }]);
  assert.throws(() => ranking("<html></html>"), /no initialSkills/);
  assert.deepEqual([...officials(page("owners", [{ owner: "Acme", repos: [] }]))], ["acme"]);
});

test("finds each repository once, and none that must not be asked", () => {
  assert.deepEqual(sitemaps(map("sitemap-misc.xml", "sitemap-owners.xml", "sitemap-skills-2.xml", "../x.xml")), [
    "sitemap-owners.xml",
    "sitemap-skills-2.xml",
  ]);
  const found = repositoriesIn(map("b/r/one", "a/r/x", "b/r/two"), map("a", "A/r", "c/r", "api/v1", "site/x.org", "-o/r"));
  assert.deepEqual(found, ["b/r", "a/r", "c/r"]);
});

test("reads the counts on the page of a repository", () => {
  const row = (place, count) => `<a class="x" href="/${place}"><h3>n</h3><div><span class="y">${count}</span></div></a>`;
  const html = `<a href="/a/b">b</a>${row("A/b/one", "9.3K")}${row("a/b/two", "1,204")}${row("a/b/three", "2M")}${row("z/b/other", "7")}`;
  assert.deepEqual([...installsOn(html, "a/b")], [["one", 9300], ["two", 1204], ["three", 2_000_000]]);
});

test("takes everything but the count from the repository", () => {
  const finding = (severity) => ({ severity });
  const skill = (name, more = {}) => ({ name, place: `skills/${name}`, description: "Does\n x.", findings: [], ...more });
  const skills = [
    skill("old", { description: "y".repeat(500) }),
    skill("X One", { findings: [finding("low"), finding("high")] }),
    skill("X One", { place: "copy" }),
    skill("nobody"),
    skill("silent", { description: "" }),
  ];
  const [x, old, ...rest] = counted(skills, new Map([["x-one", 9], ["old", 1], ["silent", 3], ["gone", 7]]));
  assert.deepEqual(rest, []);
  assert.deepEqual(x, { name: "X One", description: "Does x.", path: "skills/X One", installs: 9, danger: "high" });
  assert.equal(old.danger, null);
  assert.equal(old.description.length, 401);

  const rows = [{ source: "A/b", name: "X One", installs: 11, official: true }, { source: "A/b", name: "gone", installs: 7 }];
  assert.deepEqual(mostInstalled(rows, new Map([["a/b", { skills: [x] }]])), [
    { ...x, source: "github:A/b", installs: 11, official: true },
  ]);
});

test("reads the ranked and the new first, then the oldest", () => {
  const known = new Map(Array.from({ length: 14 }, (_, day) => [`o/${day}`, { checked: `2026-12-${30 - day}` }]));
  const all = ["o/new", ...known.keys()];
  assert.deepEqual(choose(all, known, new Set(["o/0"])), ["o/0", "o/new", "o/13", "o/12"]);
});

test("the exact week counts more than our own, and what does not grow says nothing", () => {
  const skills = ["ranked", "own", "still", "fell"].map((name) => ({ name, installs: 5 }));
  const exact = new Map([["o/r ranked", { installs: 90, week: 8 }], ["o/r fell", { installs: 7, week: 0 }]]);
  const history = new Map([["o/r ranked", [1, 5, 3]], ["o/r own", [1, 5, 2]], ["o/r still", [1, 5, null]], ["o/r fell", [1, 5, 4]]]);
  assert.deepEqual(withGrowth("o/r", skills, exact, history), [
    { name: "ranked", installs: 90, week: 8 },
    { name: "own", installs: 5, week: 2 },
    { name: "still", installs: 5 },
    { name: "fell", installs: 7 },
  ]);
});

test("the first list ends where a rank ends", () => {
  const of = (source, ...installs) => ({ source, skills: installs.map((count, at) => ({ name: `${source}${at}`, installs: count })) });
  const all = [of("a", 9, 5), of("b", 7, 5), of("c", 1)];
  const installs = (list) => list.flatMap(({ skills }) => skills.map((skill) => skill.installs));
  assert.deepEqual(installs(onlyFirst(all, 3)), [9, 7]);
  assert.deepEqual(installs(onlyFirst(all, 10)), [9, 5, 7, 5, 1]);
});

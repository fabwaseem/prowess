// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import assert from "node:assert/strict";
import { test } from "node:test";
import { belongs, grown, pause, ranked, row } from "./servers.mjs";

const entry = (server, status = "active") => ({
  server: { name: "io.github.Ann/notes", description: "Keeps\n notes.", version: "1.0.0", ...server },
  _meta: { "io.modelcontextprotocol.registry/official": { status, updatedAt: "2026-12-01T10:00:00Z" } },
});

test("says how a server runs and whether it needs a key", () => {
  const found = row(
    entry({
      repository: { url: "https://github.com/ann/notes.git" },
      remotes: [{ type: "streamable-http", url: "https://x.example/mcp", headers: [{ name: "Key", isSecret: true, isRequired: false }] }],
      packages: [
        { registryType: "npm", environmentVariables: [{ name: "TOKEN", isSecret: true, isRequired: true }] },
        { registryType: "mcpb" },
      ],
    }),
  );
  assert.deepEqual(found, {
    name: "io.github.Ann/notes", title: null, description: "Keeps notes.", runs: ["remote", "npm"], key: true,
    updated: "2026-12-01", repository: "ann/notes",
  });
  assert.equal(row(entry({}, "deprecated")), undefined);
  assert.equal(row(entry({ name: "no publisher" })), undefined);
  assert.equal(row(entry({ repository: { url: "https://github.com.evil.example/a/b" } })).repository, null);
});

test("nobody gets the stars of somebody else's repository", () => {
  const owner = (login, websiteUrl) => ({ login, websiteUrl });
  assert.ok(belongs("io.github.Ann/notes", owner("ann")));
  assert.ok(!belongs("io.github.eve/notes", owner("ann")));
  assert.ok(belongs("com.acme.mcp/x", owner("acme", "https://www.acme.com/about")));
  assert.ok(belongs("com.acme/x", owner("acme", "https://docs.acme.com")));
  assert.ok(!belongs("com.notacme/x", owner("acme", "https://acme.com")));
  assert.ok(!belongs("com.acme/x", owner("acme", null)));

  const server = (name, repository) => ({ name, repository });
  const known = { stargazerCount: 900, owner: { login: "Ann", isVerified: true } };
  const list = ranked(
    [server("io.github.eve/copy", "Ann/notes"), server("io.github.bob/b", null), server("io.github.ann/notes", "Ann/notes")],
    new Map([["ann/notes", known]]),
  );
  assert.deepEqual(list.map(({ name, stars, verified }) => [name, stars, verified]), [
    ["io.github.ann/notes", 900, true],
    ["io.github.bob/b", null, false],
    ["io.github.eve/copy", null, false],
  ]);
});

test("new stars are counted over a week", () => {
  const servers = [{ name: "a", stars: 30 }, { name: "b", stars: null }, { name: "c", stars: 4 }];
  const history = grown(servers, new Map([["a", [10, 20, null]], ["gone", [10, 1, null]]]), 17);
  assert.deepEqual(servers, [{ name: "a", stars: 30, week: 10 }, { name: "b", stars: null }, { name: "c", stars: 4 }]);
  assert.deepEqual([...history], [["a", [17, 30, 10]], ["c", [17, 4, null]]]);
});

test("waits as long as GitHub asks", () => {
  const answer = (status, headers) => ({ status, headers: new Headers(headers) });
  assert.equal(pause(answer(502, {})), undefined);
  assert.equal(pause(answer(403, { "retry-after": "30" })), 30_000);
  assert.equal(pause(answer(403, { "x-ratelimit-remaining": "12" })), 60_000);
  assert.equal(pause(answer(429, { "x-ratelimit-remaining": "0", "x-ratelimit-reset": "100" }), 40_000), 61_000);
});

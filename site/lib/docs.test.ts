// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { test } from "node:test";
import { DOCS, headings, linkFrom, withoutTitle } from "./docs.ts";

const root = new URL("../../", import.meta.url);

test("every page has a text, and every link in it leads somewhere", () => {
  for (const { file } of DOCS) {
    const text = readFileSync(new URL(file, root), "utf8");
    assert.match(text, /^# /, file);
    const prose = text.split(/^```.*$/m).filter((_, at) => at % 2 === 0).join("");
    for (const [, to] of prose.matchAll(/\]\(([^)\s]+)\)/g)) {
      const link = linkFrom(file, to!);
      const path = /\/blob\/main\/([^#]+)/.exec(link)?.[1];
      if (path) assert.ok(existsSync(new URL(path, root)), `${file}: ${to}`);
    }
  }
});

test("links lead to a page here, or to GitHub", () => {
  assert.equal(linkFrom("docs/GUIDE.md", "../SECURITY.md#x"), "/docs/security#x");
  assert.equal(linkFrom("docs/GUIDE.md", "PROJECT-FILE.md"), "/docs/project-file");
  assert.equal(linkFrom("API.md", "DECISIONS.md"), "https://github.com/fabwaseem/prowess/blob/main/DECISIONS.md");
  assert.equal(linkFrom("API.md", "https://a.example/x.md"), "https://a.example/x.md");
  assert.equal(linkFrom("API.md", "#mcp"), "#mcp");
});

test("headings in code are no headings", () => {
  const text = "# T\n\n## One `a`\n\n```sh\n## not\n```\n\n## Two\n";
  assert.deepEqual(headings(text), ["One a", "Two"]);
  assert.ok(withoutTitle(text).startsWith("\n## One"));
});

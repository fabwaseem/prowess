// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import assert from "node:assert/strict";
import { test } from "node:test";
import { lists } from "./lists.mjs";

const sum = (letter) => letter.repeat(64);
const line = (letter, target, end) => `${sum(letter)}  prowess-v1.2.3-${target}.${end}\n`;
const all = [
  line("a", "aarch64-apple-darwin", "tar.gz"), line("b", "aarch64-unknown-linux-gnu", "tar.gz"),
  line("c", "x86_64-unknown-linux-gnu", "tar.gz"), line("d", "x86_64-pc-windows-msvc", "zip"),
].join("");

test("each computer gets its own file and checksum", () => {
  const made = lists("1.2.3", all + line("e", "aarch64-pc-windows-msvc", "zip"));
  const { architecture } = JSON.parse(made["bucket/prowess.json"]);
  assert.equal(architecture["64bit"].hash, sum("d"));
  assert.match(architecture.arm64.url, /\/v1\.2\.3\/prowess-v1\.2\.3-aarch64-pc-windows-msvc\.zip$/);
  const formula = made["Formula/prowess.rb"];
  for (const [target, letter] of [["aarch64-apple-darwin", "a"], ["aarch64-unknown-linux-gnu", "b"], ["x86_64-unknown-linux-gnu", "c"]]) {
    assert.match(formula, new RegExp(`${target}\\.tar\\.gz"\\n\\s+sha256 "${sum(letter)}"`));
  }
});

test("a computer that a release has nothing for is left out, or stops it", () => {
  assert.equal(JSON.parse(lists("1.2.3", all)["bucket/prowess.json"]).architecture.arm64, undefined);
  assert.throws(() => lists("1.2.3", all.replace("apple", "pear")), /aarch64-apple-darwin/);
});

test("nothing but a plain version gets into a file", () => {
  for (const version of ['1.2.3"; system "x', "1.2", "v1.2.3", "1.2.3-beta.1"]) assert.throws(() => lists(version, all));
});

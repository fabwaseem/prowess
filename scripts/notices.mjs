// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

// Puts the copyright notice at the top of every source file:
//   node scripts/notices.mjs           adds the ones that are missing
//   node scripts/notices.mjs --check   only names them, and fails if there are any
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";

const NOTICE = ["Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>", "SPDX-License-Identifier: AGPL-3.0-only"];
const line = (mark) => NOTICE.map((text) => `${mark} ${text}\n`).join("");
const block = `/* ${NOTICE.join("\n   ")} */\n`;
const COMMENTS = {
  rs: line("//"),
  ts: line("//"),
  tsx: line("//"),
  mjs: line("//"),
  css: block,
  sh: line("#"),
  ps1: line("#"),
  yml: line("#"),
  nsh: line(";"),
};

const files = execFileSync("git", ["ls-files", "--cached", "--others", "--exclude-standard"], { encoding: "utf8" }).split("\n");
const missing = files.filter((file) => {
  const comment = COMMENTS[file.split(".").pop()];
  return comment && !readFileSync(file, "utf8").replaceAll("\r\n", "\n").includes(comment);
});

if (process.argv.includes("--check")) {
  if (missing.length > 0) {
    console.error(`No copyright notice in:\n${missing.join("\n")}\nRun: node scripts/notices.mjs`);
    process.exit(1);
  }
} else {
  for (const file of missing) {
    const text = readFileSync(file, "utf8").replaceAll("\r\n", "\n");
    // The first line of a script has to stay the first.
    const start = text.startsWith("#!") && !text.startsWith("#![") ? text.indexOf("\n") + 1 : 0;
    writeFileSync(file, `${text.slice(0, start)}${COMMENTS[file.split(".").pop()]}\n${text.slice(start)}`);
  }
  console.log(`Added the notice to ${missing.length} files.`);
}

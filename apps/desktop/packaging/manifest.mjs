// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

// Writes what the app reads to find out about a new version. See
// https://v2.tauri.app/plugin/updater/#static-json-file
//
//   node manifest.mjs <version> <folder with packages> <address of that folder> [platforms]
//
// Notes come from CHANGELOG.md. Prints the manifest.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

/** The file each kind of computer downloads. */
const PLATFORMS = {
  "windows-x86_64": /_x64-setup\.exe$/,
  "windows-aarch64": /_arm64-setup\.exe$/,
  "darwin-aarch64": /_aarch64\.app\.tar\.gz$/,
  "linux-x86_64": /_amd64\.deb$/,
  "linux-aarch64": /_arm64\.deb$/,
  // An app that came as .rpm looks for these first.
  "linux-x86_64-rpm": /\.x86_64\.rpm$/,
  "linux-aarch64-rpm": /\.aarch64\.rpm$/,
};

/** The part of a changelog about one version. */
export function notes(changelog, version) {
  const parts = changelog.split(/^## /m).slice(1);
  const part = parts.find((text) => text.startsWith(`[${version}]`));
  if (!part) throw new Error(`CHANGELOG.md says nothing about ${version}`);
  return part.slice(part.indexOf("\n")).trim();
}

export function manifest({ version, files, read, base, text, wanted = Object.keys(PLATFORMS), now = new Date() }) {
  const platforms = {};
  for (const platform of wanted) {
    const found = files.filter((file) => PLATFORMS[platform].test(file) && (file.includes(`_${version}_`) || file.includes(`-${version}-1.`)));
    if (found.length !== 1) throw new Error(`expected one package for ${platform}, found ${found.length}`);
    const signature = read(`${found[0]}.sig`).trim();
    if (!signature) throw new Error(`${found[0]} is not signed`);
    platforms[platform] = { signature, url: `${base}/${encodeURIComponent(found[0])}` };
  }
  return { version, notes: text, pub_date: now.toISOString(), platforms };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [version, folder, base, wanted] = process.argv.slice(2);
  const changelog = readFileSync(new URL("../../../CHANGELOG.md", import.meta.url), "utf8");
  const made = manifest({
    version,
    files: readdirSync(folder),
    read: (file) => readFileSync(join(folder, file), "utf8"),
    base,
    // A trial of one platform is not a release and has no entry.
    text: wanted ? "A trial." : notes(changelog, version),
    wanted: wanted?.split(","),
  });
  console.log(JSON.stringify(made, null, 2));
}

// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { expect, test } from "vitest";
import { manifest, notes } from "./manifest.mjs";

const files = [
  "Prowess_0.2.0_x64-setup.exe",
  "Prowess_0.2.0_aarch64.app.tar.gz",
  "Prowess_0.2.0_aarch64.dmg",
  "Prowess_0.2.0_amd64.deb",
  "Prowess_0.2.0_arm64.deb",
  "Prowess_0.2.0_arm64-setup.exe",
  "Prowess-0.2.0-1.x86_64.rpm",
  "Prowess-0.2.0-1.aarch64.rpm",
  "Prowess_0.1.0_x64-setup.exe",
];
const given = { version: "0.2.0", files, read: (file) => `signed ${file}\n`, base: "https://x.invalid/v0.2.0", text: "New." };

test("names the right file and signature for every platform", () => {
  const { version, platforms } = manifest(given);
  expect(version).toBe("0.2.0");
  expect(Object.keys(platforms).length).toBe(7);
  expect(platforms["windows-x86_64"]).toEqual({
    signature: "signed Prowess_0.2.0_x64-setup.exe.sig",
    url: "https://x.invalid/v0.2.0/Prowess_0.2.0_x64-setup.exe",
  });
});

test("refuses a release that is not complete", () => {
  expect(() => manifest({ ...given, files: files.slice(1) })).toThrow(/windows-x86_64/);
  expect(() => manifest({ ...given, read: () => "" })).toThrow(/not signed/);
});

test("takes the notes of one version only", () => {
  const log = "# Changelog\n\n## [Unreleased]\n\n## [0.2.0] - 2027-01-01\n\n### Added\n- A.\n\n## [0.1.0] - 2026\n\nOld.\n";
  expect(notes(log, "0.2.0")).toBe("### Added\n- A.");
  expect(() => notes(log, "0.3.0")).toThrow(/0\.3\.0/);
});

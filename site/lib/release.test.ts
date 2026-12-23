// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import assert from "node:assert/strict";
import { test } from "node:test";
import { changesIn, isSystem, releaseFrom } from "./release.ts";

test("every system gets the file of the version in latest.json", () => {
  const { files, version } = releaseFrom({ version: "1.2.3", pub_date: "2026-12-23T12:00:00Z" });
  assert.equal(version, "1.2.3");
  assert.equal(files.windows, "https://github.com/fabwaseem/prowess/releases/download/v1.2.3/Prowess_1.2.3_x64-setup.exe");
  assert.match(files.macos!, /_1\.2\.3_aarch64\.dmg$/);
  assert.match(files["linux-arm"]!, /_1\.2\.3_arm64\.deb$/);
});

test("a version that is not one never gets into an address", () => {
  for (const version of ["../../evil", "1.2", "1.2.3/../x", "", undefined]) {
    assert.throws(() => releaseFrom({ version }));
  }
  assert.throws(() => releaseFrom(null));
});

test("a file is offered only if the release has it", () => {
  assert.equal(releaseFrom({ version: "1.2.3" }).files.fedora, undefined);
  const { files } = releaseFrom({ version: "1.2.3", platforms: { "linux-x86_64-rpm": {} } });
  assert.match(files.fedora!, /\/v1\.2\.3\/Prowess-1\.2\.3-1\.x86_64\.rpm$/);
  assert.equal(files["windows-arm"], undefined);
});

test("a wrong date is left out", () => {
  assert.equal(releaseFrom({ version: "1.2.3", pub_date: "soon" }).date, undefined);
});

test("only the known systems have a download", () => {
  assert.ok(isSystem("linux-arm"));
  assert.ok(!isSystem("toString"));
});

test("the changes of one version, without markup", () => {
  const log = "# Changelog\n\n## [2.0.0] - 2027-01-01\n\n### Added\n- **Big** `thing`, see [docs](x.md).\n\n### Fixed\n\n## [1.0.0]\n\n### Added\n- Old\n";
  assert.deepEqual(changesIn(log, "2.0.0"), [{ title: "Added", items: ["Big thing, see docs."] }]);
  assert.deepEqual(changesIn(log, "3.0.0"), []);
});

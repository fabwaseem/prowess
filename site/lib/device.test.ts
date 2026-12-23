// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import assert from "node:assert/strict";
import { test } from "node:test";
import { deviceFrom } from "./device.ts";

test("each device gets its own file, and phones none", () => {
  const mac = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)";
  assert.equal(deviceFrom("Mozilla/5.0 (Windows NT 10.0; Win64; x64)", 0).system, "windows");
  assert.deepEqual(deviceFrom(mac, 0, "arm"), { system: "macos", intelMac: false });
  assert.equal(deviceFrom(mac, 0, "x86").intelMac, true);
  assert.deepEqual(deviceFrom(mac, 5), { phone: true });
  assert.equal(deviceFrom("Mozilla/5.0 (X11; Linux x86_64)", 0).system, "linux");
  assert.equal(deviceFrom("Mozilla/5.0 (X11; Linux aarch64)", 0).system, "linux-arm");
  assert.deepEqual(deviceFrom("Mozilla/5.0 (Linux; Android 16)", 5), { phone: true });
});

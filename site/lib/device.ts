// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

"use client";

import { useEffect, useState } from "react";
import type { System } from "./release.ts";

export type Device = { system?: System; phone?: boolean; intelMac?: boolean };

type Hints = { getHighEntropyValues?: (names: string[]) => Promise<{ architecture?: string }> };

export function deviceFrom(agent: string, touchPoints: number, architecture?: string): Device {
  // An iPad calls itself a Mac, but no Mac has a touch screen.
  if (/Android|iPhone|iPad|iPod/.test(agent) || (/Macintosh/.test(agent) && touchPoints > 1)) return { phone: true };
  if (/Windows/.test(agent)) return { system: "windows" };
  if (/Macintosh/.test(agent)) return { system: "macos", intelMac: architecture === "x86" };
  if (/Linux/.test(agent)) return { system: /aarch64|arm/i.test(agent) || architecture === "arm" ? "linux-arm" : "linux" };
  return {};
}

/** Empty until the page runs in a browser, so that the server and it agree. */
export function useDevice(): Device {
  const [device, setDevice] = useState<Device>({});
  useEffect(() => {
    let current = true;
    const { userAgent, maxTouchPoints } = navigator;
    setDevice(deviceFrom(userAgent, maxTouchPoints));
    const hints = (navigator as Navigator & { userAgentData?: Hints }).userAgentData;
    hints?.getHighEntropyValues?.(["architecture"]).then(
      ({ architecture }) => current && setDevice(deviceFrom(userAgent, maxTouchPoints, architecture)),
      () => {}, // The browser keeps it to itself: the first answer stands.
    );
    return () => {
      current = false;
    };
  }, []);
  return device;
}

export const SYSTEM_NAMES: Record<System, string> = {
  windows: "Windows",
  macos: "macOS",
  linux: "Linux",
  "linux-arm": "Linux on ARM",
  "windows-arm": "Windows on ARM",
  fedora: "Fedora",
  "fedora-arm": "Fedora on ARM",
};

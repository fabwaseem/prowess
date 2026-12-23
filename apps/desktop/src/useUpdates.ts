// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useCallback, useEffect, useState } from "react";
import { api } from "./api";
import type { AppInfo, NewVersion } from "./bindings";

const AUTO = "updates";
const LAST = "updates-asked";
const DAY = 24 * 60 * 60 * 1000;
/** The first look should not compete with reading the skills. */
const FIRST = 4000;
const AGAIN = 60 * 60 * 1000;

export interface Updates {
  info?: AppInfo;
  ready?: NewVersion;
  auto: boolean;
  setAuto: (on: boolean) => void;
  look: () => Promise<NewVersion | null>;
}

/** New versions of Prowess itself. */
export function useUpdates(): Updates {
  const [info, setInfo] = useState<AppInfo>();
  const [ready, setReady] = useState<NewVersion>();
  const [auto, setAuto] = useState(() => localStorage.getItem(AUTO) !== "off");

  useEffect(() => {
    api.appInfo().then(setInfo, (error) => console.error("no version:", error));
  }, []);
  useEffect(() => localStorage.setItem(AUTO, auto ? "on" : "off"), [auto]);

  const look = useCallback(async () => {
    const found = await api.fetchUpdate();
    localStorage.setItem(LAST, String(Date.now()));
    setReady(found ?? undefined);
    return found;
  }, []);

  const able = info?.updates;
  useEffect(() => {
    if (!able || !auto) return;
    // Nobody asked for this, so a missing connection is not worth a message.
    const quietly = () => void look().catch((error) => console.warn("no new version:", error));
    // At each start, because what was downloaded before is gone by then.
    const first = setTimeout(quietly, FIRST);
    // By the clock: a timer of a day stops while the computer sleeps.
    const later = setInterval(() => {
      if (Date.now() - Number(localStorage.getItem(LAST)) > DAY) quietly();
    }, AGAIN);
    return () => {
      clearTimeout(first);
      clearInterval(later);
    };
  }, [able, auto, look]);

  return { info, ready, auto, setAuto, look };
}

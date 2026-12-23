// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useSyncExternalStore } from "react";

const QUERY = "(prefers-reduced-motion: reduce)";
const listen = (changed: () => void) => {
  const query = matchMedia(QUERY);
  query.addEventListener("change", changed);
  return () => query.removeEventListener("change", changed);
};

/** Whether someone asked for less motion. The server does not know, and says no. */
export const useCalm = () => useSyncExternalStore(listen, () => matchMedia(QUERY).matches, () => false);

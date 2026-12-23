// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useCallback, useEffect, useState } from "react";

const KEY = "first-start";
/** The window has written this since its first version. */
const USED_BEFORE = "sidebar";

/** Whether to explain what was found. It stays until someone has seen enough. */
export function useFirstStart() {
  const [first, setFirst] = useState(() => {
    const kept = localStorage.getItem(KEY);
    return kept ? kept === "open" : localStorage.getItem(USED_BEFORE) === null;
  });
  useEffect(() => localStorage.setItem(KEY, first ? "open" : "done"), [first]);
  return {
    first,
    finish: useCallback(() => setFirst(false), []),
    again: useCallback(() => setFirst(true), []),
  };
}

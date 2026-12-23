// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useCallback, useRef, useState } from "react";

/** The keys that are down during a click. */
export type Pick = (name: string, event: { ctrlKey: boolean; metaKey: boolean; shiftKey: boolean }) => void;

/** Several rows of a list at once, as in a file manager. */
export function useChoice(shown: string[], selected: string | undefined, show: (name: string) => void) {
  const [chosen, setChosen] = useState<ReadonlySet<string>>(new Set());
  const last = useRef<string>(undefined);
  const toggle = useCallback((name: string) => {
    last.current = name;
    setChosen((before) => {
      const after = new Set(before);
      if (!after.delete(name)) after.add(name);
      return after;
    });
  }, []);
  // Ctrl adds one, Shift everything up to it.
  const pick: Pick = (name, { ctrlKey, metaKey, shiftKey }) => {
    if (ctrlKey || metaKey) return toggle(name);
    const from = shown.indexOf(last.current ?? selected ?? "");
    const to = shown.indexOf(name);
    if (shiftKey && from >= 0) {
      return setChosen((before) => new Set([...before, ...shown.slice(Math.min(from, to), Math.max(from, to) + 1)]));
    }
    last.current = name;
    show(name);
  };
  const allChosen = shown.length > 0 && shown.every((name) => chosen.has(name));
  const chooseAll = () => setChosen(new Set(allChosen ? [] : shown));
  const clear = useCallback(() => setChosen(new Set()), []);
  return { chosen, toggle, pick, allChosen, chooseAll, clear };
}

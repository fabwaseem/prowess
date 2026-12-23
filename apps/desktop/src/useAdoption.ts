// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useCallback, useEffect, useRef, useState } from "react";
import { api, count } from "./api";
import type { Overview } from "./bindings";

const KEY = "take-over";

interface After {
  reload: () => Promise<void>;
  say: (text: string, bad?: boolean) => void;
}

/**
 * Takes over skills of other tools by itself when their source is certain.
 * Their files stay as they are; Prowess only notes where they came from.
 */
export function useAdoption(overview: Overview | undefined, busy: boolean, { reload, say }: After) {
  const [auto, setAuto] = useState(() => localStorage.getItem(KEY) !== "off");
  /** Skills that stay as they are, and why. */
  const [left, setLeft] = useState<ReadonlyMap<string, string>>(new Map());
  const [looking, setLooking] = useState(false);
  const tried = useRef(new Set<string>());

  useEffect(() => {
    if (!auto || !overview || busy || looking || document.querySelector("dialog[open]")) return;
    const place = overview.project ?? "";
    const names = overview.skills.filter((skill) => skill.condition === "unmanaged").map((skill) => `${place}\n${skill.name}`);
    // Once per start: a second look would find the same.
    if (names.every((name) => tried.current.has(name))) return;
    names.forEach((name) => tried.current.add(name));
    setLooking(true);
    api
      .adoptExact()
      .then(async (done) => {
        setLeft((before) => new Map([...before, ...done.left]));
        if (done.taken.length === 0) return;
        await reload();
        say(`Prowess now looks after ${count(done.taken.length, "skill")} from other tools. Their files did not change.`);
      })
      .catch((error) => say(`Could not look for the sources of your skills: ${error}`, true))
      .finally(() => setLooking(false));
  }, [auto, overview, busy, looking, reload, say]);

  const change = useCallback((on: boolean) => {
    setAuto(on);
    localStorage.setItem(KEY, on ? "on" : "off");
    if (on) tried.current.clear();
  }, []);
  return { auto, setAuto: change, left, looking };
}

export type Adoption = ReturnType<typeof useAdoption>;

// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useCallback, useEffect, useRef, useState } from "react";

/** While somebody is still typing. */
const PAUSE = 120;

type Pages<K extends string> = { fitting: number } & Record<K, unknown[]>;

/**
 * What fits a query, and more of it on demand. What was shown stays until the new ones are here.
 * `list` is where an answer has its part of the list. `fetch` must stay the same function.
 */
export function usePages<Q extends { words: string }, K extends string, S extends Pages<K>>(
  query: Q,
  list: K,
  fetch: (query: Q & { from: number }) => Promise<S>,
) {
  const [found, setFound] = useState<S>();
  const [problem, setProblem] = useState<string>();
  const [tries, setTries] = useState(0);
  const key = JSON.stringify(query);
  /** Answers to an older question are thrown away. */
  const turn = useRef(0);
  const asking = useRef(false);

  const ask = useCallback(
    async (from: number) => {
      const mine = turn.current;
      asking.current = true;
      try {
        const next = await fetch({ ...(JSON.parse(key) as Q), from });
        if (mine !== turn.current) return;
        setProblem(undefined);
        setFound((before) => (from > 0 && before ? { ...next, [list]: [...before[list], ...next[list]] } : next));
      } catch (error) {
        if (mine === turn.current) setProblem(String(error));
      } finally {
        if (mine === turn.current) asking.current = false;
      }
    },
    [key, list, fetch],
  );

  useEffect(() => {
    turn.current++;
    asking.current = false;
    const timer = setTimeout(() => void ask(0), (JSON.parse(key) as Q).words ? PAUSE : 0);
    return () => clearTimeout(timer);
  }, [ask, key, tries]);

  const shown = found?.[list].length ?? 0;
  const done = !found || shown >= found.fitting;
  const more = useCallback(() => {
    if (!asking.current && !done) void ask(shown);
  }, [ask, done, shown]);
  const again = useCallback(() => setTries((before) => before + 1), []);
  /** For a list that has grown at its end. */
  const grow = useCallback(() => void ask(shown), [ask, shown]);
  return { found, problem, more, done, again, grow };
}

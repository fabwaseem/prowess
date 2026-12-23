import { useCallback, useEffect, useRef, useState } from "react";
import { api } from "./api";
import type { Query, Shelf } from "./bindings";

/** While somebody is still typing. */
const PAUSE = 120;

/** The skills that fit, and more of them on demand. What was shown stays until the new ones are here. */
export function useShelf(query: Omit<Query, "from">) {
  const [shelf, setShelf] = useState<Shelf>();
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
        const found = await api.discover({ ...(JSON.parse(key) as typeof query), from });
        if (mine !== turn.current) return;
        setProblem(undefined);
        setShelf((before) => (from > 0 && before ? { ...found, skills: [...before.skills, ...found.skills] } : found));
      } catch (error) {
        if (mine === turn.current) setProblem(String(error));
      } finally {
        if (mine === turn.current) asking.current = false;
      }
    },
    [key],
  );

  useEffect(() => {
    turn.current++;
    asking.current = false;
    const timer = setTimeout(() => void ask(0), (JSON.parse(key) as typeof query).words ? PAUSE : 0);
    return () => clearTimeout(timer);
  }, [ask, key, tries]);

  const shown = shelf?.skills.length ?? 0;
  const done = !shelf || shown >= shelf.fitting;
  const more = useCallback(() => {
    if (!asking.current && !done) void ask(shown);
  }, [ask, done, shown]);
  const again = useCallback(() => setTries((before) => before + 1), []);
  return { shelf, problem, more, done, again };
}

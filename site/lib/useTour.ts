// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useInView } from "motion/react";
import { type PointerEvent, type RefObject, useEffect, useRef, useState } from "react";

import { useCalm } from "./useCalm.ts";

export type Step = { press: string } | { wait: number };
type Cursor = { x: number; y: number; down: boolean };

/** Presses the real buttons of a demo with a drawn pointer, until someone takes
    over. `press` names the data-tour attribute of a button. */
export function useTour(root: RefObject<HTMLElement | null>, steps: Step[], begin: () => void) {
  const [cursor, setCursor] = useState<Cursor>();
  const [held, setHeld] = useState(false);
  const [paused, setPaused] = useState(false);
  const [taken, setTaken] = useState(false);
  const seen = useInView(root, { amount: 0.4 });
  const calm = useCalm();
  const running = seen && !held && !paused && !taken && !calm;
  const first = useRef(begin);
  useEffect(() => {
    first.current = begin;
  }, [begin]);

  useEffect(() => {
    document.documentElement.toggleAttribute("data-paused", paused);
  }, [paused]);

  useEffect(() => {
    if (!running) return;
    let stopped = false;
    let timer: ReturnType<typeof setTimeout>;
    const rest = (time: number) => new Promise<void>((done) => (timer = setTimeout(done, time)));
    const press = async (name: string) => {
      const target = root.current?.querySelector<HTMLElement>(`[data-tour="${name}"]`);
      if (!target || !root.current) return;
      const [box, frame] = [target.getBoundingClientRect(), root.current.getBoundingClientRect()];
      const at = { x: box.left - frame.left + box.width * 0.6, y: box.top - frame.top + box.height * 0.6 };
      setCursor({ ...at, down: false });
      await rest(900);
      if (stopped) return;
      setCursor({ ...at, down: true });
      await rest(140);
      if (stopped) return;
      target.click();
      setCursor({ ...at, down: false });
      await rest(500);
    };
    const run = async () => {
      await rest(900);
      while (!stopped) {
        first.current();
        for (const step of steps) {
          if (stopped) return;
          await ("press" in step ? press(step.press) : rest(step.wait));
        }
      }
    };
    void run();
    return () => {
      stopped = true;
      clearTimeout(timer);
      setCursor(undefined);
    };
  }, [running, root, steps]);

  return {
    cursor,
    paused,
    toggle: () => setPaused((now) => !now),
    /** Spread on the demo: a mouse over it holds the tour, a real press ends it. */
    hands: {
      onPointerEnter: (event: PointerEvent) => event.pointerType === "mouse" && setHeld(true),
      onPointerLeave: () => setHeld(false),
      onPointerDown: () => setTaken(true),
      onKeyDown: () => setTaken(true),
    },
  };
}

// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useCallback, useLayoutEffect, useRef, useState } from "react";

const SPARE = 12;

/** Draws only the rows in view, so that thousands of skills stay quick. `head` stays on top of the rows. */
export function useWindow<Box extends HTMLElement>(count: number, height: number, head = 0) {
  const box = useRef<Box>(null);
  const [range, setRange] = useState({ from: 0, to: 40 });
  const follow = useCallback(() => {
    const element = box.current;
    if (!element) return;
    const first = Math.floor(element.scrollTop / height);
    const from = Math.max(0, first - SPARE);
    const to = first + Math.ceil((element.clientHeight || 600) / height) + SPARE;
    setRange((before) => (before.from === from && before.to === to ? before : { from, to }));
  }, [height]);
  useLayoutEffect(() => {
    follow();
    window.addEventListener("resize", follow);
    return () => window.removeEventListener("resize", follow);
  }, [follow, count]);
  const reveal = useCallback(
    (index: number) => {
      const element = box.current;
      if (!element) return;
      const top = index * height;
      const room = element.clientHeight - head - height;
      if (top < element.scrollTop) element.scrollTop = top;
      else if (top > element.scrollTop + room) element.scrollTop = top - room;
    },
    [height, head],
  );
  return { box, follow, reveal, ...range };
}

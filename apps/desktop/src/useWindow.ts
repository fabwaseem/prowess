import { useCallback, useLayoutEffect, useRef, useState } from "react";

const SPARE = 12;

/** Draws only the rows in view, so that thousands of skills stay quick. */
export function useWindow(count: number, height: number) {
  const box = useRef<HTMLDivElement>(null);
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
  return { box, follow, ...range };
}

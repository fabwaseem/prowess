// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useEffect, useRef } from "react";

interface Props {
  /** How many are shown. It looks again after each change. */
  shown: number;
  more: () => void;
}

/** The end of a list that has more. Asks for it before the user gets there. */
export function Endless({ shown, more }: Props) {
  const end = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    const observer = new IntersectionObserver(([entry]) => entry?.isIntersecting && more(), {
      root: end.current!.closest("main"),
      rootMargin: "0px 0px 1200px 0px",
    });
    observer.observe(end.current!);
    return () => observer.disconnect();
  }, [shown, more]);
  return (
    <button ref={end} className="ghost endless" onClick={more}>
      Show more
    </button>
  );
}

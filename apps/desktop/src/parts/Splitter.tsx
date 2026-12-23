// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { type KeyboardEvent, type PointerEvent, useLayoutEffect, useState } from "react";

const KEY = "details-width";
const LEAST = 320;
const MOST = 640;
const START = 384;
const STEP = 16;

const fit = (width: number) => Math.min(MOST, Math.max(LEAST, Math.round(width)));

/** The edge of the details pane, to drag. The width is kept for next time. */
export function Splitter() {
  const [width, setWidth] = useState(() => fit(Number(localStorage.getItem(KEY)) || START));
  useLayoutEffect(() => {
    document.documentElement.style.setProperty("--details", `${width}px`);
    localStorage.setItem(KEY, String(width));
  }, [width]);

  const grab = (event: PointerEvent<HTMLDivElement>) => {
    const handle = event.currentTarget;
    const from = event.clientX;
    handle.setPointerCapture(event.pointerId);
    const move = (now: globalThis.PointerEvent) => setWidth(fit(width + from - now.clientX));
    const drop = () => {
      handle.removeEventListener("pointermove", move);
      handle.removeEventListener("lostpointercapture", drop);
    };
    handle.addEventListener("pointermove", move);
    handle.addEventListener("lostpointercapture", drop);
  };
  const press = (event: KeyboardEvent) => {
    const by = { ArrowLeft: STEP, ArrowRight: -STEP }[event.key];
    if (!by) return;
    event.preventDefault();
    setWidth(fit(width + by));
  };
  return (
    <div
      className="splitter"
      role="separator"
      aria-orientation="vertical"
      aria-label="Width of the details"
      aria-valuenow={width}
      aria-valuemin={LEAST}
      aria-valuemax={MOST}
      tabIndex={0}
      onPointerDown={grab}
      onDoubleClick={() => setWidth(START)}
      onKeyDown={press}
    />
  );
}

// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useEffect, useRef } from "react";

export type Scene = {
  pen: CanvasRenderingContext2D;
  width: number;
  height: number;
  /** Seconds since the scene began, or 0 when things should stay still. */
  time: number;
  still: boolean;
  pointer?: { x: number; y: number };
};

/** Draws while the canvas is on screen and motion is welcome, else once. */
export function useCanvas(draw: (scene: Scene) => void) {
  const ref = useRef<HTMLCanvasElement>(null);
  const latest = useRef(draw);
  useEffect(() => {
    latest.current = draw;
  }, [draw]);

  useEffect(() => {
    const canvas = ref.current;
    const pen = canvas?.getContext("2d");
    if (!canvas || !pen) return;
    const calm = matchMedia("(prefers-reduced-motion: reduce)");
    let frame = 0;
    let visible = false;
    let pointer: Scene["pointer"];
    const start = performance.now();

    const paint = (now: number) => {
      const { clientWidth: width, clientHeight: height } = canvas;
      const scale = Math.min(devicePixelRatio, 2);
      if (canvas.width !== Math.round(width * scale) || canvas.height !== Math.round(height * scale)) {
        canvas.width = Math.round(width * scale);
        canvas.height = Math.round(height * scale);
      }
      pen.setTransform(scale, 0, 0, scale, 0, 0);
      pen.clearRect(0, 0, width, height);
      const still = calm.matches || document.documentElement.hasAttribute("data-paused");
      latest.current({ pen, width, height, still, time: calm.matches ? 0 : (now - start) / 1000, pointer: still ? undefined : pointer });
      frame = visible && !still ? requestAnimationFrame(paint) : 0;
    };
    const wake = () => {
      if (!frame) frame = requestAnimationFrame(paint);
    };

    const seen = new IntersectionObserver(([entry]) => {
      visible = entry?.isIntersecting ?? false;
      if (visible) wake();
    });
    seen.observe(canvas);
    const sized = new ResizeObserver(wake);
    sized.observe(canvas);
    const paused = new MutationObserver(wake);
    paused.observe(document.documentElement, { attributeFilter: ["data-paused"] });
    const follow = ({ clientX, clientY, pointerType }: PointerEvent) => {
      if (!visible || pointerType === "touch") return;
      const { left, top } = canvas.getBoundingClientRect();
      pointer = { x: clientX - left, y: clientY - top };
    };
    addEventListener("pointermove", follow, { passive: true });
    calm.addEventListener("change", wake);
    document.fonts.ready.then(wake);
    return () => {
      cancelAnimationFrame(frame);
      seen.disconnect();
      sized.disconnect();
      paused.disconnect();
      removeEventListener("pointermove", follow);
      calm.removeEventListener("change", wake);
    };
  }, []);

  return ref;
}

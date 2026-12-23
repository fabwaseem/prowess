// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

"use client";

import { useCallback, useEffect, useRef } from "react";
import { type Scene, useCanvas } from "../lib/useCanvas";
import { onWave } from "../lib/wave";

const PITCH = 32;
const REACH = 150;
const SPEED = 620;

/** The dots of the logo, breathing. They swell under the pointer, and turn gold
    where a wave passes. */
export function DotField({ className }: { className?: string }) {
  const waves = useRef<{ x: number; y: number; born?: number }[]>([]);
  const draw = useCallback(({ pen, width, height, time, pointer }: Scene) => {
    waves.current = waves.current.filter((wave) => (wave.born ??= time) > time - 2.4);
    const inset = (width % PITCH) / 2;
    const plain = new Path2D();
    const gold = new Path2D();
    for (let y = PITCH / 2; y < height; y += PITCH) {
      for (let x = inset; x <= width; x += PITCH) {
        const swell = Math.sin(x * 0.009 + time * 0.7) + Math.sin(y * 0.013 - time * 0.5) + Math.sin((x + y) * 0.006 + time * 0.4);
        let radius = 1.6 + Math.max(0, swell) * 0.9;
        let lit = false;
        if (pointer) {
          const near = 1 - Math.hypot(x - pointer.x, y - pointer.y) / REACH;
          if (near > 0) radius += near * 5;
          lit = near > 0.72;
        }
        for (const wave of waves.current) {
          const age = time - (wave.born ?? time);
          const off = Math.abs(Math.hypot(x - wave.x, y - wave.y) - age * SPEED);
          if (off < 60) {
            radius += (1 - off / 60) * 4 * (1 - age / 2.4);
            lit ||= off < 36;
          }
        }
        const path = lit ? gold : plain;
        path.moveTo(x + radius, y);
        path.arc(x, y, radius, 0, 7);
      }
    }
    pen.fillStyle = "rgb(58 110 155 / 0.26)";
    pen.fill(plain);
    pen.fillStyle = "#ffb52b";
    pen.fill(gold);
  }, []);
  const ref = useCanvas(draw);

  useEffect(
    () =>
      onWave(({ x, y }) => {
        const box = ref.current?.getBoundingClientRect();
        if (box) waves.current.push({ x: x - box.left, y: y - box.top });
      }),
    [ref],
  );
  return <canvas ref={ref} className={className} aria-hidden="true" />;
}

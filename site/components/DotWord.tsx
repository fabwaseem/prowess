// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

"use client";

import { useCallback, useRef } from "react";
import { type Scene, useCanvas } from "../lib/useCanvas";

type Grid = { width: number; height: number; pitch: number; dots: [number, number][] };

/** Which dots of a grid lie inside the word, set as wide as the canvas. */
function gridOf(word: string, width: number, height: number, family: string): Grid {
  const pitch = Math.max(5, width / 150);
  const paper = document.createElement("canvas");
  paper.width = Math.ceil(width);
  paper.height = Math.ceil(height);
  const pen = paper.getContext("2d", { willReadFrequently: true });
  if (!pen) return { width, height, pitch, dots: [] };
  pen.font = `700 100px ${family}`;
  const size = (100 * width) / pen.measureText(word).width;
  pen.font = `700 ${size}px ${family}`;
  const { actualBoundingBoxAscent: above, actualBoundingBoxDescent: below } = pen.measureText(word);
  pen.fillText(word, 0, (height + above - below) / 2);
  const { data } = pen.getImageData(0, 0, paper.width, paper.height);
  const dots: Grid["dots"] = [];
  for (let y = pitch / 2; y < height; y += pitch) {
    for (let x = pitch / 2; x < width; x += pitch) {
      if ((data[(Math.floor(y) * paper.width + Math.floor(x)) * 4 + 3] ?? 0) > 128) dots.push([x, y]);
    }
  }
  return { width, height, pitch, dots };
}

/** The name, written in the dots of the logo. A light runs through it now and
    then, and the pointer turns dots gold. */
export function DotWord({ word, className }: { word: string; className?: string }) {
  const grid = useRef<Grid>(undefined);
  const draw = useCallback(
    ({ pen, width, height, time, still, pointer }: Scene) => {
      const family = getComputedStyle(document.body).fontFamily;
      const ready = document.fonts.status === "loaded";
      if (!ready || grid.current?.width !== width || grid.current.height !== height) grid.current = gridOf(word, width, height, family);
      const { pitch, dots } = grid.current;
      const light = still ? -999 : ((time * 260) % (width * 2)) - 100;
      const blue = new Path2D();
      const gold = new Path2D();
      for (const [x, y] of dots) {
        const near = pointer ? Math.hypot(x - pointer.x, y - pointer.y) : Infinity;
        const passing = Math.abs(x + y * 0.4 - light) < 36;
        const radius = pitch * (near < 70 || passing ? 0.46 : 0.34);
        const path = near < 70 || passing ? gold : blue;
        path.moveTo(x + radius, y);
        path.arc(x, y, radius, 0, 7);
      }
      pen.fillStyle = "#8fb3cf";
      pen.fill(blue);
      pen.fillStyle = "#ffbf3f";
      pen.fill(gold);
    },
    [word],
  );
  return <canvas ref={useCanvas(draw)} className={className} role="img" aria-label={word} />;
}

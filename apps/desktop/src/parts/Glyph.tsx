// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { memo } from "react";
import { HUES, topicOf } from "../topics";
import { Icon } from "./Icon";

/** FNV-1a: the same name always gives the same colour. */
function hash(text: string) {
  let value = 0x811c9dc5;
  for (let i = 0; i < text.length; i++) value = Math.imul(value ^ text.charCodeAt(i), 0x01000193);
  return value >>> 0;
}

/** Two letters: `idea-refine` gives IR, `notes` gives No. */
function initials(name: string) {
  const [first = "", second] = name.split(/[^\p{L}\p{N}]+/u).filter(Boolean);
  return second ? (first[0]! + second[0]!).toUpperCase() : first.slice(0, 1).toUpperCase() + first.slice(1, 2);
}

/** A skill's icon: what it is about, or else its letters. */
export const Glyph = memo(function Glyph({ name, size = 28 }: { name: string; size?: number }) {
  const topic = topicOf(name);
  const hue = topic?.hue ?? HUES[hash(name) % HUES.length];
  return (
    <span className="glyph" data-hue={hue} style={{ "--size": `${size}px` } as React.CSSProperties} aria-hidden="true">
      {topic ? <Icon of={topic.icon} size={Math.round(size * 0.58)} /> : initials(name)}
    </span>
  );
});

const SPOTS = [6, 16, 26];

/** The app's own mark. */
export function Mark({ size = 26 }: { size?: number }) {
  return (
    <svg className="mark" width={size} height={size} viewBox="0 0 32 32" aria-hidden="true">
      {SPOTS.flatMap((y, row) =>
        SPOTS.map((x, column) => {
          const middle = row === 1 && column === 1;
          return <circle key={`${row}${column}`} cx={x} cy={y} r={middle ? 5 : 3} className={middle ? "bright" : "on"} />;
        }),
      )}
    </svg>
  );
}

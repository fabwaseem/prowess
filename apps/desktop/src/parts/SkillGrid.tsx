// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Alert02Icon, Refresh01Icon } from "@hugeicons/core-free-icons";
import { type KeyboardEvent, useEffect, useLayoutEffect, useState } from "react";
import { isSerious } from "../api";
import { useWindow } from "../useWindow";
import { Glyph } from "./Glyph";
import { Icon } from "./Icon";
import type { ViewProps } from "./SkillList";

/* The same as in pages.css. */
const GAP = 6;
const WIDTH = 116 + GAP;
const HEIGHT = 118 + GAP;
const SIDE = 14;
const TOP = 12;
const BOTTOM = 72;

/** Every skill as an icon with its name, as in a folder. */
export function SkillGrid({ skills, scan, updates, selected, chosen, show, pick, toggle, menu, press }: ViewProps) {
  const [wide, setWide] = useState(4);
  const rows = Math.ceil(skills.length / wide);
  const { box, follow, reveal, from, to: end } = useWindow<HTMLDivElement>(rows, HEIGHT, TOP);
  useLayoutEffect(() => {
    const element = box.current;
    if (!element || !("ResizeObserver" in window)) return;
    const measure = () => setWide(Math.max(1, Math.floor((element.clientWidth - 2 * SIDE + GAP) / WIDTH)));
    measure();
    const watch = new ResizeObserver(measure);
    watch.observe(element);
    return () => watch.disconnect();
  }, [box]);
  const at = skills.findIndex((skill) => skill.name === selected);
  useEffect(() => {
    if (at >= 0) reveal(Math.floor(at / wide));
  }, [at, wide, reveal]);
  const keys = (event: KeyboardEvent) => {
    const to = { ArrowRight: at + 1, ArrowLeft: at - 1, ArrowDown: at + wide, ArrowUp: at - wide, Home: 0, End: skills.length - 1 }[event.key];
    if (to === undefined) return press(event);
    event.preventDefault();
    const next = skills[Math.min(skills.length - 1, Math.max(0, to))];
    if (next) show(next.name);
    // The icon that had the focus may be gone after scrolling.
    box.current?.focus({ preventScroll: true });
  };
  return (
    <div className="tiles" ref={box} tabIndex={0} aria-label="Skills" data-choosing={chosen.size > 0 || undefined} onScroll={follow} onKeyDown={keys}>
      {/* The room for what is not drawn is inside the box, so it cannot stretch it. */}
      <ul
        aria-label="Skills"
        style={{
          gridTemplateColumns: `repeat(${wide}, minmax(0, 1fr))`,
          paddingTop: TOP + from * HEIGHT,
          paddingBottom: BOTTOM + Math.max(0, rows - end) * HEIGHT,
        }}
      >
      {skills.slice(from * wide, end * wide).map((skill, index) => {
        const { name } = skill;
        const scanned = scan?.get(name);
        return (
          <li
            key={name}
            aria-setsize={skills.length}
            aria-posinset={from * wide + index + 1}
            data-selected={name === selected || undefined}
            data-chosen={chosen.has(name) || undefined}
            data-condition={skill.condition}
            title={scanned?.description ?? undefined}
            onClick={(event) => pick(name, event)}
            onContextMenu={(event) => menu(event, skill)}
          >
            <input type="checkbox" aria-label={`Choose ${name}`} checked={chosen.has(name)} onClick={(event) => event.stopPropagation()} onChange={() => toggle(name)} />
            <Glyph name={name} size={52} />
            <button aria-expanded={name === selected}>{name}</button>
            {scanned?.findings.some(isSerious) && (
              <span className="mark-bad" role="img" aria-label="Serious danger signs">
                <Icon of={Alert02Icon} size={12} />
              </span>
            )}
            {updates?.get(name)?.ready && (
              <span className="mark-new" role="img" aria-label="Update ready">
                <Icon of={Refresh01Icon} size={12} />
              </span>
            )}
          </li>
        );
      })}
      </ul>
    </div>
  );
}

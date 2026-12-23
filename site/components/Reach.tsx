// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

"use client";

import { AnimatePresence } from "motion/react";
import * as m from "motion/react-m";
import { useLayoutEffect, useRef, useState } from "react";
import { SHOWN, filesFor, nameOf } from "../lib/agents";
import { Logo } from "./Icon";
import css from "./Reach.module.css";

type Thing = { name: string; kind: "skill" | "server"; agents: string[] };
const THINGS: Thing[] = [
  { name: "context7", kind: "server", agents: ["claude-code", "codex", "cursor"] },
  { name: "playwright", kind: "server", agents: ["claude-code", "gemini-cli"] },
  { name: "linear", kind: "server", agents: ["cursor"] },
  { name: "pdf", kind: "skill", agents: ["claude-code", "codex", "github-copilot", "opencode", "kiro"] },
  { name: "frontend-design", kind: "skill", agents: ["claude-code", "cursor"] },
  { name: "webapp-testing", kind: "skill", agents: ["codex", "gemini-cli"] },
];

type Lines = { from: string; to: Record<string, string> };
const curve = (x1: number, y1: number, x2: number, y2: number) => {
  const half = (x1 + x2) / 2;
  return `M${x1} ${y1}C${half} ${y1} ${half} ${y2} ${x2} ${y2}`;
};

/** One thing on the left, the agents on the right, and what is written between. */
export function Reach() {
  const [things, setThings] = useState(THINGS);
  const [chosen, setChosen] = useState(0);
  const [lines, setLines] = useState<Lines>();
  const map = useRef<HTMLDivElement>(null);
  const thing = things[chosen]!;
  const files = filesFor(thing.kind, thing.name, thing.agents);

  useLayoutEffect(() => {
    const root = map.current;
    if (!root) return;
    const measure = () => {
      const frame = root.getBoundingClientRect();
      const place = (name: string) => {
        const box = root.querySelector(`[data-at="${name}"]`)!.getBoundingClientRect();
        return { left: box.left - frame.left, right: box.right - frame.left, y: box.top - frame.top + box.height / 2 };
      };
      const [start, hub] = [place(`thing-${chosen}`), place("hub")];
      setLines({
        from: curve(start.right, start.y, hub.left, hub.y),
        to: Object.fromEntries(SHOWN.map((id) => [id, curve(hub.right, hub.y, place(id).left, place(id).y)])),
      });
    };
    const sized = new ResizeObserver(measure);
    sized.observe(root);
    return () => sized.disconnect();
  }, [chosen]);

  const toggle = (id: string) =>
    setThings((all) =>
      all.map((one, at) => (at === chosen ? { ...one, agents: SHOWN.filter((agent) => (agent === id) !== one.agents.includes(agent)) } : one)),
    );

  return (
    <div className={`${css.board} dark`}>
      <div ref={map} className={css.map}>
        {lines && (
          <svg className={css.lines} aria-hidden="true">
            {SHOWN.map((id) => <path key={id} d={lines.to[id]} className={css.idle} />)}
            <path d={lines.from} className={css.live} />
            {thing.agents.map((id) => <path key={`${chosen}-${id}`} d={lines.to[id]} className={css.live} />)}
            <path key={`${chosen}-${thing.agents.length}`} d={lines.from} pathLength={100} className={css.pulse} />
            {thing.agents.map((id) => <path key={`${chosen}-${thing.agents.length}-${id}`} d={lines.to[id]} pathLength={100} className={`${css.pulse} ${css.later}`} />)}
          </svg>
        )}
        <ul className={css.things} aria-label="Skills and MCP servers">
          {things.map(({ name, kind }, at) => (
            <li key={name}>
              <button type="button" data-at={`thing-${at}`} aria-pressed={at === chosen} onClick={() => setChosen(at)}>
                {name}<small>{kind === "skill" ? "Skill" : "MCP server"}</small>
              </button>
            </li>
          ))}
        </ul>
        <m.div key={`${chosen}-${thing.agents.length}`} data-at="hub" className={css.hub} initial={{ scale: 1.12 }} animate={{ scale: 1 }}>
          <img src="/mark.svg" alt="Prowess" width={104} height={104} />
        </m.div>
        <ul className={css.agents} aria-label={`Agents that can use ${thing.name}`}>
          {SHOWN.map((id) => {
            const on = thing.agents.includes(id);
            return (
              <li key={id}>
                <button type="button" data-at={id} aria-pressed={on} onClick={() => toggle(id)}>
                  <span className={css.logo}><Logo id={id} size={20} /></span>{nameOf(id)}<i />
                </button>
              </li>
            );
          })}
        </ul>
      </div>
      <div className={css.files} aria-live="polite">
        <p>{thing.agents.length ? <>Prowess writes <b>{thing.name}</b> to</> : <>No agent has <b>{thing.name}</b> now. Press one to give it back.</>}</p>
        <ul>
          <AnimatePresence mode="popLayout" initial={false}>
            {files.map((file) => (
              <m.li key={file} layout initial={{ opacity: 0, y: 10 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }}>{file}</m.li>
            ))}
          </AnimatePresence>
        </ul>
      </div>
    </div>
  );
}

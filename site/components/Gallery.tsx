// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

"use client";

import { AnimatePresence } from "motion/react";
import * as m from "motion/react-m";
import Image from "next/image";
import { type KeyboardEvent, useState } from "react";
import css from "./Gallery.module.css";

const VIEWS = [
  { id: "home", name: "Home", text: "What is installed, what needs you, and what each agent has.", alt: "Home of Prowess, with the numbers of skills, MCP servers and plugins, what needs attention and what each agent has" },
  { id: "skill", name: "Skill details", text: "Instructions, files and safety check of a skill, and a dot for each agent.", alt: "The list of installed skills in Prowess, with the pdf skill open beside it" },
  { id: "servers", name: "MCP servers", text: "The official registry by GitHub stars, with a filter for servers that need no key.", alt: "Discover MCP servers in Prowess, a grid of servers with their publishers and stars" },
  { id: "plugins", name: "Plugins", text: "The public lists for Claude Code, Codex, Copilot and more, on one page.", alt: "Discover plugins in Prowess, filtered to Claude Code" },
] as const;

const SIZES = "(max-width: 760px) 720px, (max-width: 1240px) 88vw, 1080px";

export function Gallery() {
  const [at, setAt] = useState(0);
  const [used, setUsed] = useState(false);
  const view = VIEWS[at]!;
  const move = (event: KeyboardEvent<HTMLDivElement>) => {
    const step = { ArrowRight: 1, ArrowLeft: -1 }[event.key];
    if (!step) return;
    const next = (at + step + VIEWS.length) % VIEWS.length;
    setAt(next);
    event.currentTarget.querySelectorAll<HTMLElement>("[role=tab]")[next]?.focus();
  };
  return (
    <div className={css.gallery}>
      <div className={css.tabs} role="tablist" aria-label="Pages of the app" onPointerEnter={() => setUsed(true)} onFocus={() => setUsed(true)} onKeyDown={move}>
        {VIEWS.map(({ id, name }, index) => (
          <button key={id} type="button" role="tab" id={`tab-${id}`} aria-selected={index === at} aria-controls="gallery-view" tabIndex={index === at ? 0 : -1} onClick={() => setAt(index)}>
            {index === at && <m.i layoutId="gallery-tab" className={css.here} />}
            <span>{name}</span>
          </button>
        ))}
      </div>
      <p className={css.text}>{view.text}</p>
      <div className={css.stage} id="gallery-view" role="tabpanel" aria-labelledby={`tab-${view.id}`}>
        <AnimatePresence initial={false}>
          <m.div key={view.id} className={css.shot} initial={{ opacity: 0, y: 40, scale: 0.97 }} animate={{ opacity: 1, y: 0, scale: 1 }} exit={{ opacity: 0 }}>
            <Image src={`/img/${view.id}.webp`} alt={view.alt} width={1860} height={1200} quality={90} sizes={SIZES} loading={used ? "eager" : "lazy"} />
          </m.div>
        </AnimatePresence>
        {/* The other pictures come as soon as someone is about to ask for them. */}
        {used && <div hidden>{VIEWS.map(({ id }) => id !== view.id && <Image key={id} src={`/img/${id}.webp`} alt="" width={1860} height={1200} quality={90} sizes={SIZES} loading="eager" />)}</div>}
      </div>
    </div>
  );
}

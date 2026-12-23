// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

"use client";

import { AnimatePresence } from "motion/react";
import * as m from "motion/react-m";
import { useState } from "react";
import { AGENTS } from "../lib/agents";
import css from "./Agents.module.css";
import { Logo } from "./Icon";

const FILTERS = [
  { name: "All agents", fits: () => true, text: "The app shows only the ones that are on your computer." },
  { name: "Plugins too", fits: (agent: (typeof AGENTS)[number]) => agent.plugins, text: "Prowess finds, installs and removes plugins for these." },
  { name: "Tested", fits: (agent: (typeof AGENTS)[number]) => agent.tested, text: "The real program listed the skills that Prowess had installed. The others follow the agent’s documentation." },
];

export function Agents() {
  const [at, setAt] = useState(0);
  const filter = FILTERS[at]!;
  return (
    <>
      <div className={css.filters} role="group" aria-label="Filter the agents">
        {FILTERS.map(({ name, fits }, index) => (
          <button key={name} type="button" aria-pressed={index === at} onClick={() => setAt(index)}>
            {name}<span>{AGENTS.filter(fits).length}</span>
          </button>
        ))}
        <p aria-live="polite">{filter.text}</p>
      </div>
      <ul className={css.agents}>
        <AnimatePresence mode="popLayout" initial={false}>
          {AGENTS.filter(filter.fits).map(({ id, name }) => (
            <m.li key={id} layout initial={{ opacity: 0, scale: 0.8 }} animate={{ opacity: 1, scale: 1 }} exit={{ opacity: 0, scale: 0.8 }}>
              <Logo id={id} size={34} />{name}
            </m.li>
          ))}
        </AnimatePresence>
      </ul>
    </>
  );
}

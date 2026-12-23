// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

"use client";

import { Cancel01Icon, File01Icon, ShieldCheckIcon, Tick02Icon } from "@hugeicons/core-free-icons";
import { AnimatePresence } from "motion/react";
import * as m from "motion/react-m";
import { useEffect, useRef, useState } from "react";
import { filesFor, nameOf } from "../lib/agents";
import type { Item, Kind } from "../lib/catalogue";
import css from "./AppDemo.module.css";
import { Icon, Logo } from "./Icon";

const HERE = ["claude-code", "codex", "github-copilot", "cursor", "opencode"];

/** What would be written, before it is. */
export function InstallPlan({ item, kind, close, install }: { item: Item; kind: Kind; close: () => void; install: (agents: number) => void }) {
  const offered = kind === "plugins" ? ["claude-code"] : HERE;
  const [agents, setAgents] = useState(offered);
  const [busy, setBusy] = useState(false);
  const ref = useRef<HTMLDivElement>(null);
  const files = kind === "plugins" ? [] : filesFor(kind === "skills" ? "skill" : "server", item.name, agents);

  const finish = useRef(install);
  useEffect(() => {
    finish.current = install;
  }, [install]);
  useEffect(() => {
    if (!busy) return;
    const timer = setTimeout(() => finish.current(agents.length), 900);
    return () => clearTimeout(timer);
  }, [busy, agents.length]);

  // Only for people with the keyboard in the demo: the tour must not take the focus.
  useEffect(() => {
    if (ref.current?.parentElement?.contains(document.activeElement)) ref.current.focus({ preventScroll: true });
  }, []);

  return (
    <m.div ref={ref} className={css.plan} role="dialog" aria-label={`Install ${item.name}`} tabIndex={-1} initial={{ x: "105%" }} animate={{ x: 0 }} exit={{ x: "105%" }} onKeyDown={(event) => event.key === "Escape" && close()}>
      <div className={css.planHead}>
        <span className={css.mark} style={{ backgroundColor: item.colour }} aria-hidden="true">{item.mark}</span>
        <p><b>{item.name}</b><small>{item.by}</small></p>
        <button type="button" onClick={close} aria-label="Close"><Icon icon={Cancel01Icon} /></button>
      </div>
      <p className={css.label}>Install for</p>
      <ul className={css.agents}>
        {offered.map((id) => {
          const on = agents.includes(id);
          return (
            <li key={id}>
              <button type="button" aria-pressed={on} disabled={kind === "plugins" || busy} onClick={() => setAgents(on ? agents.filter((one) => one !== id) : offered.filter((one) => one === id || agents.includes(one)))}>
                <Logo id={id} size={18} />{nameOf(id)}<i>{on && <Icon icon={Tick02Icon} size={12} />}</i>
              </button>
            </li>
          );
        })}
      </ul>
      <p className={css.label}>{kind === "plugins" ? "How" : "Writes"}</p>
      <ul className={css.files}>
        <AnimatePresence mode="popLayout" initial={false}>
          {files.map((file) => (
            <m.li key={file} layout="position" initial={{ opacity: 0, x: 20 }} animate={{ opacity: 1, x: 0 }} exit={{ opacity: 0 }}>
              <Icon icon={File01Icon} size={14} />{file}
            </m.li>
          ))}
        </AnimatePresence>
        {kind === "plugins" && <li>Claude Code installs it with its own command.</li>}
        {kind !== "plugins" && files.length === 0 && <li>Nothing. Choose an agent.</li>}
      </ul>
      <p className={css.promise}><Icon icon={ShieldCheckIcon} size={16} />Checked for danger signs first</p>
      <button type="button" className={css.confirm} data-tour="confirm" data-busy={busy || undefined} disabled={busy || agents.length === 0} onClick={() => setBusy(true)}>
        <span>{busy ? "Installing" : `Install for ${agents.length} ${agents.length === 1 ? "agent" : "agents"}`}</span>
      </button>
    </m.div>
  );
}

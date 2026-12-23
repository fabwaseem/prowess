// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

"use client";

import { CheckmarkBadge01Icon, CheckmarkCircle02Icon, Download04Icon, LibraryIcon, PauseIcon, PlayIcon, Plug01Icon, PuzzleIcon, Search01Icon, StarIcon } from "@hugeicons/core-free-icons";
import { AnimatePresence } from "motion/react";
import * as m from "motion/react-m";
import { useCallback, useRef, useState } from "react";
import { CATALOGUE, type Item, type Kind, TOTALS } from "../lib/catalogue";
import { type Step, useTour } from "../lib/useTour";
import { sendWave } from "../lib/wave";
import css from "./AppDemo.module.css";
import { Icon } from "./Icon";
import { InstallPlan } from "./InstallPlan";

const PAGES: { kind: Kind; name: string; icon: typeof LibraryIcon; before: number }[] = [
  { kind: "skills", name: "Skills", icon: LibraryIcon, before: 6 },
  { kind: "servers", name: "MCP servers", icon: Plug01Icon, before: 3 },
  { kind: "plugins", name: "Plugins", icon: PuzzleIcon, before: 10 },
];
const STEPS: Step[] = [
  { press: "find-skills" }, { wait: 700 }, { press: "confirm" }, { wait: 1900 },
  { press: "page-servers" }, { press: "Fetch" }, { wait: 700 }, { press: "confirm" }, { wait: 1900 },
  { press: "page-plugins" }, { press: "code-review" }, { wait: 700 }, { press: "confirm" }, { wait: 2600 },
];

type Got = { kind: Kind; name: string; agents: number };

/** A small working copy of the Discover pages. Nothing here installs anything. */
export function AppDemo() {
  const root = useRef<HTMLDivElement>(null);
  const [kind, setKind] = useState<Kind>("skills");
  const [query, setQuery] = useState("");
  const [asked, setAsked] = useState<Item>();
  const [got, setGot] = useState<Got[]>([]);
  const begin = useCallback(() => {
    setKind("skills");
    setQuery("");
    setAsked(undefined);
    setGot([]);
  }, []);
  const tour = useTour(root, STEPS, begin);

  const page = PAGES.find((one) => one.kind === kind) ?? PAGES[0]!;
  const wanted = query.trim().toLowerCase();
  const items = CATALOGUE[kind].filter(({ name, by, about }) => `${name} ${by} ${about}`.toLowerCase().includes(wanted));
  const has = (item: Item) => got.some((one) => one.kind === kind && one.name === item.name);
  const last = got.at(-1);

  const open = (next: Kind) => {
    setKind(next);
    setQuery("");
    setAsked(undefined);
  };
  const install = (item: Item, agents: number) => {
    setGot((before) => [...before, { kind, name: item.name, agents }]);
    setAsked(undefined);
    if (root.current) sendWave(root.current);
  };

  return (
    <div className={css.frame}>
      <div ref={root} className={css.window} {...tour.hands} role="group" aria-label="A demo of the Prowess app that you can use">
        <div className={css.bar}>
          <img src="/mark.svg" alt="" width={22} height={22} />
          <b>Prowess</b>
          <span className={css.controls} aria-hidden="true"><i /><i /><i /></span>
        </div>
        <nav className={css.side} aria-label="Pages of the demo">
          <p>Discover</p>
          {PAGES.map((one) => (
            <button key={one.kind} type="button" data-tour={`page-${one.kind}`} aria-current={one.kind === kind ? "page" : undefined} onClick={() => open(one.kind)}>
              {one.kind === kind && <m.i layoutId="demo-page" className={css.here} />}
              <Icon icon={one.icon} />
              <span>{one.name}</span>
            </button>
          ))}
          <p>Installed</p>
          <dl>
            {PAGES.map((one) => {
              const count = one.before + got.filter((item) => item.kind === one.kind).length;
              return (
                <div key={one.kind}>
                  <dt>{one.name}</dt>
                  <m.dd key={count} initial={{ scale: count > one.before ? 1.7 : 1, color: count > one.before ? "#c98a08" : "#4e6072" }} animate={{ scale: 1, color: "#4e6072" }} transition={{ duration: 0.7 }}>
                    {count}
                  </m.dd>
                </div>
              );
            })}
          </dl>
        </nav>
        <div className={css.pane}>
          <div className={css.top}>
            <p className={css.title}>
              Discover {page.kind === "servers" ? page.name : page.name.toLowerCase()}
              <small>{TOTALS[kind].toLocaleString("en-US")} in the app, {CATALOGUE[kind].length} here</small>
            </p>
            <label>
              <Icon icon={Search01Icon} size={16} />
              <span className="hidden">Search the demo</span>
              <input type="search" value={query} placeholder="Search" onChange={(event) => setQuery(event.target.value)} />
            </label>
          </div>
          <ul className={css.cards}>
            {items.map((item, at) => (
              <m.li key={`${kind}-${item.name}`} layout="position" initial={{ opacity: 0, y: 12 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: at * 0.03 }}>
                <div className={css.who}>
                  <span className={css.mark} style={{ backgroundColor: item.colour }} aria-hidden="true">{item.mark}</span>
                  <p>
                    <b>{item.name}{item.official && <Icon icon={CheckmarkBadge01Icon} size={15} className={css.official} />}</b>
                    <small>{item.by}</small>
                  </p>
                </div>
                <p className={css.about}>{item.about}</p>
                <div className={css.foot}>
                  <span><Icon icon={kind === "servers" ? StarIcon : Download04Icon} size={14} />{item.count}</span>
                  {has(item) ? (
                    <m.span className={css.done} initial={{ scale: 0.6 }} animate={{ scale: 1 }}>
                      <Icon icon={CheckmarkCircle02Icon} size={16} />Installed
                    </m.span>
                  ) : (
                    <button type="button" data-tour={item.name} onClick={() => setAsked(item)} aria-label={`Install ${item.name}`}>
                      {kind === "servers" ? "Add" : "Install"}
                    </button>
                  )}
                </div>
              </m.li>
            ))}
          </ul>
          {items.length === 0 && <p className={css.none}>Nothing in this demo is called “{query}”. The app searches all {TOTALS[kind].toLocaleString("en-US")}.</p>}
        </div>
        <AnimatePresence>
          {asked && <InstallPlan key={asked.name} item={asked} kind={kind} close={() => setAsked(undefined)} install={(agents) => install(asked, agents)} />}
        </AnimatePresence>
        <div className={css.status} aria-live="polite">
          {last ? (
            <>
              <span>{last.name} is installed for {last.agents} {last.agents === 1 ? "agent" : "agents"}.</span>
              {last.kind !== "plugins" && <button type="button" onClick={() => setGot((before) => before.slice(0, -1))}>Undo</button>}
            </>
          ) : (
            <span>Ready</span>
          )}
        </div>
        {tour.cursor && (
          <m.svg className={css.cursor} width="26" height="28" viewBox="0 0 26 28" aria-hidden="true" initial={{ opacity: 0, x: tour.cursor.x + 80, y: tour.cursor.y + 120 }} animate={{ opacity: 1, x: tour.cursor.x, y: tour.cursor.y, scale: tour.cursor.down ? 0.8 : 1 }} transition={{ type: "spring", stiffness: 90, damping: 18 }}>
            <path d="M3 2l19 11.2-8.6 1.9L9.2 23z" fill="#122131" stroke="#fff" strokeWidth="2" strokeLinejoin="round" />
          </m.svg>
        )}
      </div>
      <button type="button" className={css.pause} onClick={tour.toggle}>
        <Icon icon={tour.paused ? PlayIcon : PauseIcon} size={16} />
        {tour.paused ? "Play the motion" : "Pause the motion"}
      </button>
    </div>
  );
}

// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

"use client";

import {
  Alert02Icon, ArrowLeft01Icon, ArrowRight01Icon, Cancel01Icon, CheckmarkCircle02Icon, Clock04Icon, Globe02Icon, Home01Icon, LibraryIcon,
  MinusSignIcon, PauseIcon, PlayIcon, Plug01Icon, Pulse01Icon, PuzzleIcon, Robot01Icon, Search01Icon, Settings02Icon, Shield01Icon,
  SidebarLeftIcon, SquareIcon, UnfoldMoreIcon,
} from "@hugeicons/core-free-icons";
import * as m from "motion/react-m";
import { useCallback, useEffect, useRef, useState } from "react";
import { type Item, type Kind, factsOf, isSerious } from "../lib/catalogue";
import { type Step, useTour } from "../lib/useTour";
import { sendWave } from "../lib/wave";
import css from "./AppDemo.module.css";
import { DemoPage, HERE } from "./DemoPage";
import { DemoPlan } from "./DemoPlan";
import { Icon } from "./Icon";

type Entry = { name: string; icon: typeof LibraryIcon; kind?: Kind; count?: Kind | "risky" };
/** As in the app's sidebar. Those without a kind are only in the app. */
const GROUPS: { heading?: string; entries: Entry[] }[] = [
  { entries: [{ name: "Home", icon: Home01Icon }] },
  {
    heading: "Installed",
    entries: [
      { name: "Skills", icon: LibraryIcon, count: "skills" },
      { name: "MCP servers", icon: Plug01Icon, count: "servers" },
      { name: "Plugins", icon: PuzzleIcon, count: "plugins" },
    ],
  },
  {
    heading: "Discover",
    entries: [
      { name: "Skills", icon: LibraryIcon, kind: "skills" },
      { name: "MCP servers", icon: Plug01Icon, kind: "servers" },
      { name: "Plugins", icon: PuzzleIcon, kind: "plugins" },
    ],
  },
  {
    heading: "Manage",
    entries: [
      { name: "Agents", icon: Robot01Icon },
      { name: "Safety", icon: Shield01Icon, count: "risky" },
      { name: "Health", icon: Pulse01Icon },
      { name: "History", icon: Clock04Icon },
    ],
  },
  { entries: [{ name: "Settings", icon: Settings02Icon }] },
];
/** What the computer of the pictures had. */
const BEFORE = { skills: 6, servers: 3, plugins: 10, risky: 2 };
const DONE: Record<Kind, string> = {
  skills: "Done. You can undo this under History.",
  servers: "Done. Agents notice it when they start again.",
  plugins: "Done. Claude Code notices it when it starts again.",
};
const STEPS: Step[] = [
  { press: "find-skills" }, { wait: 1300 }, { press: "confirm" }, { wait: 2600 },
  { press: "page-servers" }, { press: "Fetch" }, { wait: 900 }, { press: "continue" }, { wait: 1300 }, { press: "confirm" }, { wait: 2600 },
  { press: "page-plugins" }, { press: "code-review" }, { wait: 1300 }, { press: "confirm" }, { wait: 3000 },
];
const START = { pages: ["skills"] as Kind[], at: 0 };

/** The app's own window with its three Discover pages. Nothing here installs anything. */
export function AppDemo() {
  const root = useRef<HTMLDivElement>(null);
  const [trail, setTrail] = useState(START);
  const [sidebar, setSidebar] = useState(true);
  const [agents, setAgents] = useState(HERE);
  const [asked, setAsked] = useState<Item>();
  const [got, setGot] = useState<{ kind: Kind; item: Item }[]>([]);
  const [busy, setBusy] = useState<{ kind: Kind; item: Item }>();
  const [message, setMessage] = useState<string>();
  const begin = useCallback(() => {
    setTrail(START);
    setAgents(HERE);
    setAsked(undefined);
    setGot([]);
    setBusy(undefined);
    setMessage(undefined);
  }, []);
  const tour = useTour(root, STEPS, begin);
  const close = useCallback(() => setAsked(undefined), []);

  useEffect(() => {
    if (!busy) return;
    const timer = setTimeout(() => {
      setGot((before) => [...before, busy]);
      setMessage(DONE[busy.kind]);
      setBusy(undefined);
      if (root.current) sendWave(root.current);
    }, 900);
    return () => clearTimeout(timer);
  }, [busy]);

  const kind = trail.pages[trail.at]!;
  const open = (next: Kind) => {
    setMessage(undefined);
    if (next !== kind) setTrail(({ pages, at }) => ({ pages: [...pages.slice(0, at + 1), next], at: at + 1 }));
  };
  const move = (by: number) => setTrail(({ pages, at }) => ({ pages, at: at + by }));
  const elsewhere = (what: string) => setMessage(`“${what}” is in the app. Here you can try the three Discover pages.`);
  const count = (of: Kind) => BEFORE[of] + got.filter((one) => one.kind === of).length;
  const risky = BEFORE.risky + got.filter((one) => factsOf(one.kind, one.item.name).signs.some(isSerious)).length;

  return (
    <div className={css.frame}>
      <div ref={root} className={css.window} data-sidebar={sidebar || undefined} {...tour.hands} role="group" aria-label="A demo of the Prowess app that you can use">
        <div className={css.shell} inert={!!asked}>
          <div className={css.titlebar}>
            <div className={css.start}>
              <span className={css.brand}><Mark />Prowess</span>
              <button type="button" aria-label="Sidebar" aria-pressed={sidebar} onClick={() => setSidebar(!sidebar)}><Icon icon={SidebarLeftIcon} size={17} /></button>
              <button type="button" aria-label="Back" disabled={trail.at === 0} onClick={() => move(-1)}><Icon icon={ArrowLeft01Icon} size={17} /></button>
              <button type="button" aria-label="Forward" disabled={trail.at === trail.pages.length - 1} onClick={() => move(1)}><Icon icon={ArrowRight01Icon} size={17} /></button>
            </div>
            <button type="button" className={css.jump} onClick={() => elsewhere("Find anything")}>
              <Icon icon={Search01Icon} size={14} /><span>Find anything, or run a command</span><kbd>Ctrl K</kbd>
            </button>
            <div className={css.windowButtons} aria-hidden="true">
              <Icon icon={MinusSignIcon} size={14} /><Icon icon={SquareIcon} size={11} /><Icon icon={Cancel01Icon} size={15} />
            </div>
          </div>
          <nav className={css.sidebar} aria-label="Pages of the demo">
            <button type="button" className={css.place} onClick={() => elsewhere("Open a project folder")}>
              <Icon icon={Globe02Icon} size={17} /><span>All my projects</span><Icon icon={UnfoldMoreIcon} size={13} />
            </button>
            {GROUPS.map(({ heading, entries }) => (
              <div key={entries[0]!.name + heading} data-only={!entries[0]!.kind || undefined}>
                {heading && <p>{heading}</p>}
                {entries.map(({ name, icon, kind: page, count: of }) => (
                  <button key={name} type="button" data-tour={page && `page-${page}`} aria-label={page && `Discover ${name}`} aria-current={page === kind ? "page" : undefined} onClick={() => (page ? open(page) : elsewhere(name))}>
                    <Icon icon={icon} size={17} />
                    <span>{name}</span>
                    {of && <Tally of={of === "risky" ? risky : count(of)} warn={of === "risky"} />}
                  </button>
                ))}
              </div>
            ))}
          </nav>
          <div className={css.stage}>
            <DemoPage key={kind} {...{ kind, agents, setAgents, elsewhere }} busy={!!busy} has={(item) => got.some((one) => one.kind === kind && one.item === item)} look={setAsked} />
            <div className={css.toasts} role="status">
              {message && !busy && (
                <m.div key={message} className={css.toast} initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }} transition={{ duration: 0.16 }}>
                  <Icon icon={CheckmarkCircle02Icon} /><span>{message}</span>
                  <button type="button" aria-label="Dismiss" onClick={() => setMessage(undefined)}><Icon icon={Cancel01Icon} size={15} /></button>
                </m.div>
              )}
            </div>
          </div>
          <div className={css.statusbar}>
            <span>All my projects</span>
            <span>{count("skills")} skills</span>
            <span>{count("servers")} MCP servers</span>
            <span>{count("plugins")} plugins</span>
            <span className={css.warn}><Icon icon={Alert02Icon} size={13} />{risky} with serious danger signs</span>
            <span className={css.doing}>{busy ? <i /> : <Icon icon={CheckmarkCircle02Icon} size={13} />}{busy ? "Making the changes…" : "Ready"}</span>
          </div>
        </div>
        {asked && <DemoPlan key={asked.name} item={asked} kind={kind} start={agents} close={close} apply={() => { setBusy({ kind, item: asked }); close(); }} />}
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

const SPOTS = [6, 16, 26];

function Mark() {
  return (
    <svg width={18} height={18} viewBox="0 0 32 32" aria-hidden="true">
      {SPOTS.flatMap((y) => SPOTS.map((x) => <circle key={`${x} ${y}`} cx={x} cy={y} r={x === 16 && y === 16 ? 5 : 3} fill={x === 16 && y === 16 ? "#ffb42e" : "#8b8b96"} />))}
    </svg>
  );
}

function Tally({ of, warn }: { of: number; warn: boolean }) {
  return <small data-warn={warn || undefined}>{of}</small>;
}

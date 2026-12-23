// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

"use client";

import {
  Add01Icon, Alert02Icon, ArrowDown01Icon, CheckmarkBadge01Icon, CloudIcon, ComputerIcon, Download04Icon, FilePasteIcon,
  FolderOpenIcon, GithubIcon, GridViewIcon, Key01Icon, Search01Icon, StarIcon, Tick02Icon,
} from "@hugeicons/core-free-icons";
import { useEffect, useRef, useState } from "react";
import { nameOf } from "../lib/agents";
import { CATALOGUE, type Item, type Kind, TOTALS, factsOf, isSerious } from "../lib/catalogue";
import css from "./AppDemo.module.css";
import { Glyph, Mono } from "./DemoGlyph";
import { Icon } from "./Icon";

export const HERE = ["claude-code", "codex", "github-copilot", "cursor", "opencode"];
const online = (item: Item) => item.runs?.startsWith("https:") ?? false;

type Limit = { label: string; title: string; fits: (item: Item, has: boolean) => boolean };
type Page = { what: string; ask: string; order: string; tools: [name: string, icon: typeof Add01Icon][]; limits: Limit[] };
const FRESH: Limit = { label: "Not installed", title: "Leaves out what you have already", fits: (_, has) => !has };
const PAGES: Record<Kind, Page> = {
  skills: {
    what: "skills",
    ask: "Search, or owner/repository",
    order: "Most installed",
    tools: [["Sources", GithubIcon], ["From a folder", FolderOpenIcon], ["New skill", Add01Icon]],
    limits: [
      { label: "Official", title: "Published by the maker of the product", fits: (item) => !!item.official },
      { label: "No serious danger signs", title: "By the safety check", fits: (item) => !factsOf("skills", item.name).signs.some(isSerious) },
      FRESH,
    ],
  },
  servers: {
    what: "MCP servers",
    ask: "What should your agents be able to use?",
    order: "Most stars",
    tools: [["From instructions", FilePasteIcon]],
    limits: [
      { label: "Verified", title: "GitHub has checked who the publisher is", fits: (item) => !!item.official },
      { label: "No key needed", title: "Works without an account or a key", fits: (item) => !item.key },
      { label: "Online", title: "Runs at its publisher, so no program starts on this computer", fits: online },
    ],
  },
  plugins: { what: "plugins", ask: "What should your agent be able to do?", order: "Most popular", tools: [], limits: [FRESH] },
};
/** Whose plugins there are in the app. */
const PLUGINS: [id: string, count: number][] = [["claude-code", 326], ["codex", 66], ["github-copilot", 285]];
const ORDERS = { first: "", name: "Name, A to Z", publisher: "Publisher" };

interface Props {
  kind: Kind;
  has: (item: Item) => boolean;
  agents: string[];
  setAgents: (agents: string[]) => void;
  busy: boolean;
  look: (item: Item) => void;
  /** Says that something is only in the app. */
  elsewhere: (what: string) => void;
}

/** One of the three Discover pages, with what was at the top of its list. */
export function DemoPage({ kind, has, agents, setAgents, busy, look, elsewhere }: Props) {
  const { what, ask, order: first, tools, limits } = PAGES[kind];
  const [words, setWords] = useState("");
  const [topic, setTopic] = useState<string>();
  const [chosen, setChosen] = useState<string[]>([]);
  const [order, setOrder] = useState<keyof typeof ORDERS>("first");
  const [agent, setAgent] = useState<string | undefined>("claude-code");

  const all = CATALOGUE[kind];
  const wanted = words.trim().toLowerCase();
  const others = kind === "plugins" && agent && agent !== "claude-code" ? agent : undefined;
  const fitting = all.filter(
    (item) =>
      !others &&
      `${item.name} ${item.by} ${item.about}`.toLowerCase().includes(wanted) &&
      limits.every(({ label, fits }) => !chosen.includes(label) || fits(item, has(item))),
  );
  const items = fitting.filter((item) => !topic || item.topic === topic);
  if (order === "name") items.sort((a, b) => a.name.localeCompare(b.name));
  if (order === "publisher") items.sort((a, b) => a.by.localeCompare(b.by));
  const total = kind === "plugins" ? (PLUGINS.find(([id]) => id === agent)?.[1] ?? 677) : TOTALS[kind];
  const narrowed = !others && items.length < all.length;
  const reset = () => {
    setWords("");
    setTopic(undefined);
    setChosen([]);
    setAgent("claude-code");
  };

  return (
    <div className={css.page}>
      <div className={css.pageHead}>
        <div>
          <p className={css.title}>Discover {what}</p>
          <p className={css.soft}>{narrowed ? `${items.length} of the ${all.length} in this demo` : `${total.toLocaleString("en-US")} ${what}`}</p>
        </div>
        <div className={css.tools}>
          <label className={css.field}>
            <Icon icon={Search01Icon} size={15} />
            <span className="hidden">Search {what}</span>
            <input type="search" placeholder={ask} value={words} onChange={(event) => setWords(event.target.value)} />
          </label>
          {tools.map(([name, icon]) => (
            <button key={name} type="button" onClick={() => elsewhere(name)}><Icon icon={icon} size={15} />{name}</button>
          ))}
        </div>
      </div>
      <div className={css.narrow}>
        <Topics items={fitting} chosen={topic} choose={setTopic} />
        {kind === "plugins" && (
          <div className={css.agentPick} role="group" aria-label="Agent">
            <button type="button" aria-pressed={!agent} onClick={() => setAgent(undefined)}>All agents <small>677</small></button>
            {PLUGINS.map(([id, count]) => (
              <button key={id} type="button" aria-pressed={agent === id} onClick={() => setAgent(id)}><Mono id={id} size={15} />{nameOf(id)} <small>{count}</small></button>
            ))}
          </div>
        )}
        {limits.map(({ label, title }) => (
          <label key={label} className={css.pick} title={title}>
            <input type="checkbox" checked={chosen.includes(label)} onChange={() => setChosen(chosen.includes(label) ? chosen.filter((one) => one !== label) : [...chosen, label])} />
            {label}
          </label>
        ))}
        {kind === "skills" && (
          <fieldset className={css.installFor}>
            <legend>Install for</legend>
            {HERE.map((id) => {
              const on = agents.includes(id);
              return (
                <button key={id} type="button" aria-label={nameOf(id)} title={`${nameOf(id)}: ${on ? "yes" : "no"}`} aria-pressed={on} onClick={() => setAgents(HERE.filter((one) => (one === id ? !on : agents.includes(one))))}>
                  <Mono id={id} />
                </button>
              );
            })}
          </fieldset>
        )}
        <label className={css.sort}>
          <span>Sort by</span>
          <select value={order} onChange={(event) => setOrder(event.target.value as keyof typeof ORDERS)}>
            {Object.entries({ ...ORDERS, first }).map(([id, label]) => <option key={id} value={id}>{label}</option>)}
          </select>
        </label>
      </div>
      <ul className={css.cards}>
        {items.map((item) => <Card key={item.name} item={item} kind={kind} has={has(item)} off={busy || (kind === "skills" && agents.length === 0)} look={() => look(item)} />)}
      </ul>
      {items.length === 0 ? (
        <div className={css.nothing}>
          <p>{others ? `This demo has plugins for Claude Code only. The app lists ${total} for ${nameOf(others)}.` : `Nothing in this demo matches. The app looks through all ${total.toLocaleString("en-US")}.`}</p>
          <button type="button" onClick={reset}>Show all</button>
        </div>
      ) : (
        <p className={css.footnote}>These are {all.length} from near the top of the list. The app has all {total.toLocaleString("en-US")}.</p>
      )}
    </div>
  );
}

function Card({ item, kind, has, off, look }: { item: Item; kind: Kind; has: boolean; off: boolean; look: () => void }) {
  const { name, by, about, count, official, key } = item;
  const server = kind === "servers";
  const done = has && !server;
  const serious = kind === "skills" && factsOf(kind, name).signs.some(isSerious);
  return (
    <li>
      <Glyph item={item} />
      <div className={css.cardName}>
        <p><b title={name}>{name}</b>{official && <span role="img" aria-label={server ? "Verified" : "Official"}><Icon icon={CheckmarkBadge01Icon} size={15} /></span>}</p>
        <small title={by}>{by}</small>
      </div>
      <p className={css.about}>{about}</p>
      <div className={css.foot}>
        {kind === "plugins" && <span><Mono id="claude-code" size={14} />Claude Code</span>}
        <span><Icon icon={server ? StarIcon : Download04Icon} size={server ? 13 : 14} />{count}</span>
        {server && <span><Icon icon={online(item) ? CloudIcon : ComputerIcon} size={14} />{online(item) ? "Online" : "Local"}</span>}
        {key && !has && <span><Icon icon={Key01Icon} size={13} />Key</span>}
        {serious && <span className={css.bad}><Icon icon={Alert02Icon} size={12} />Danger signs</span>}
        {server && has && <span className={css.tag}><Icon icon={Tick02Icon} size={12} />Name in use</span>}
        <button type="button" data-tour={name} data-done={done || undefined} disabled={off || done} aria-label={done ? `${name} is installed` : `${server ? "Add" : "Install"} ${name}`} onClick={look}>
          {done && <Icon icon={Tick02Icon} size={15} />}
          {done ? "Installed" : server ? "Add" : "Install"}
        </button>
      </div>
    </li>
  );
}

/** What the things are about, as a list that drops down. */
function Topics({ items, chosen, choose }: { items: Item[]; chosen?: string; choose: (topic?: string) => void }) {
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return;
    const leave = (event: PointerEvent) => !box.current?.contains(event.target as Node) && setOpen(false);
    document.addEventListener("pointerdown", leave);
    return () => document.removeEventListener("pointerdown", leave);
  }, [open]);
  const topics = [...new Set(items.map((item) => item.topic))].sort();
  const row = (label: string, count: number, topic?: string) => (
    <button key={label} type="button" aria-pressed={chosen === topic} onClick={() => { choose(topic); setOpen(false); }}>
      {label}<small>{count}</small>
    </button>
  );
  return (
    <div ref={box} className={css.topics} onKeyDown={(event) => event.key === "Escape" && setOpen(false)}>
      <button type="button" aria-expanded={open} aria-label={`Topic: ${chosen ?? "All topics"}`} onClick={() => setOpen(!open)}>
        <Icon icon={GridViewIcon} size={15} />{chosen ?? "All topics"}<Icon icon={ArrowDown01Icon} size={14} />
      </button>
      {open && (
        <div className={css.menu}>
          {row("All topics", items.length)}
          {topics.map((topic) => row(topic, items.filter((item) => item.topic === topic).length, topic))}
        </div>
      )}
    </div>
  );
}

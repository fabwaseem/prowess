// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import {
  Add01Icon,
  Cancel01Icon,
  Delete02Icon,
  GridViewIcon,
  Menu01Icon,
  PauseIcon,
  PlayIcon,
  Refresh01Icon,
  Search01Icon,
} from "@hugeicons/core-free-icons";
import { type KeyboardEvent, type MouseEvent, useCallback, useRef, useState } from "react";
import { type Ask, count, takesSkills } from "../api";
import type { Condition, Overview, Scanned, SkillRow, Update } from "../bindings";
import { Empty } from "../parts/Empty";
import { Icon } from "../parts/Icon";
import { SkillGrid } from "../parts/SkillGrid";
import { SkillFilters } from "../parts/SkillFilters";
import { ORDERS, type Order, SkillList } from "../parts/SkillList";
import { type Filter, filterName, type Test } from "../place";

const VIEW = "skills-view";

export type Pick = (name: string, event: { ctrlKey: boolean; metaKey: boolean; shiftKey: boolean }) => void;
export type OpenMenu = (event: MouseEvent, skill: SkillRow) => void;

interface Props {
  overview: Overview;
  filter: Filter;
  setFilter: (filter: Filter) => void;
  test: Test;
  scan?: ReadonlyMap<string, Scanned>;
  updates?: ReadonlyMap<string, Update>;
  /** Skills that work with an MCP server. */
  withServer: ReadonlySet<string>;
  selected?: string;
  busy: boolean;
  ask: Ask;
  show: (skill: string) => void;
  menu: OpenMenu;
  checkUpdates: () => void;
  discover: () => void;
}

export function Skills({ overview, filter, setFilter, test, scan, updates, withServer, selected, busy, ask, show, menu, checkUpdates, discover }: Props) {
  const [words, setWords] = useState("");
  const [order, setOrder] = useState<Order>({ by: "name", down: false });
  const [grid, setGrid] = useState(() => localStorage.getItem(VIEW) === "grid");
  const [chosen, setChosen] = useState<ReadonlySet<string>>(new Set());
  const last = useRef<string>(undefined);

  const { skills } = overview;
  const text = words.trim().toLowerCase();
  const { compare } = ORDERS[order.by];
  const shown = skills
    .filter((skill) => test(skill, filter))
    .filter((skill) =>
      `${skill.name} ${skill.source ?? ""} ${scan?.get(skill.name)?.description ?? ""}`.toLowerCase().includes(text),
    )
    .sort((a, b) => (order.down ? compare(b, a) : compare(a, b)));

  const toggle = useCallback((name: string) => {
    last.current = name;
    setChosen((before) => {
      const after = new Set(before);
      if (!after.delete(name)) after.add(name);
      return after;
    });
  }, []);

  if (skills.length === 0) {
    return (
      <Empty title="No skills here yet">
        <p>Find some in a repository or on a website, then choose which agents get them.</p>
        <button className="primary" onClick={discover}>
          Find skills
        </button>
      </Empty>
    );
  }

  // As in a file manager: Ctrl adds one, Shift everything up to it.
  const pick: Pick = (name, { ctrlKey, metaKey, shiftKey }) => {
    if (ctrlKey || metaKey) return toggle(name);
    const from = shown.findIndex((skill) => skill.name === (last.current ?? selected));
    const to = shown.findIndex((skill) => skill.name === name);
    if (shiftKey && from >= 0) {
      const range = shown.slice(Math.min(from, to), Math.max(from, to) + 1).map((skill) => skill.name);
      return setChosen((before) => new Set([...before, ...range]));
    }
    last.current = name;
    show(name);
  };

  const found = overview.agents.filter((agent) => agent.found && takesSkills(agent));
  // A skill that has gone since it was ticked must not be acted on.
  const picked = skills.filter((skill) => chosen.has(skill.name));
  const named = (fits: (condition: Condition) => boolean) =>
    picked.filter((skill) => fits(skill.condition)).map((skill) => skill.name);
  const off = named((condition) => condition === "disabled");
  const names = named((condition) => condition !== "unmanaged");
  const on = names.filter((name) => !off.includes(name));
  const ready = skills.filter((skill) => test(skill, "updates")).map((skill) => skill.name);
  const allChosen = shown.length > 0 && shown.every((skill) => chosen.has(skill.name));
  const chooseAll = () => setChosen(new Set(allChosen ? [] : shown.map((skill) => skill.name)));

  const press = (event: KeyboardEvent) => {
    const at = shown.findIndex((skill) => skill.name === selected);
    const now = shown[at];
    if (event.key.toLowerCase() === "a" && (event.ctrlKey || event.metaKey)) chooseAll();
    else if (event.key === "Delete") {
      const gone = picked.length > 0 ? picked.map((skill) => skill.name) : now ? [now.name] : [];
      if (gone.length > 0 && !busy) ask({ kind: "remove", names: gone });
    } else if (event.key === " " && now && event.target === event.currentTarget) toggle(now.name);
    else return;
    event.preventDefault();
  };
  const see = (asGrid: boolean) => {
    setGrid(asGrid);
    localStorage.setItem(VIEW, asGrid ? "grid" : "list");
  };
  const view = { skills: shown, scan, updates, withServer, agents: found, selected, chosen, busy, ask, show, pick, toggle, menu, press };

  return (
    <div className="page library">
      <div className="page-head">
        <div>
          <h1>{filter === "all" ? "Skills" : filterName(filter, overview.agents)}</h1>
          <p className="soft">{shown.length === skills.length ? count(shown.length, "skill") : `${shown.length.toLocaleString()} of ${count(skills.length, "skill")}`}</p>
        </div>
        <div className="tools">
          <label className="field">
            <Icon of={Search01Icon} size={15} />
            <input
              id="filter"
              type="search"
              aria-label="Search your skills"
              placeholder="Search"
              value={words}
              onChange={(event) => setWords(event.target.value)}
            />
          </label>
          <div className="segments" role="group" aria-label="View">
            <button aria-label="As a list" title="As a list" aria-pressed={!grid} onClick={() => see(false)}>
              <Icon of={Menu01Icon} size={16} />
            </button>
            <button aria-label="As icons" title="As icons" aria-pressed={grid} onClick={() => see(true)}>
              <Icon of={GridViewIcon} size={16} />
            </button>
          </div>
          {ready.length > 0 ? (
            <button className="primary" disabled={busy} onClick={() => ask({ kind: "update", names: ready })}>
              Update {count(ready.length, "skill")}
            </button>
          ) : (
            <button disabled={busy} title="Check for updates" aria-label="Check for updates" onClick={checkUpdates}>
              <Icon of={Refresh01Icon} size={15} />
              Updates
            </button>
          )}
          <button className={ready.length > 0 ? undefined : "primary"} onClick={discover}>
            <Icon of={Add01Icon} size={16} />
            Find skills
          </button>
        </div>
      </div>

      <SkillFilters overview={overview} filter={filter} test={test} choose={setFilter} />
      {grid ? (
        <SkillGrid {...view} />
      ) : (
        <SkillList {...view} order={order} setOrder={setOrder} allChosen={allChosen} chooseAll={chooseAll} />
      )}
      {shown.length === 0 && <p className="nothing">No skill matches. Try other words, or another filter.</p>}

      {picked.length > 0 && (
        <div className="bulk" role="group" aria-label={`For ${count(picked.length, "chosen skill")}`}>
          <b>{picked.length} chosen</b>
          {on.length > 0 && (
            <>
              <button disabled={busy} onClick={() => ask({ kind: "update", names: on })}>
                <Icon of={Refresh01Icon} size={16} />
                Update
              </button>
              <button disabled={busy} onClick={() => ask({ kind: "disable", names: on })}>
                <Icon of={PauseIcon} size={16} />
                Disable
              </button>
            </>
          )}
          {off.length > 0 && (
            <button disabled={busy} onClick={() => ask({ kind: "enable", names: off })}>
              <Icon of={PlayIcon} size={16} />
              Enable
            </button>
          )}
          <button className="danger" disabled={busy} onClick={() => ask({ kind: "remove", names: picked.map((skill) => skill.name) })}>
            <Icon of={Delete02Icon} size={16} />
            Remove
          </button>
          <button className="square" aria-label="Choose none" onClick={() => setChosen(new Set())}>
            <Icon of={Cancel01Icon} size={15} />
          </button>
        </div>
      )}
    </div>
  );
}

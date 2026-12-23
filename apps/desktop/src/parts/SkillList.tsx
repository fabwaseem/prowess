// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Alert02Icon, ArrowDown01Icon, ArrowUp01Icon, Plug01Icon } from "@hugeicons/core-free-icons";
import { type KeyboardEvent, memo, type MouseEvent, useEffect } from "react";
import { type Ask, count, isSerious, plainSource } from "../api";
import type { AgentRow, Condition, Scanned, SkillRow, Update } from "../bindings";
import type { OpenMenu } from "../pages/Skills";
import type { Pick } from "../useChoice";
import { couldUse } from "../skillMenu";
import { useWindow } from "../useWindow";
import { Glyph } from "./Glyph";
import { AgentIcon, Icon } from "./Icon";
import { Marks } from "./Labels";

const ROW = 46;
const HEAD = 32;

const byName = (a: SkillRow, b: SkillRow) => a.name.localeCompare(b.name);
export const ORDERS = {
  name: { label: "Name", compare: byName },
  // Those without a known source go last.
  source: { label: "Source", compare: (a: SkillRow, b: SkillRow) => (a.source ?? "~").localeCompare(b.source ?? "~") || byName(a, b) },
};
export interface Order {
  by: keyof typeof ORDERS;
  down: boolean;
}

export interface ViewProps {
  skills: SkillRow[];
  scan?: ReadonlyMap<string, Scanned>;
  updates?: ReadonlyMap<string, Update>;
  /** Skills that work with an MCP server. */
  withServer: ReadonlySet<string>;
  agents: AgentRow[];
  selected?: string;
  chosen: ReadonlySet<string>;
  busy: boolean;
  ask: Ask;
  show: (skill: string) => void;
  pick: Pick;
  toggle: (skill: string) => void;
  menu: OpenMenu;
  press: (event: KeyboardEvent) => void;
}

interface Props extends ViewProps {
  order: Order;
  setOrder: (order: Order) => void;
  allChosen: boolean;
  chooseAll: () => void;
}

export function SkillList({ skills, scan, updates, withServer, agents, selected, chosen, busy, ask, show, order, setOrder, allChosen, chooseAll, press, ...on }: Props) {
  const list = useWindow<HTMLDivElement>(skills.length, ROW, HEAD);
  const at = skills.findIndex((skill) => skill.name === selected);
  const { reveal, box } = list;
  useEffect(() => {
    if (at >= 0) reveal(at);
  }, [at, reveal]);

  const keys = (event: KeyboardEvent) => {
    const page = Math.floor((box.current?.clientHeight ?? 0) / ROW) - 2;
    const to = { ArrowDown: at + 1, ArrowUp: at - 1, PageDown: at + page, PageUp: at - page, Home: 0, End: skills.length - 1 }[event.key];
    if (to === undefined) return press(event);
    event.preventDefault();
    const next = skills[Math.min(skills.length - 1, Math.max(0, to))];
    if (next) show(next.name);
    // The row that had the focus may be gone after scrolling.
    box.current?.focus({ preventScroll: true });
  };

  return (
    <div className="reach" ref={box} tabIndex={0} aria-label="Skills" data-choosing={chosen.size > 0 || undefined} onScroll={list.follow} onKeyDown={keys}>
      <div
        className="reach-table"
        role="table"
        aria-label="Which agent can use which skill"
        aria-rowcount={skills.length + 1}
        style={{ "--agents": agents.length } as React.CSSProperties}
      >
        <div className="reach-head" role="row" aria-rowindex={1}>
          <span role="columnheader">
            <input type="checkbox" aria-label="Choose all that are shown" checked={allChosen} onChange={chooseAll} />
          </span>
          {(Object.keys(ORDERS) as (keyof typeof ORDERS)[]).map((by) => {
            const here = order.by === by;
            return (
              <span key={by} role="columnheader" className={`by-${by}`} aria-sort={here ? (order.down ? "descending" : "ascending") : undefined}>
                <button onClick={() => setOrder({ by, down: here && !order.down })}>
                  {ORDERS[by].label}
                  {here && <Icon of={order.down ? ArrowDown01Icon : ArrowUp01Icon} size={13} />}
                </button>
              </span>
            );
          })}
          {agents.map((agent) => (
            <span role="columnheader" className="by-agent" key={agent.id} title={agent.name}>
              <AgentIcon id={agent.id} size={16} />
              <span className="unseen">{agent.name}</span>
            </span>
          ))}
        </div>
        <div role="rowgroup" style={{ height: skills.length * ROW, position: "relative" }}>
          {skills.slice(list.from, list.to).map((skill, index) => (
            <Row
              key={skill.name}
              skill={skill}
              at={list.from + index}
              agents={agents}
              scanned={scan?.get(skill.name)}
              update={updates?.get(skill.name)}
              connected={withServer.has(skill.name)}
              busy={busy}
              ask={ask}
              chosen={chosen.has(skill.name)}
              selected={selected === skill.name}
              {...on}
            />
          ))}
        </div>
      </div>
    </div>
  );
}

const CONDITIONS: Partial<Record<Condition, string>> = {
  edited: "Edited",
  missing: "Files missing",
  disabled: "Disabled",
};

/** What to say about a skill in few words. */
function Notes({ skill, scanned, update, connected }: { skill: SkillRow; scanned?: Scanned; update?: Update; connected: boolean }) {
  const { condition, neededBy, doubled } = skill;
  const serious = scanned?.findings.filter(isSerious).length ?? 0;
  const word = CONDITIONS[condition];
  return (
    <>
      {word && <span className={condition === "disabled" ? "tag" : "tag bad"}>{word}</span>}
      {update?.ready && <span className="tag new">{update.message}</span>}
      {doubled && (
        <span className="tag" title="Another tool has put a skill with this name in another folder">
          Two copies
        </span>
      )}
      {connected && (
        <span className="tag" title="Works with an MCP server">
          <Icon of={Plug01Icon} size={12} />
          MCP
        </span>
      )}
      {neededBy.length > 0 && <span className="tag">Needed by {neededBy.join(", ")}</span>}
      {serious > 0 && (
        <span className="tag bad" title={count(serious, "serious danger sign")}>
          <Icon of={Alert02Icon} size={12} />
          {serious}
        </span>
      )}
    </>
  );
}

interface RowProps extends globalThis.Pick<ViewProps, "agents" | "busy" | "ask" | "pick" | "toggle" | "menu"> {
  skill: SkillRow;
  at: number;
  scanned?: Scanned;
  update?: Update;
  connected: boolean;
  chosen: boolean;
  selected: boolean;
}

const Row = memo(function Row({ skill, at, agents, scanned, update, connected, chosen, selected, busy, ask, pick, toggle, menu }: RowProps) {
  const { name, condition, source, version } = skill;
  const open = new Set(couldUse(skill, agents).map((agent) => agent.id));
  const still = (event: MouseEvent) => event.stopPropagation();
  return (
    <div
      className="reach-row"
      role="row"
      aria-rowindex={at + 2}
      data-condition={condition}
      data-selected={selected || undefined}
      data-chosen={chosen || undefined}
      style={{ top: at * ROW, height: ROW }}
      onClick={(event) => pick(name, event)}
      onContextMenu={(event) => menu(event, skill)}
    >
      <span role="cell" className="choose">
        <input type="checkbox" aria-label={`Choose ${name}`} checked={chosen} onClick={still} onChange={() => toggle(name)} />
      </span>
      <div role="rowheader" className="skill">
        <Glyph name={name} size={28} />
        <div>
          <p className="skill-line">
            <button className="name" title={name} aria-expanded={selected}>
              {name}
            </button>
            {version && <span className="version">{version}</span>}
            <Marks thing={{ kind: "skill", name, agent: null }} />
            <Notes skill={skill} scanned={scanned} update={update} connected={connected} />
          </p>
          <small>{scanned?.description || (source ? plainSource(source) : "From another tool")}</small>
        </div>
      </div>
      <span role="cell" className="by-source" title={source ?? undefined}>
        {source ? plainSource(source) : "Other tool"}
      </span>
      {agents.map((agent) => {
        if (open.has(agent.id)) {
          return (
            <span role="cell" key={agent.id} className="spot">
              <button
                disabled={busy}
                aria-label={`Give ${name} to ${agent.name}`}
                title={`Give it to ${agent.name}`}
                onClick={(event) => {
                  still(event);
                  ask({ kind: "extend", names: [name], agents: [agent.id] });
                }}
              />
            </span>
          );
        }
        const sees = skill.visibleTo.includes(agent.id);
        const words = sees ? `${agent.name} can use it` : `${agent.name} cannot see it`;
        return (
          <span role="cell" key={agent.id} className={sees ? "spot lit" : "spot"} title={words}>
            <i role="img" aria-label={words} />
          </span>
        );
      })}
    </div>
  );
});

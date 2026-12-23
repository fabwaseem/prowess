// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Alert02Icon } from "@hugeicons/core-free-icons";
import type { KeyboardEvent } from "react";
import { count, isSerious } from "../api";
import type { FindingView, PluginParts, PluginRow } from "../bindings";
import { type AskPlugin as Ask, keyOf } from "../usePluginPlan";
import { Glyph } from "./Glyph";
import { AgentIcon, Icon } from "./Icon";
import { Marks } from "./Labels";
import type { Choice } from "./ServerList";

interface Props {
  plugins: PluginRow[];
  agents: { id: string; name: string }[];
  signs?: ReadonlyMap<string, FindingView[]>;
  selected?: string;
  busy: boolean;
  ask: Ask;
  show: (plugin: string) => void;
  choice: Choice;
}

/** `3 skills, 1 hook` */
function summary(parts: PluginParts) {
  const all: [unknown[], string][] = [
    [parts.skills, "skill"],
    [parts.commands, "command"],
    [parts.subagents, "subagent"],
    [parts.hooks, "hook"],
    [parts.servers, "MCP server"],
    [parts.connectors, "connector"],
    [parts.languages, "language server"],
    [parts.programs, "program"],
  ];
  return all.filter(([names]) => names.length > 0).map(([names, what]) => count(names.length, what)).join(", ");
}

/** Whose choice it is, where that is not the user's own. */
export const ORIGIN: Record<string, string> = { account: "Your account", agent: "Comes with it", hand: "By hand" };

export function PluginList({ plugins, agents, signs, selected, busy, ask, show, choice }: Props) {
  // In the order in which they are on the screen.
  const listed = agents.flatMap(({ id }) => plugins.filter((plugin) => plugin.agent === id));
  const keys = (event: KeyboardEvent) => {
    const at = listed.findIndex((plugin) => keyOf(plugin) === selected);
    const to = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: listed.length - 1 }[event.key];
    if (to === undefined || listed.length === 0) return;
    event.preventDefault();
    const next = keyOf(listed[Math.min(listed.length - 1, Math.max(0, to))]!);
    show(next);
    document.getElementById(`plugin ${next}`)?.scrollIntoView({ block: "nearest" });
  };
  return (
    <div className="plugins" tabIndex={0} role="group" aria-label="Plugins" data-choosing={choice.chosen.size > 0 || undefined} onKeyDown={keys}>
      {agents.map(({ id, name }) => {
        const mine = plugins.filter((plugin) => plugin.agent === id);
        if (mine.length === 0) return null;
        return (
          <section key={id} aria-label={name}>
            <h2>
              <AgentIcon id={id} size={16} />
              {name}
            </h2>
            <ul>
              {mine.map((plugin) => (
                <Row
                  key={keyOf(plugin) + plugin.reach}
                  plugin={plugin}
                  serious={signs?.get(keyOf(plugin))?.filter(isSerious).length ?? 0}
                  here={keyOf(plugin) === selected}
                  {...{ busy, ask, choice }}
                />
              ))}
            </ul>
          </section>
        );
      })}
    </div>
  );
}

interface RowProps extends Pick<Props, "busy" | "ask" | "choice"> {
  plugin: PluginRow;
  serious: number;
  here: boolean;
}

function Row({ plugin, serious, here, busy, ask, choice }: RowProps) {
  const { id, name, enabled } = plugin;
  const origin = ORIGIN[plugin.keeper];
  const key = keyOf(plugin);
  return (
    <li id={`plugin ${keyOf(plugin)}`} data-selected={here || undefined} data-chosen={choice.chosen.has(key) || undefined} data-off={!enabled || undefined} onClick={(event) => choice.pick(key, event)}>
      <span className="choose">
        <input type="checkbox" aria-label={`Choose ${name}`} checked={choice.chosen.has(key)} onClick={(event) => event.stopPropagation()} onChange={() => choice.toggle(key)} />
      </span>
      <Glyph name={name} size={34} />
      <div>
        <p className="skill-line">
          <button className="name" title={id} aria-expanded={here}>
            {name}
          </button>
          <Marks thing={{ kind: "plugin", name: id, agent: plugin.agent }} />
          {origin && <span className="tag">{origin}</span>}
          {plugin.reach !== "user" && <span className="tag">This project</span>}
          {serious > 0 && (
            <span className="tag bad" title={count(serious, "serious danger sign")}>
              <Icon of={Alert02Icon} size={12} />
              {serious}
            </span>
          )}
        </p>
        <small title={plugin.description ?? undefined}>{plugin.description ?? id}</small>
      </div>
      <small className="inside">{summary(plugin.parts)}</small>
      <PluginSwitch {...{ plugin, busy, ask }} />
    </li>
  );
}

/** Turns a plugin on and off, or shows why it cannot. */
export function PluginSwitch({ plugin, busy, ask }: { plugin: PluginRow; busy: boolean; ask: Ask }) {
  const { agent, id, name, enabled, canSwitch } = plugin;
  const why = canSwitch
    ? enabled ? "Turn it off without removing it" : "Turn it on"
    : plugin.keeper === "account" ? "It is turned on and off in your account" : "It is changed in the agent's own settings";
  return (
    <label className="switch" title={why} onClick={(event) => event.stopPropagation()}>
      <input
        type="checkbox"
        role="switch"
        aria-label={name}
        disabled={busy || !canSwitch}
        checked={enabled}
        onChange={() => ask({ kind: enabled ? "disable" : "enable", agent, id })}
      />
    </label>
  );
}

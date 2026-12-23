// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Cancel01Icon, CheckmarkCircle02Icon, Delete02Icon, FolderOpenIcon, LinkSquare02Icon, Refresh01Icon } from "@hugeicons/core-free-icons";
import { api, bySeverity, type Mark, type Run } from "../api";
import type { FindingView, PluginRow } from "../bindings";
import type { AskPlugin as Ask } from "../usePluginPlan";
import { Opinion } from "./Opinion";
import { Findings } from "./Findings";
import { Glyph } from "./Glyph";
import { Icon } from "./Icon";
import { OwnWords, StarButton } from "./Labels";
import { PluginInside } from "./PluginInside";
import { PluginSwitch } from "./PluginList";

/** Agents whose online account has a page for connectors. */
export const HAS_CONNECTORS: ReadonlySet<string> = new Set(["claude-code", "codex"]);

/** Why it is not changed here. */
const KEPT: Record<string, string> = {
  account: "It belongs to your online account and follows you to every computer. Add, change and remove it there.",
  agent: "It comes with the agent, so it cannot be removed.",
  hand: "It is set up by hand in the agent's settings. Prowess shows it, and leaves it as it is.",
};

interface Props {
  plugin: PluginRow;
  agent: string;
  /** Unknown until it was checked. */
  findings?: FindingView[];
  busy: boolean;
  run: Run;
  ask: Ask;
  mark: Mark;
  close: () => void;
}

export function PluginPanel({ plugin, agent, findings, busy, run, ask, mark, close }: Props) {
  const { id, name, version, market, keeper, parts } = plugin;
  const one = { agent: plugin.agent, id };
  const openConnectors = () => void run("Opening the page", () => api.openConnectors(plugin.agent));
  const connectors = HAS_CONNECTORS.has(plugin.agent);
  return (
    <aside className="panel" aria-label={`About ${name}`}>
      <div className="panel-head">
        <Glyph name={name} size={44} />
        <div>
          <h2>{name}</h2>
          <p className="soft">
            {agent}
            {version && `, version ${version}`}
          </p>
        </div>
        <div className="panel-tools">
          <StarButton thing={{ kind: "plugin", name: id, agent: plugin.agent }} />
          <button className="ghost square" aria-label="Close details" title="Close (Esc)" onClick={close}>
            <Icon of={Cancel01Icon} size={16} />
          </button>
        </div>
      </div>
      {plugin.description && <p className="plugin-about">{plugin.description}</p>}
      <div className="plugin-state">
        <span>{plugin.enabled ? "Turned on" : "Turned off"}</span>
        <PluginSwitch {...{ plugin, busy, ask }} />
      </div>
      {KEPT[keeper] && <p className="hint">{KEPT[keeper]}</p>}
      <div className="panel-actions">
        {plugin.canRemove && (
          <button disabled={busy} onClick={() => ask({ kind: "update", ...one })}>
            <Icon of={Refresh01Icon} size={16} />
            Update
          </button>
        )}
        {plugin.folder && (
          <button disabled={busy} title={plugin.folder} onClick={() => void run("Opening the folder", () => api.revealPlugin(plugin.agent, id))}>
            <Icon of={FolderOpenIcon} size={16} />
            Show files
          </button>
        )}
        {keeper === "account" && connectors && (
          <button disabled={busy} onClick={openConnectors}>
            <Icon of={LinkSquare02Icon} size={16} />
            Open your account
          </button>
        )}
        {plugin.canRemove && (
          <button className="danger" disabled={busy} onClick={() => ask({ kind: "remove", ...one })}>
            <Icon of={Delete02Icon} size={16} />
            Remove
          </button>
        )}
      </div>
      <OwnWords thing={{ kind: "plugin", name: id, agent: plugin.agent }} />
      {market && keeper !== "account" && <p className="soft">From the marketplace {market}</p>}
      <PluginInside parts={parts} openConnectors={connectors ? openConnectors : undefined} />
      <h3 className="panel-title">Safety</h3>
      {!findings ? (
        <p className="soft">Checking every file…</p>
      ) : findings.length > 0 ? (
        <Findings of={[...findings].sort(bySeverity)} label={`Findings in ${name}`} mark={mark} />
      ) : (
        <p className="clear">
          <Icon of={CheckmarkCircle02Icon} size={16} />
          No known danger signs. That does not prove it is safe.
        </p>
      )}
      <Opinion kind="plugin" name={id} agent={plugin.agent} />
    </aside>
  );
}

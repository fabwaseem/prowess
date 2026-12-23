// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Add01Icon, Cancel01Icon, CheckmarkCircle02Icon, Delete02Icon } from "@hugeicons/core-free-icons";
import type { AgentRow, FindingView, Relation, ServerAgent, ServerHolder, ServerRow } from "../bindings";
import { bySeverity, type Mark, type Run } from "../api";
import type { AskServer as Ask } from "../useServerPlan";
import type { Trials } from "../useTrials";
import { Opinion } from "./Opinion";
import { Findings } from "./Findings";
import { Glyph } from "./Glyph";
import { AgentIcon, Icon } from "./Icon";
import { OwnWords, StarButton } from "./Labels";
import { ServerKeys } from "./ServerKeys";
import { ServerTrial } from "./ServerTrial";
import { ServerWhat } from "./ServerWhat";
import { WorksWith } from "./WorksWith";

interface Props {
  server: ServerRow;
  agents: AgentRow[];
  takers: ServerAgent[];
  busy: boolean;
  ask: Ask;
  trials: Trials;
  relations: Relation[];
  showSkill: (name: string) => void;
  mark: Mark;
  close: () => void;
  run: Run;
  changed: () => Promise<void>;
}

/** Copies that run the same thing, so that it is said only once. */
function alike(copies: ServerHolder[]) {
  const groups = new Map<string, ServerHolder[]>();
  for (const copy of copies) {
    const key = JSON.stringify([copy.what, copy.values]);
    groups.set(key, [...(groups.get(key) ?? []), copy]);
  }
  return [...groups.values()];
}

const unique = (findings: FindingView[]) =>
  [...new Map(findings.map((finding) => [finding.id ?? finding.title + finding.advice, finding])).values()].sort(bySeverity);

export function ServerPanel({ server, agents, takers, busy, ask, trials, relations, mark, showSkill, close, run, changed }: Props) {
  const { name, copies } = server;
  const nameOf = (id: string) => agents.find((agent) => agent.id === id)?.name ?? id;
  const source = copies.find((copy) => copy.understood);
  const without = agents.filter(
    ({ id }) => takers.some((taker) => taker.id === id) && !copies.some((copy) => copy.agent === id),
  );
  const give = (ids: string[]) => source && ask({ kind: "share", name, from: source.agent, agents: ids });
  const findings = unique(copies.flatMap((copy) => copy.findings));
  const groups = alike(copies);
  return (
    <aside className="panel" aria-label={`About ${name}`}>
      <div className="panel-head">
        <Glyph name={name} size={44} />
        <div>
          <h2>{name}</h2>
          <p className="soft">{copies[0]!.local ? "Runs on this computer" : "Runs elsewhere"}</p>
        </div>
        <div className="panel-tools">
          <StarButton thing={{ kind: "server", name, agent: null }} />
          <button className="ghost square" aria-label="Close details" title="Close (Esc)" onClick={close}>
            <Icon of={Cancel01Icon} size={16} />
          </button>
        </div>
      </div>
      <div className="panel-actions">
        {source && without.length > 0 && (
          <button className="primary" disabled={busy} onClick={() => give(without.map((agent) => agent.id))}>
            <Icon of={Add01Icon} size={16} />
            {without.length === 1 ? `Give it to ${without[0]!.name}` : "Give it to all agents"}
          </button>
        )}
        <button
          className="danger"
          disabled={busy}
          onClick={() => ask({ kind: "remove", name, agents: [...new Set(copies.map((copy) => copy.agent))] })}
        >
          <Icon of={Delete02Icon} size={16} />
          {copies.length > 1 ? "Remove from all" : "Remove"}
        </button>
      </div>

      <OwnWords thing={{ kind: "server", name, agent: null }} />
      {server.differs && <p className="hint">The agents have different servers under this name.</p>}
      <ServerKeys name={name} copies={copies} busy={busy} run={run} changed={changed} />
      {groups.map((group) => (
        <section key={group.map((copy) => copy.path).join()} className="server-group">
          <ServerWhat what={group[0]!.what} values={group[0]!.values} />
          {group[0]!.neglected && (
            <div className={group[0]!.neglected.dangerous ? "hint bad" : "hint warn"} role="note">
              <b>{group[0]!.neglected.problem}.</b> {group[0]!.neglected.advice}.
              {group[0]!.neglected.note && <q>{group[0]!.neglected.note}</q>}
            </div>
          )}
          <ul className="server-copies">
            {group.map((copy) => {
              const agent = nameOf(copy.agent);
              const canSwitch = takers.find((taker) => taker.id === copy.agent)?.canSwitch;
              return (
                <li key={copy.agent + copy.path}>
                  <AgentIcon id={copy.agent} size={18} />
                  <div>
                    <b>{agent}</b>
                    {copy.private && <span className="tag">Only you</span>}
                    <code title={copy.path}>{copy.path}</code>
                  </div>
                  {canSwitch ? (
                    <label className="switch">
                      <input
                        type="checkbox"
                        role="switch"
                        aria-label={`${name} in ${agent}`}
                        title={copy.enabled ? "Turn it off without removing it" : "Turn it on"}
                        disabled={busy}
                        checked={copy.enabled}
                        onChange={() => ask({ kind: copy.enabled ? "disable" : "enable", name, agents: [copy.agent] })}
                      />
                    </label>
                  ) : (
                    <span />
                  )}
                  <button
                    className="ghost square"
                    disabled={busy}
                    aria-label={`Remove ${name} from ${agent}`}
                    title={`Remove it from ${agent}`}
                    onClick={() => ask({ kind: "remove", name, agents: [copy.agent] })}
                  >
                    <Icon of={Delete02Icon} size={15} />
                  </button>
                </li>
              );
            })}
          </ul>
          {group[0]!.understood && <ServerTrial name={name} copy={group[0]!} trials={trials} />}
        </section>
      ))}
      {source && without.length > 1 && (
        <ul className="agent-tags lit" aria-label="Who could have it">
          {without.map((agent) => (
            <li key={agent.id} className="give">
              <button disabled={busy} title={`Give it to ${agent.name}`} onClick={() => give([agent.id])}>
                <Icon of={Add01Icon} size={13} />
                {agent.name}
              </button>
            </li>
          ))}
        </ul>
      )}
      <WorksWith relations={relations} what="skill" show={showSkill} />
      <h3 className="panel-title">Safety</h3>
      {findings.length > 0 ? (
        <Findings of={findings} label={`Findings in ${name}`} mark={mark} />
      ) : (
        <p className="clear">
          <Icon of={CheckmarkCircle02Icon} size={16} />
          No known danger signs in how it starts. That does not prove it is safe.
        </p>
      )}
      <Opinion kind="server" name={name} agent={source?.agent} />
    </aside>
  );
}

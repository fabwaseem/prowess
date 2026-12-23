// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { ArrowDown01Icon, ShieldCheckIcon } from "@hugeicons/core-free-icons";
import { useMemo, useState } from "react";
import { bySeverity, count, type Mark } from "../api";
import type { FindingView, Overview, PluginSigns, Scanned, ServerRow, Servers } from "../bindings";
import { AgentHooks } from "../parts/AgentHooks";
import { Findings } from "../parts/Findings";
import { Kept } from "../parts/Kept";
import { Glyph } from "../parts/Glyph";
import { AgentIcon, Icon } from "../parts/Icon";
import { serverFindings } from "../useInstalled";
import type { Chosen } from "../usePluginPlan";

const LEVELS = ["critical", "high", "medium", "low", "info"] as const;

interface Props {
  overview: Overview;
  scan?: ReadonlyMap<string, Scanned>;
  servers?: Servers;
  signs?: PluginSigns[];
  /** Why some of it is not there. */
  failed: { servers?: string; signs?: string };
  show: (skill: string) => void;
  showServer: (server: string) => void;
  showPlugin: (plugin: Chosen) => void;
  mark: Mark;
}

interface Checked {
  name: string;
  /** What it is, if it is no skill. */
  server?: boolean;
  plugin?: Chosen;
  findings: FindingView[];
  problem: string | null;
}

const checkedServer = (server: ServerRow): Checked => ({
  name: server.name, server: true, findings: serverFindings(server), problem: null,
});

const checkedPlugin = ({ name, agent, id, findings }: PluginSigns): Checked => ({
  name, plugin: { agent, id }, findings, problem: null,
});

export function Safety({ overview, scan, servers: found, signs, failed, show, showServer, showPlugin, mark }: Props) {
  const servers = found?.servers;
  const plugins = useMemo(() => (signs ?? []).filter((plugin) => plugin.enabled), [signs]);
  const unread = failed.servers ?? (found?.unreadable.join("; ") || undefined);
  const [level, setLevel] = useState<string>();
  const all = useMemo<Checked[]>(
    () => [...[...(scan?.values() ?? [])].map(({ name, findings, problem }) => ({ name, findings, problem })), ...(servers ?? []).map(checkedServer), ...plugins.map(checkedPlugin)],
    [scan, servers, plugins],
  );
  if (!scan || !(servers || unread)) return <p className="nothing">Checking every file of your skills, servers and plugins…</p>;

  const of = (wanted: string) => all.filter((skill) => skill.findings.some((finding) => !finding.accepted && finding.severity === wanted));
  const open = (skill: Checked) => skill.findings.filter((finding) => !finding.accepted);
  const listed = all
    .map((skill) => ({
      ...skill,
      findings: skill.findings.filter((finding) => !level || finding.severity === level).sort(bySeverity),
    }))
    .filter((skill) => open(skill).length > 0 || (skill.problem && !level))
    .sort((a, b) => {
      const [first, second] = [open(a)[0], open(b)[0]];
      return first && second ? bySeverity(first, second) : 0;
    });
  const settled = all.filter((skill) => skill.findings.length > 0 && open(skill).length === 0 && !skill.problem);
  const clean = all.filter((skill) => skill.findings.length === 0 && !skill.problem).length;

  return (
    <div className="page">
      <div className="page-head">
        <div>
          <h1>Safety</h1>
          <p className="soft">
            {count(scan.size, "skill")}, {count(servers?.length ?? 0, "MCP server")} and {count(plugins.length, "plugin")} checked against known danger signs. The check can miss things, and it can warn
            about harmless ones.
          </p>
        </div>
      </div>
      <div className="levels" role="group" aria-label="Show">
        {LEVELS.map((name) => (
          <button
            key={name}
            data-severity={name}
            aria-pressed={level === name}
            disabled={of(name).length === 0}
            onClick={() => setLevel(level === name ? undefined : name)}
          >
            <b>{of(name).length}</b>
            <span>{name}</span>
          </button>
        ))}
        <div className="levels-clean">
          <b>{clean}</b>
          <span>nothing found</span>
        </div>
        {settled.length > 0 && (
          <div className="levels-clean">
            <b>{settled.length}</b>
            <span>marked as safe</span>
          </div>
        )}
      </div>
      {unread && <p className="hint bad">Some servers could not be checked. {unread}</p>}
      {failed.signs && <p className="hint bad">The plugins could not be checked. {failed.signs}</p>}
      {listed.length === 0 && (
        <p className="nothing clear">
          <Icon of={ShieldCheckIcon} />
          {settled.length > 0 ? "Nothing left to look at." : "No known danger signs in your skills, servers and plugins."}
        </p>
      )}
      <AgentHooks overview={overview} />
      <Risks of={listed} {...{ show, showServer, showPlugin, mark }} />
      {settled.length > 0 && !level && (
        <>
          <h2>Marked as safe</h2>
          <Risks of={settled} {...{ show, showServer, showPlugin, mark }} />
        </>
      )}
      <Kept overview={overview} />
    </div>
  );
}

/** Skills and servers with their signs. */
function Risks({ of, show, showServer, showPlugin, mark }: { of: Checked[] } & Pick<Props, "show" | "showServer" | "showPlugin" | "mark">) {
  return (
    <ul className="risks">
      {of.map((skill) => {
      const open = skill.findings.filter((finding) => !finding.accepted);
      return (
        <li key={JSON.stringify([skill.name, skill.server, skill.plugin])}>
          <details>
            <summary>
              <Glyph name={skill.name} />
              <b>
                {skill.name} {skill.server && <span className="tag">MCP server</span>}
                {skill.plugin && (
                  <span className="tag">
                    <AgentIcon id={skill.plugin.agent} size={12} />
                    Plugin
                  </span>
                )}
              </b>
              <span className="risk-dots" aria-label={count(open.length, "finding")}>
                {open.slice(0, 12).map((finding, index) => (
                  <i key={index} data-severity={finding.severity} />
                ))}
              </span>
              <span className="soft">{skill.problem ? "Cannot be read" : open.length > 0 ? count(open.length, "finding") : "Safe"}</span>
              <Icon of={ArrowDown01Icon} />
            </summary>
            {skill.problem && <p className="hint bad">{skill.problem}</p>}
            <Findings of={skill.findings} label={`Findings in ${skill.name}`} mark={mark} />
            <button onClick={() => (skill.plugin ? showPlugin(skill.plugin) : (skill.server ? showServer : show)(skill.name))}>
              Open {skill.name}
            </button>
          </details>
        </li>
      );
    })}
    </ul>
  );
}

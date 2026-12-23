// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { ArrowDown01Icon } from "@hugeicons/core-free-icons";
import { useEffect, useState } from "react";
import { api, count } from "../api";
import type { Hooks, Overview } from "../bindings";
import { Findings } from "./Findings";
import { AgentIcon, Icon } from "./Icon";

/** Hooks outside of plugins, those with danger signs first. */
export function AgentHooks({ overview }: { overview: Overview }) {
  const [found, setFound] = useState<Hooks>();
  const [problem, setProblem] = useState<string>();
  // The overview is a new one after each change and each visit.
  useEffect(() => void api.hooks().then(setFound, (error) => setProblem(String(error))), [overview]);
  if (problem) return <p className="hint bad">What agents run by themselves could not be read. {problem}</p>;
  if (!found || (found.hooks.length === 0 && found.unreadable.length === 0)) return null;
  const hooks = [...found.hooks].sort((a, b) => Number(b.findings.length > 0) - Number(a.findings.length > 0));
  const title = `${count(hooks.length, "command")} that agents run by themselves`;
  const nameOf = (id: string) => overview.agents.find((agent) => agent.id === id)?.name ?? id;
  return (
    <section className="agent-hooks" aria-label={title}>
      <h2>{title}</h2>
      <p className="soft">
        These hooks are in the settings of your agents. They run without asking, so each should be one that you know. To remove one,
        take it out of the file it is in.
      </p>
      <ul className="risks">
        {hooks.map((hook) => (
          <li key={JSON.stringify([hook.agent, hook.path, hook.event, hook.what])}>
            <details open={(hook.findings.length > 0 && !hook.off) || undefined}>
              <summary>
                <AgentIcon id={hook.agent} size={18} />
                <code>{hook.what}</code>
                <span className="tag">{hook.event}</span>
                <span className="soft">{hook.off ? "Turned off" : hook.findings.length > 0 ? count(hook.findings.length, "finding") : ""}</span>
                <Icon of={ArrowDown01Icon} />
              </summary>
              {hook.findings.length > 0 && <Findings of={hook.findings} label={`Findings in ${hook.event}`} />}
              <dl className="hook-facts">
                <dt>Agent</dt>
                <dd>
                  {nameOf(hook.agent)}, {hook.ofProject ? "only in this project" : "in all projects"}
                </dd>
                <dt>Command</dt>
                <dd>
                  <code>{hook.what}</code>
                </dd>
                <dt>Set in</dt>
                <dd>{hook.path}</dd>
                {hook.scripts.length > 0 && (
                  <>
                    <dt>Starts</dt>
                    <dd>{hook.scripts.join(", ")}</dd>
                  </>
                )}
              </dl>
            </details>
          </li>
        ))}
      </ul>
      {found.unreadable.map((line) => (
        <p key={line} className="hint bad">
          {line}
        </p>
      ))}
    </section>
  );
}

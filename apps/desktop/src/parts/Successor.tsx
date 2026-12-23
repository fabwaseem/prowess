// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { count, type Ask } from "../api";
import type { Overview, Servers } from "../bindings";
import { AgentIcon } from "./Icon";

/** Google replaced the first with the second for private accounts. */
const OLD = "gemini-cli";
const NEW = "antigravity";

interface Props {
  overview: Overview;
  servers?: Servers;
  busy: boolean;
  ask: Ask;
}

/** Offers to bring along what the new agent does not have. */
export function Successor({ overview, servers, busy, ask }: Props) {
  if (!servers || !overview.agents.some((agent) => agent.id === NEW && agent.found)) return null;
  const lacks = (agents: string[]) => agents.includes(OLD) && !agents.includes(NEW);
  const skills = overview.skills.filter((skill) => lacks(skill.visibleTo)).length;
  const tools = servers.servers.filter((server) => lacks(server.copies.map((copy) => copy.agent))).length;
  const what = [skills > 0 && count(skills, "skill"), tools > 0 && count(tools, "MCP server")].filter(Boolean);
  if (what.length === 0) return null;
  return (
    <section className="successor" aria-label="From Gemini CLI to Antigravity">
      <AgentIcon id={NEW} size={24} />
      <div>
        <h2>Moving from Gemini CLI to Antigravity?</h2>
        <p className="soft">Gemini CLI has {what.join(" and ")} that Antigravity lacks. Gemini CLI keeps them too.</p>
      </div>
      <button disabled={busy} onClick={() => ask({ kind: "migrate", from: OLD, to: NEW })}>
        Bring them to Antigravity
      </button>
    </section>
  );
}

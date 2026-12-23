// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Alert02Icon, ChartRingIcon, Plug01Icon, Pulse01Icon, Search01Icon, ShieldCheckIcon } from "@hugeicons/core-free-icons";
import type { IconSvgElement } from "@hugeicons/react";
import { count } from "../api";
import type { Overview, Plugins, Servers } from "../bindings";
import { AgentIcon, Icon } from "../parts/Icon";
import { PAGE_ICONS } from "../parts/Sidebar";
import type { Page } from "../place";
import { isTooLong, useCosts } from "../useCosts";
import type { Risky } from "../useInstalled";
import type { Checked } from "./Health";

interface Props {
  overview: Overview;
  servers?: Servers;
  plugins?: Plugins;
  /** Not known until everything was checked. */
  risky?: Risky;
  health?: Checked;
  reads: number;
  open: (page: Page) => void;
  finish: () => void;
}

interface Step {
  icon: IconSvgElement;
  tone?: "bad" | "warn" | "good";
  title: string;
  text: string;
  action: string;
  page: Page;
}

/** The first start: what was found, what stands out, and one thing to do next. */
export function Welcome({ overview, servers, plugins, risky, health, reads, open, finish }: Props) {
  const { costs, failed, found } = useCosts(overview.agents, reads);
  const sizes: [Page, number | undefined, string][] = [
    ["Skills", overview.skills.length, "Teach an agent how to do something."],
    ["MCP servers", servers?.servers.length, "Let an agent use another program or service."],
    ["Plugins", plugins?.plugins.length, "Bring skills, tools and connectors in one go."],
  ];
  const looking = !risky || !health || !servers || !plugins || !(costs || failed);
  const nothing = sizes.every(([, size]) => size === 0);

  const steps: Step[] = [];
  const dangers = risky
    ? [
        risky.skills > 0 && count(risky.skills, "skill"),
        risky.servers > 0 && count(risky.servers, "MCP server"),
        risky.plugins > 0 && count(risky.plugins, "plugin"),
      ].filter((text) => text !== false)
    : [];
  if (dangers.length > 0) {
    steps.push({
      icon: Alert02Icon, tone: "bad", title: `${dangers.join(", ")} with serious danger signs`,
      text: "Read what was found before your agents use them. A sign can also be harmless.", action: "Review", page: "Safety",
    });
  }
  const broken = health?.checks.filter((check) => check.level === "error") ?? [];
  if (broken.length > 0) {
    steps.push({
      icon: Pulse01Icon, tone: "bad", title: `${count(broken.length, "thing")} broken`,
      text: broken.map((check) => check.message).join(" "), action: "Look", page: "Health",
    });
  }
  const full = (costs ?? []).filter(isTooLong).map(({ agent }) => found.find(({ id }) => id === agent)?.name ?? agent);
  if (full.length > 0) {
    steps.push({
      icon: ChartRingIcon, tone: "warn", title: `Too many skills for ${full.join(" and ")}`,
      text: "Some are left out of the list that it reads, so it can overlook one that fits.", action: "See the largest", page: "Context",
    });
  }
  const untested = new Set(
    (costs ?? []).flatMap(({ parts }) => parts.filter(({ kind, start }) => kind === "server" && start === null).map(({ name }) => name)),
  ).size;
  if (untested > 0) {
    steps.push({
      icon: Plug01Icon, title: `${count(untested, "MCP server")} ${untested === 1 ? "has" : "have"} not passed a test yet`,
      text: "A test shows whether it works and which tools it has. It starts only after your yes.", action: "Show them", page: "MCP servers",
    });
  }
  if (steps.length === 0 && !looking && found.length > 0) {
    steps.push(
      nothing
        ? { icon: Search01Icon, title: "Find a first skill", text: "The most popular ones come first. You see what is in it before anything is installed.", action: "Discover", page: "Discover skills" }
        : { icon: ShieldCheckIcon, tone: "good", title: "Nothing stands out", text: "Your agents are in order. See what else there is for them.", action: "Discover", page: "Discover skills" },
    );
  }

  return (
    <div className="page welcome">
      <div className="page-head">
        <div>
          <h1>Welcome to Prowess</h1>
          <p className="soft">This is what the AI agents on this computer have. Looking at it changed none of their files.</p>
        </div>
        <button onClick={finish}>Go to Home</button>
      </div>
      {found.length === 0 ? (
        <div className="welcome-none">
          <h2>No agent was found</h2>
          <p className="soft">Install one, such as Claude Code, Codex or Cursor, and press F5. If you have one that was not found, turn it on yourself.</p>
          <button className="primary" onClick={() => open("Agents")}>
            Choose agents
          </button>
        </div>
      ) : (
        <>
          <h2>{count(found.length, "agent")} found</h2>
          <ul className="welcome-agents" aria-label="Agents found">
            {found.map(({ id, name }) => (
              <li key={id}>
                <AgentIcon id={id} size={18} />
                {name}
              </li>
            ))}
          </ul>
          <div className="kinds">
            {sizes.map(([page, size, what]) => (
              <section key={page} aria-label={`Your ${page}`}>
                <h2>
                  <Icon of={PAGE_ICONS[page]} size={18} />
                  {page}
                </h2>
                <p className="kind-size">{size === undefined ? "…" : size.toLocaleString()}</p>
                <p className="soft">{what}</p>
              </section>
            ))}
          </div>
          <h2>{steps.length > 1 ? "What to do next, the most important first" : "What to do next"}</h2>
          <ul className="tasks" aria-label="What to do next">
            {steps.map(({ icon, tone, title, text, action, page }, at) => (
              <li key={title} data-tone={tone}>
                <Icon of={icon} size={18} />
                <div>
                  <h3>{title}</h3>
                  <p className="soft">{text}</p>
                </div>
                {/* While something is still being looked at, the first one may not be the first for long. */}
                <button className={at === 0 && !looking ? "primary" : undefined} onClick={() => open(page)}>
                  {action}
                </button>
              </li>
            ))}
            {looking && (
              <li>
                <Icon of={Search01Icon} size={18} />
                <p className="soft">Still looking through every file…</p>
              </li>
            )}
          </ul>
          <p className="soft footnote">This page stays on Home until you press “Go to Home”.</p>
        </>
      )}
    </div>
  );
}

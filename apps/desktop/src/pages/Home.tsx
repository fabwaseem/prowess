// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Alert02Icon, BulbIcon, FileEditIcon, Refresh01Icon, ShieldCheckIcon } from "@hugeicons/core-free-icons";
import type { IconSvgElement } from "@hugeicons/react";
import type { ReactNode } from "react";
import { type Ask, count, folderName, plainSource, takesSkills } from "../api";
import type { Overview, Plugins, Servers, Update, Wish } from "../bindings";
import { NO_SKILLS, Unknown, pluginsOf } from "../parts/PluginCount";
import { AgentIcon, Icon } from "../parts/Icon";
import { PAGE_ICONS } from "../parts/Sidebar";
import { MAC } from "../parts/TitleBar";
import type { Filter, Page, Place, Test } from "../place";
import type { Risky } from "../useInstalled";

const LATEST = 7;
const day = new Intl.DateTimeFormat(undefined, { day: "numeric", month: "short" });
const CTRL = MAC ? "⌘" : "Ctrl";
const KEYS = [
  ["Find anything", `${CTRL} K`],
  ["Search the page", `${CTRL} F`],
  ["Hide the sidebar", `${CTRL} B`],
  ["Read everything again", "F5"],
];

interface Props {
  overview: Overview;
  servers?: Servers;
  plugins?: Plugins;
  risky: Risky;
  test: Test;
  updates?: ReadonlyMap<string, Update>;
  busy: boolean;
  ask: Ask;
  go: (place: Place) => void;
  review: (wish: Wish) => void;
  dismiss: (id: string) => void;
  checkUpdates: () => void;
}

/** Everything the agents have, and what needs the user. */
export function Home({ overview, servers, plugins, risky, test, updates, busy, ask, go, review, dismiss, checkUpdates }: Props) {
  const { skills, suggestions } = overview;
  const open = (page: Page) => go({ page, filter: "all" });
  const many = (filter: Filter) => skills.filter((skill) => test(skill, filter)).length;
  const changed = many("changed");
  const foreign = many("foreign");
  const ready = skills.filter((skill) => test(skill, "updates")).map((skill) => skill.name);
  const canCheck = skills.length > foreign && !updates;
  const dangers = [
    risky.skills > 0 && count(risky.skills, "skill"),
    risky.servers > 0 && count(risky.servers, "MCP server"),
    risky.plugins > 0 && count(risky.plugins, "plugin"),
  ].filter((text) => text !== false);
  const quiet = dangers.length + changed + ready.length + suggestions.length === 0 && !canCheck;
  const agents = overview.agents.filter((agent) => agent.found);
  const off = plugins?.plugins.filter((plugin) => !plugin.enabled).length ?? 0;
  const latest = [...overview.history, ...(servers?.history ?? []).map((change) => ({ ...change, command: `${change.command} (MCP server)` }))]
    .sort((a, b) => b.time - a.time)
    .slice(0, LATEST);

  return (
    <div className="page home">
      <div className="page-head">
        <div>
          <h1>Home</h1>
          <p className="soft">Everything that {overview.project ? `your agents have in ${folderName(overview.project)}` : "your agents have in all your projects"}</p>
        </div>
      </div>

      <div className="kinds">
        <Kind page="Skills" find="Discover skills" size={skills.length} risky={risky.skills} open={open} note={ready.length > 0 ? `${count(ready.length, "update")} ready` : foreign > 0 ? `${foreign.toLocaleString()} from other tools` : undefined}>
          Teach an agent how to do something.
        </Kind>
        <Kind page="MCP servers" find="Discover MCP servers" size={servers?.servers.length} risky={risky.servers} open={open} note={undefined}>
          Let an agent use another program or service.
        </Kind>
        <Kind page="Plugins" find="Discover plugins" size={plugins?.plugins.length} risky={risky.plugins} open={open} note={off > 0 ? `${off.toLocaleString()} turned off` : undefined}>
          Bring skills, tools and connectors in one go.
        </Kind>
      </div>

      <div className="home-columns">
        <div>
          <h2>To do</h2>
          <ul className="tasks">
            {suggestions.map((wish) => {
              const { id, kind, name, source, reason, project } = wish;
              return (
              <li key={id} data-tone="warn">
                <Icon of={BulbIcon} size={18} />
                <div>
                  <h3>An agent asks for {kind === "skill" ? "" : `the ${kind === "server" ? "MCP server" : "plugin"} `}{name}</h3>
                  <p>“{reason}”</p>
                  <p className="soft">
                    {kind === "skill" ? plainSource(source) : kind === "server" ? "From the MCP registry" : `For ${overview.agents.find((one) => one.id === wish.agent)?.name ?? wish.agent}`}, for {project ? folderName(project) : "all your projects"}
                  </p>
                </div>
                <div className="task-tools">
                  <button className="ghost" disabled={busy} aria-label={`Dismiss ${name}`} onClick={() => dismiss(id)}>
                    Dismiss
                  </button>
                  <button disabled={busy} aria-label={`Review ${name}`} onClick={() => review(wish)}>
                    Review
                  </button>
                </div>
              </li>
              );
            })}
            {dangers.length > 0 && (
              <Task icon={Alert02Icon} tone="bad" title={`${dangers.join(", ")} with serious danger signs`} text="Read what was found before your agents use them." action="Review" act={() => open("Safety")} />
            )}
            {changed > 0 && (
              <Task icon={FileEditIcon} tone="warn" title={`${count(changed, "skill")} changed on disk`} text="Edited or missing since they were installed." action="Look" act={() => go({ page: "Skills", filter: "changed" })} />
            )}
            {ready.length > 0 && (
              <Task icon={Refresh01Icon} tone="good" title={`${count(ready.length, "update")} ready`} text={ready.slice(0, 4).join(", ")} action="Update" busy={busy} act={() => ask({ kind: "update", names: ready })} />
            )}
            {canCheck && (
              <Task icon={Refresh01Icon} title="Look for updates" text={`Asks the sources of ${count(skills.length - foreign, "skill")}.`} action="Check" busy={busy} act={checkUpdates} />
            )}
            {quiet && (
              <li data-tone="good">
                <Icon of={ShieldCheckIcon} size={18} />
                <p>Nothing needs you right now.</p>
              </li>
            )}
          </ul>

          <h2>Your agents</h2>
          {agents.length === 0 ? (
            <p className="soft">No agent was found on this computer.</p>
          ) : (
            <table className="who">
              <thead>
                <tr>
                  <th scope="col">Agent</th>
                  <th scope="col">Skills</th>
                  <th scope="col">MCP servers</th>
                  <th scope="col">Plugins</th>
                </tr>
              </thead>
              <tbody>
                {agents.map((agent) => {
                  const { id, name } = agent;
                  return (
                  <tr key={id}>
                    <th scope="row">
                      <AgentIcon id={id} size={18} />
                      {name}
                    </th>
                    <td>{takesSkills(agent) ? skills.filter((skill) => skill.visibleTo.includes(id)).length.toLocaleString() : <Unknown why={NO_SKILLS} />}</td>
                    <td>{servers?.servers.filter((server) => server.copies.some((copy) => copy.agent === id)).length.toLocaleString()}</td>
                    <td>{plugins && (pluginsOf(plugins, id)?.toLocaleString() ?? <Unknown />)}</td>
                  </tr>
                  );
                })}
              </tbody>
            </table>
          )}
        </div>
        <div>
          {latest.length > 0 && (
            <>
              <h2>Latest changes</h2>
              <ul className="latest">
                {latest.map((change) => (
                  <li key={`${change.command} ${change.id}`}>
                    <span>{change.command}</span>
                    <time>{day.format(change.time * 1000)}</time>
                  </li>
                ))}
              </ul>
            </>
          )}
          <h2>Shortcuts</h2>
          <dl className="keys">
            {KEYS.map(([what, keys]) => (
              <div key={what}>
                <dt>{what}</dt>
                <dd>
                  <kbd>{keys}</kbd>
                </dd>
              </div>
            ))}
          </dl>
        </div>
      </div>
    </div>
  );
}

interface KindProps {
  page: Page;
  find: Page;
  /** Not known until it was read. */
  size?: number;
  risky: number;
  note?: string;
  open: (page: Page) => void;
  children: ReactNode;
}

/** One of the three things that agents can have. */
function Kind({ page, find, size, risky, note, open, children }: KindProps) {
  return (
    <section aria-label={`Your ${page}`}>
      <h2>
        <Icon of={PAGE_ICONS[page]} size={18} />
        {page}
      </h2>
      <p className="kind-size">{size === undefined ? "…" : size.toLocaleString()}</p>
      <p className="soft">{risky > 0 ? <span className="bad">{risky.toLocaleString()} with danger signs</span> : (note ?? children)}</p>
      <div>
        <button aria-label={`Show your ${page}`} onClick={() => open(page)}>
          Show
        </button>
        <button className={size === 0 ? "primary" : undefined} aria-label={`Find more: ${find}`} onClick={() => open(find)}>
          Find more
        </button>
      </div>
    </section>
  );
}

interface TaskProps {
  icon: IconSvgElement;
  tone?: "bad" | "warn" | "good";
  title: string;
  text: string;
  action: string;
  busy?: boolean;
  act: () => void;
}

function Task({ icon, tone, title, text, action, busy, act }: TaskProps) {
  return (
    <li data-tone={tone}>
      <Icon of={icon} size={18} />
      <div>
        <h3>{title}</h3>
        <p className="soft">{text}</p>
      </div>
      <button disabled={busy} onClick={act}>
        {action}
      </button>
    </li>
  );
}

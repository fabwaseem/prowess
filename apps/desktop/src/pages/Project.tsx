// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Alert02Icon, CheckmarkCircle02Icon, Download04Icon, FileValidationIcon } from "@hugeicons/core-free-icons";
import { useCallback, useEffect, useState } from "react";
import { api, type Ask, count, folderName, plainSource, type Run } from "../api";
import type { Overview, ProjectView } from "../bindings";
import { Glyph } from "../parts/Glyph";
import { Icon } from "../parts/Icon";
import { Recommended } from "../parts/Recommended";
import { type Chosen, keyOf, usePluginPlan } from "../usePluginPlan";

interface Props {
  overview: Overview;
  busy: boolean;
  run: Run;
  ask: Ask;
  show: (skill: string) => void;
  showServer: (server: string) => void;
  showPlugin: (plugin: Chosen) => void;
  /** Reads the plugins again. */
  pluginsChanged: () => Promise<void>;
  /** Finds something in Discover. */
  look: (kind: string, search: string) => void;
}

const STATES: Record<string, [text: string, style: string]> = {
  fine: ["In step", "tag new"],
  missing: ["Not installed", "tag warn"],
  changed: ["Differs", "tag warn"],
};

/** The file that lets everyone in a project have the same skills, servers and plugins. */
export function ProjectPage({ overview, busy, run, ask, show, showServer, showPlugin, pluginsChanged, look }: Props) {
  const [project, setProject] = useState<ProjectView | null>();
  const load = useCallback(() => run("Reading the project file", async () => setProject(await api.project())), [run]);
  // `overview` is new after every change, and the file may be too.
  useEffect(() => void load(), [load, overview]);
  const changed = useCallback(async () => {
    await Promise.all([load(), pluginsChanged()]);
  }, [load, pluginsChanged]);
  const { ask: askPlugin, nameOf, dialogs } = usePluginPlan({ overview, busy, run, changed });
  if (!project) return null;

  const missing = project.wanted.filter((skill) => !skill.inStep);
  const servers = project.servers.filter((server) => server.state !== "fine");
  const open = [
    missing.length > 0 && count(missing.length, "skill"),
    servers.length > 0 && count(servers.length, "server"),
  ]
    .filter(Boolean)
    .join(" and ");
  const plugins = project.plugins.filter((plugin) => !plugin.isHere);
  const differs = [open, plugins.length > 0 && count(plugins.length, "plugin")].filter(Boolean).join(" and ");
  const unlisted = [...project.unlisted, ...project.unlistedServers.map((name) => `${name} (MCP server)`)];
  const installed = new Set(overview.skills.map((skill) => skill.name));
  const start = (withOthers: boolean) =>
    void run("Writing prowess.toml", async () => {
      const leftOut = await api.startProjectFile(withOthers);
      setProject(await api.project());
      const done = "Wrote prowess.toml. Commit it together with prowess.lock.";
      if (leftOut.length === 0) return done;
      return withOthers ? `${done} Not in it: ${leftOut.join("; ")}.` : `${done} Not in it, because of a key in plain text: ${leftOut.join(", ")}.`;
    });
  return (
    <div className="page">
      <div className="page-head">
        <div>
          <h1>{folderName(overview.project ?? "")}</h1>
          <p className="soft path">{overview.project}</p>
        </div>
        {open && (
          <button className="primary" disabled={busy} onClick={() => ask({ kind: "sync", prune: false })}>
            <Icon of={Download04Icon} />
            Install {open}
          </button>
        )}
      </div>
      {!project.exists ? (
        <div className="verdict" data-level="warning">
          <Icon of={FileValidationIcon} size={34} />
          <div>
            <h2>This project has no list of skills, servers and plugins yet</h2>
            <p>
              A <code>prowess.toml</code> in the project lets everyone who works on it install the same skills, MCP servers and
              plugins. It is made from what is installed here now, and stays up to date by itself.
            </p>
          </div>
          {project.others.length > 0 && (
            <button className="primary" disabled={busy} title="Their files stay as they are" onClick={() => start(true)}>
              Take over {project.others.join(" and ")}
            </button>
          )}
          <button className={project.others.length > 0 ? undefined : "primary"} disabled={busy} onClick={() => start(false)}>
            Create the file
          </button>
        </div>
      ) : (
        <>
          <div className="verdict" data-level={differs ? "warning" : "ok"}>
            <Icon of={differs ? Alert02Icon : CheckmarkCircle02Icon} size={34} />
            <div>
              <h2>
                {differs ? `${differs} not as the file says` : "Installed just as the file says"}
              </h2>
              <p>{project.policy ? "The file also has a policy; Health shows what it finds." : "The file sets no policy."}</p>
            </div>
          </div>
          <h2>Skills in prowess.toml</h2>
          <ul className="wanted">
            {project.wanted.map((skill) => (
              <li key={skill.name}>
                <Glyph name={skill.name} />
                <div>
                  <b>{skill.name}</b>
                  <small>
                    {plainSource(skill.source)}
                    {skill.follows && `, follows ${skill.follows}`}
                  </small>
                </div>
                <span className={skill.inStep ? "tag new" : "tag warn"}>
                  {skill.inStep ? "In step" : installed.has(skill.name) ? "Differs" : "Not installed"}
                </span>
                {installed.has(skill.name) && <button onClick={() => show(skill.name)}>Open</button>}
              </li>
            ))}
          </ul>
          {project.wanted.length === 0 && <p className="nothing">The file lists no skills yet. Install one and it appears here.</p>}
          <h2>MCP servers in prowess.toml</h2>
          <ul className="wanted">
            {project.servers.map((server) => {
              const [text, style] = STATES[server.state] ?? STATES.fine!;
              return (
                <li key={server.name}>
                  <Glyph name={server.name} />
                  <div>
                    <b>{server.name}</b>
                    <small className="mono">{server.what}</small>
                  </div>
                  <span className={style}>{text}</span>
                  {server.state !== "missing" && <button onClick={() => showServer(server.name)}>Open</button>}
                </li>
              );
            })}
          </ul>
          {project.servers.length === 0 && (
            <p className="nothing">The file lists no servers yet. Add one under MCP servers and it appears here.</p>
          )}
          {project.plugins.length > 0 && <h2>Plugins in prowess.toml</h2>}
          <ul className="wanted">
            {project.plugins.map((plugin) => (
              <li key={keyOf(plugin)}>
                <Glyph name={plugin.id} />
                <div>
                  <b>{plugin.id}</b>
                  <small>For {nameOf(plugin.agent)}</small>
                </div>
                <span className={plugin.isHere ? "tag new" : "tag warn"}>{plugin.isHere ? "Installed" : "Not installed"}</span>
                {plugin.isHere ? (
                  <button onClick={() => showPlugin(plugin)}>Open</button>
                ) : (
                  <button disabled={busy} aria-label={`Install ${plugin.id}`} onClick={() => askPlugin({ kind: "listed", agent: plugin.agent, id: plugin.id })}>
                    Install
                  </button>
                )}
              </li>
            ))}
          </ul>
          {unlisted.length > 0 && (
            <>
              <h2>Installed, but not in the file</h2>
              <p className="soft">{unlisted.join(", ")}</p>
              <button className="danger prune" disabled={busy} onClick={() => ask({ kind: "sync", prune: true })}>
                Remove what is not listed
              </button>
            </>
          )}
        </>
      )}
      <Recommended key={overview.project} run={run} busy={busy} look={look} />
      {dialogs}
    </div>
  );
}

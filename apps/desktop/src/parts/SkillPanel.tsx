// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import {
  Cancel01Icon,
  Delete02Icon,
  Add01Icon,
  PencilEdit02Icon,
  MoreHorizontalIcon,
  PauseIcon,
  PlayIcon,
  Refresh01Icon,
} from "@hugeicons/core-free-icons";
import { type MouseEvent, useCallback, useEffect, useState } from "react";
import { api, type Ask, plainSource, type Mark } from "../api";
import type { AgentRow, Details, Relation, SkillRow, Update } from "../bindings";
import { couldUse } from "../skillMenu";
import { Opinion } from "./Opinion";
import { Glyph } from "./Glyph";
import { AgentIcon, Icon } from "./Icon";
import { OwnWords, StarButton } from "./Labels";
import { SkillBody } from "./SkillBody";
import { SkillEditor } from "./SkillEditor";
import { WorksWith } from "./WorksWith";

interface Props {
  skill: SkillRow;
  agents: AgentRow[];
  update?: Update;
  busy: boolean;
  ask: Ask;
  menu: (event: MouseEvent, skill: SkillRow) => void;
  relations: Relation[];
  /** Why it could not be taken over. */
  why?: string;
  /** Its source is being looked for. */
  looking: boolean;
  showServer: (name: string) => void;
  findServer: (name: string) => void;
  mark: Mark;
  /** Its instructions were changed here. */
  written: (name: string, copied: boolean) => void;
  close: () => void;
}

export function SkillPanel({ skill, agents, update, busy, ask, menu, relations, why, looking, showServer, findServer, mark, written, close }: Props) {
  const { name, condition } = skill;
  const [details, setDetails] = useState<Details>();
  const [problem, setProblem] = useState<string>();
  const [whole, setWhole] = useState(false);
  const [writing, setWriting] = useState(false);
  const isOwn = condition !== "disabled" && (!skill.source || skill.source.startsWith("path:"));

  // `skill` is a new object after every change, so this follows along.
  useEffect(() => {
    let current = true;
    setProblem(undefined);
    api.details(name).then(
      (found) => current && setDetails(found),
      (error) => current && (setDetails(undefined), setProblem(String(error))),
    );
    return () => {
      current = false;
    };
  }, [name, skill]);
  const read = useCallback((path: string) => api.readFile(name, path), [name]);

  const names = [name];
  const sees = agents.filter((agent) => skill.visibleTo.includes(agent.id));
  const description = details?.description;
  return (
    <aside className="panel" aria-label={`About ${name}`}>
      <div className="panel-head">
        <Glyph name={name} size={44} />
        <div>
          <h2>{name}</h2>
          <p className="soft">
            {skill.source ? plainSource(skill.source) : "From another tool"}
            {skill.version && <span className="version">{skill.version}</span>}
          </p>
        </div>
        <div className="panel-tools">
          <StarButton thing={{ kind: "skill", name, agent: null }} />
          <button className="ghost square" aria-label="More" title="More" onClick={(event) => menu(event, skill)}>
            <Icon of={MoreHorizontalIcon} size={17} />
          </button>
          <button className="ghost square" aria-label="Close details" title="Close (Esc)" onClick={close}>
            <Icon of={Cancel01Icon} size={16} />
          </button>
        </div>
      </div>

      {description && (
        <button
          className="description"
          aria-expanded={whole}
          aria-label={whole ? "Show less of the description" : "Show the whole description"}
          data-whole={whole || undefined}
          onClick={() => setWhole(!whole)}
        >
          {description}
        </button>
      )}

      <div className="panel-actions">
        {condition === "unmanaged" ? null : condition === "disabled" ? (
          <button className="primary" disabled={busy} onClick={() => ask({ kind: "enable", names })}>
            <Icon of={PlayIcon} size={16} />
            Enable
          </button>
        ) : (
          <>
            <button
              className={update?.ready ? "primary" : undefined}
              disabled={busy}
              onClick={() => ask({ kind: "update", names })}
            >
              <Icon of={Refresh01Icon} size={16} />
              Update
            </button>
            <button disabled={busy} onClick={() => ask({ kind: "disable", names })}>
              <Icon of={PauseIcon} size={16} />
              Disable
            </button>
          </>
        )}
        {isOwn && (
          <button disabled={busy} onClick={() => setWriting(true)}>
            <Icon of={PencilEdit02Icon} size={16} />
            Edit
          </button>
        )}
        <button className="danger" disabled={busy} onClick={() => ask({ kind: "remove", names })}>
          <Icon of={Delete02Icon} size={16} />
          Remove
        </button>
      </div>
      {condition === "unmanaged" && (
        <p className="hint plain">
          {looking
            ? "Looking for its source…"
            : `Prowess cannot update it or turn it off${why ? `: ${why.replaceAll("`", "")}` : ", because it does not know its source"}.`}
        </p>
      )}
      {update && <p className="hint">{update.message}</p>}
      {problem && <p className="hint bad">{problem}</p>}

      <ul className="agent-tags lit" aria-label="Who can use it">
        {sees.map((agent) => (
          <li key={agent.id} data-absent={!agent.found || undefined}>
            <AgentIcon id={agent.id} size={14} />
            {agent.name}
          </li>
        ))}
        {couldUse(skill, agents).map((agent) => (
          <li key={agent.id} className="give">
            <button disabled={busy} title={`Give it to ${agent.name}`} onClick={() => ask({ kind: "extend", names: [name], agents: [agent.id] })}>
              <Icon of={Add01Icon} size={13} />
              {agent.name}
            </button>
          </li>
        ))}
      </ul>
      {sees.length === 0 && <p className="soft">No agent sees it at the moment.</p>}
      {skill.neededBy.length > 0 && <p className="needed">Needed by {skill.neededBy.join(", ")}</p>}
      <OwnWords thing={{ kind: "skill", name, agent: null }} />
      <WorksWith relations={relations} what="server" show={showServer} find={findServer} />
      {details && <SkillBody key={details.files.length > 0 ? "files" : "none"} details={details} read={read} mark={mark} />}
      <Opinion kind="skill" name={name} />
      {writing && <SkillEditor name={name} saved={(copied) => written(name, copied)} close={() => setWriting(false)} />}
    </aside>
  );
}

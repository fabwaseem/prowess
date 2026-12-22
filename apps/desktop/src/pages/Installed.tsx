import {
  Alert02Icon,
  Cancel01Icon,
  Delete02Icon,
  PauseIcon,
  PlayIcon,
  Refresh01Icon,
  Search01Icon,
} from "@hugeicons/core-free-icons";
import { memo, useState } from "react";
import { type Ask, count, plainSource } from "../api";
import type { AgentRow, Condition, Overview, SkillRow, Update } from "../bindings";
import { Empty } from "../parts/Empty";
import { Glyph } from "../parts/Glyph";
import { AgentIcon, Icon } from "../parts/Icon";
import { useWindow } from "../useWindow";

const CONDITIONS: Record<Condition, string> = {
  fine: "",
  edited: "Edited since it was installed",
  missing: "Files are missing",
  disabled: "",
  unmanaged: "Not installed by Prowess",
};
const ROW = 64;

const FILTERS = ["All", "Updates", "Needs a look", "Disabled", "Not managed"] as const;
type Filter = (typeof FILTERS)[number];

interface Props {
  overview: Overview;
  updates?: ReadonlyMap<string, Update>;
  selected?: string;
  busy: boolean;
  ask: Ask;
  show: (skill: string) => void;
  checkUpdates: () => void;
  discover: () => void;
}

export function Installed({ overview, updates, selected, busy, ask, show, checkUpdates, discover }: Props) {
  const [words, setWords] = useState("");
  const [filter, setFilter] = useState<Filter>("All");
  const [everyAgent, setEveryAgent] = useState(false);
  const [chosen, setChosen] = useState<ReadonlySet<string>>(new Set());

  const { skills } = overview;
  const kinds: Record<Filter, (skill: SkillRow) => boolean> = {
    All: () => true,
    Updates: (skill) => !!updates?.get(skill.name)?.ready,
    "Needs a look": ({ name, condition }) =>
      condition === "edited" || condition === "missing" || updates?.get(name)?.ready === false,
    Disabled: (skill) => skill.condition === "disabled",
    "Not managed": (skill) => skill.condition === "unmanaged",
  };
  const text = words.trim().toLowerCase();
  const shown = skills
    .filter(kinds[filter])
    .filter((skill) => `${skill.name} ${skill.source ?? ""}`.toLowerCase().includes(text));
  const list = useWindow(shown.length, ROW);

  if (skills.length === 0) {
    return (
      <Empty title="No skills here yet">
        <p>Find some in a repository or on a website, then choose which agents get them.</p>
        <button className="primary" onClick={discover}>
          Find skills
        </button>
      </Empty>
    );
  }

  const found = overview.agents.filter((agent) => agent.found);
  const agents = everyAgent || found.length === 0 ? overview.agents : found;
  // A skill that has gone since it was ticked must not be acted on.
  const names = skills.filter((s) => chosen.has(s.name) && s.condition !== "unmanaged").map((s) => s.name);
  const off = skills.filter((s) => names.includes(s.name) && s.condition === "disabled").map((s) => s.name);
  const on = names.filter((name) => !off.includes(name));
  const ready = [...(updates?.values() ?? [])].filter((update) => update.ready).map((update) => update.name);

  const toggle = (name: string) =>
    setChosen((before) => {
      const after = new Set(before);
      if (!after.delete(name)) after.add(name);
      return after;
    });

  return (
    <div className="page library">
      <div className="page-head">
        <div>
          <h1>Installed</h1>
          <p className="soft">
            {count(skills.length, "skill")} for {count(found.length, "agent")} on this computer
          </p>
        </div>
        {ready.length > 0 ? (
          <button className="primary" disabled={busy} onClick={() => ask({ kind: "update", names: ready })}>
            <Icon of={Refresh01Icon} />
            Update {count(ready.length, "skill")}
          </button>
        ) : (
          <button disabled={busy} onClick={checkUpdates}>
            <Icon of={Refresh01Icon} />
            Check for updates
          </button>
        )}
      </div>

      <div className="toolbar">
        <label className="field">
          <Icon of={Search01Icon} />
          <input
            type="search"
            aria-label="Filter skills"
            placeholder="Filter by name or source"
            value={words}
            onChange={(event) => setWords(event.target.value)}
          />
        </label>
        <div className="segments" role="group" aria-label="Show">
          {FILTERS.map((name) => {
            const many = skills.filter(kinds[name]).length;
            if (many === 0 && name !== "All" && name !== filter) return null;
            return (
              <button key={name} aria-pressed={filter === name} onClick={() => setFilter(name)}>
                {name}
                {name !== "All" && <span>{many}</span>}
              </button>
            );
          })}
        </div>
        <label className="switch">
          <input type="checkbox" role="switch" checked={everyAgent} onChange={() => setEveryAgent(!everyAgent)} />
          All agents
        </label>
      </div>

      <div className="reach" ref={list.box} onScroll={list.follow}>
        <div
          className="reach-table"
          role="table"
          aria-label="Which agent can use which skill"
          aria-rowcount={shown.length + 1}
          style={{ "--agents": agents.length } as React.CSSProperties}
        >
          <div className="reach-head" role="row" aria-rowindex={1}>
            <span role="columnheader">Skill</span>
            {agents.map((agent) => (
              <span role="columnheader" key={agent.id} data-absent={!agent.found || undefined}>
                <AgentIcon id={agent.id} size={20} />
                {agent.name}
              </span>
            ))}
          </div>
          <div role="rowgroup" style={{ height: shown.length * ROW, position: "relative" }}>
            {shown.slice(list.from, list.to).map((skill, index) => (
              <Row
                key={skill.name}
                skill={skill}
                at={list.from + index}
                agents={agents}
                update={updates?.get(skill.name)}
                chosen={chosen.has(skill.name)}
                selected={selected === skill.name}
                toggle={toggle}
                show={show}
              />
            ))}
          </div>
        </div>
        {shown.length === 0 && <p className="nothing">No skill matches. Try other words or another filter.</p>}
      </div>

      {names.length > 0 && (
        <div className="bulk" role="group" aria-label={`For ${count(names.length, "chosen skill")}`}>
          <b>{names.length} chosen</b>
          {on.length > 0 && (
            <>
              <button disabled={busy} onClick={() => ask({ kind: "update", names: on })}>
                <Icon of={Refresh01Icon} />
                Update
              </button>
              <button disabled={busy} onClick={() => ask({ kind: "disable", names: on })}>
                <Icon of={PauseIcon} />
                Disable
              </button>
            </>
          )}
          {off.length > 0 && (
            <button disabled={busy} onClick={() => ask({ kind: "enable", names: off })}>
              <Icon of={PlayIcon} />
              Enable
            </button>
          )}
          <button disabled={busy} onClick={() => ask({ kind: "remove", names })}>
            <Icon of={Delete02Icon} />
            Remove
          </button>
          <button className="square" aria-label="Clear the choice" onClick={() => setChosen(new Set())}>
            <Icon of={Cancel01Icon} />
          </button>
        </div>
      )}
    </div>
  );
}

interface RowProps {
  skill: SkillRow;
  at: number;
  agents: AgentRow[];
  update?: Update;
  chosen: boolean;
  selected: boolean;
  toggle: (name: string) => void;
  show: (name: string) => void;
}

const Row = memo(function Row({ skill, at, agents, update, chosen, selected, toggle, show }: RowProps) {
  const { name, condition, source, version, neededBy } = skill;
  const wrong = condition === "edited" || condition === "missing";
  const note = CONDITIONS[condition] || (neededBy.length > 0 && `Needed by ${neededBy.join(", ")}`);
  return (
    <div
      className="reach-row"
      role="row"
      aria-rowindex={at + 2}
      data-condition={condition}
      data-selected={selected || undefined}
      style={{ top: at * ROW, height: ROW }}
      onClick={() => show(name)}
    >
      <div role="rowheader" className="skill">
        <input
          type="checkbox"
          aria-label={`Choose ${name}`}
          checked={chosen}
          disabled={condition === "unmanaged"}
          onClick={(event) => event.stopPropagation()}
          onChange={() => toggle(name)}
        />
        <Glyph name={name} source={source} />
        <div>
          <button className="name" aria-expanded={selected} onClick={() => show(name)}>
            {name}
          </button>
          {version && <span className="version">{version}</span>}
          {condition === "disabled" && <span className="tag off">Disabled</span>}
          {update?.ready && <span className="tag new">{update.message}</span>}
          <small data-wrong={wrong || undefined}>
            {wrong && <Icon of={Alert02Icon} size={13} />}
            {[source && !wrong && plainSource(source), note].filter(Boolean).join(", ")}
          </small>
        </div>
      </div>
      {agents.map((agent) => {
        const sees = skill.visibleTo.includes(agent.id);
        const words = sees ? `${agent.name} can use it` : `${agent.name} cannot see it`;
        return (
          <span role="cell" key={agent.id} className={sees ? "spot lit" : "spot"} title={words}>
            <i role="img" aria-label={words} />
          </span>
        );
      })}
    </div>
  );
});

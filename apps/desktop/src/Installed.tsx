import { memo, useState } from "react";
import { count, plainSource } from "./api";
import type { AgentRow, Condition, Overview, Request, SkillRow } from "./bindings";

const CONDITIONS: Record<Condition, string> = {
  fine: "",
  edited: "Edited since it was installed",
  missing: "Files are missing",
  disabled: "Disabled",
  unmanaged: "Not installed by Prowess",
};

interface Props {
  overview: Overview;
  busy: boolean;
  request: (wanted: Request) => void;
  find: () => void;
}

export function Installed({ overview, busy, request, find }: Props) {
  const [filter, setFilter] = useState("");
  const [everyAgent, setEveryAgent] = useState(false);
  const [chosen, setChosen] = useState<ReadonlySet<string>>(new Set());

  const { skills } = overview;
  if (skills.length === 0) {
    return (
      <div className="empty">
        <h1>No skills here yet</h1>
        <p>Find some in a repository or on a website, then choose which agents get them.</p>
        <button className="primary" onClick={find}>
          Find skills
        </button>
      </div>
    );
  }

  const found = overview.agents.filter((agent) => agent.found);
  const agents = everyAgent || found.length === 0 ? overview.agents : found;
  const text = filter.trim().toLowerCase();
  const shown = skills.filter((skill) => `${skill.name} ${skill.source ?? ""}`.toLowerCase().includes(text));
  // A skill that has gone since it was ticked must not be acted on.
  const picked = skills.filter((skill) => chosen.has(skill.name) && skill.condition !== "unmanaged");
  const names = picked.map((skill) => skill.name);
  const off = picked.filter((skill) => skill.condition === "disabled").map((skill) => skill.name);
  const on = names.filter((name) => !off.includes(name));

  const toggle = (name: string) =>
    setChosen((before) => {
      const after = new Set(before);
      if (!after.delete(name)) after.add(name);
      return after;
    });

  return (
    <>
      <div className="tools">
        <input
          type="search"
          aria-label="Filter skills"
          placeholder="Filter by name or source"
          value={filter}
          onChange={(event) => setFilter(event.target.value)}
        />
        <label>
          <input type="checkbox" checked={everyAgent} onChange={() => setEveryAgent(!everyAgent)} />
          Show agents I don't have
        </label>
        <span className="grow" />
        {names.length > 0 ? (
          <div className="actions" role="group" aria-label={`For ${count(names.length, "chosen skill")}`}>
            {on.length > 0 && (
              <button disabled={busy} onClick={() => request({ kind: "update", names: on })}>
                Update
              </button>
            )}
            {off.length > 0 && (
              <button disabled={busy} onClick={() => request({ kind: "enable", names: off })}>
                Enable
              </button>
            )}
            {on.length > 0 && (
              <button disabled={busy} onClick={() => request({ kind: "disable", names: on })}>
                Disable
              </button>
            )}
            <button disabled={busy} onClick={() => request({ kind: "remove", names })}>
              Remove
            </button>
          </div>
        ) : (
          <button disabled={busy} onClick={() => request({ kind: "update", names: [] })}>
            Update all
          </button>
        )}
      </div>

      <table className="reach">
        <thead>
          <tr>
            <th scope="col">{count(shown.length, "skill")}</th>
            {agents.map((agent) => (
              <th scope="col" key={agent.id} data-absent={!agent.found || undefined}>
                {agent.name}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {shown.map((skill) => (
            <Row key={skill.name} skill={skill} agents={agents} chosen={chosen.has(skill.name)} toggle={toggle} />
          ))}
        </tbody>
      </table>
      {shown.length === 0 && <p className="empty">No skill matches “{filter}”.</p>}
    </>
  );
}

interface RowProps {
  skill: SkillRow;
  agents: AgentRow[];
  chosen: boolean;
  toggle: (name: string) => void;
}

const Row = memo(
  function Row({ skill, agents, chosen, toggle }: RowProps) {
    const { name, condition, neededBy, source, version } = skill;
    const notes = [CONDITIONS[condition], neededBy.length > 0 && `Needed by ${neededBy.join(", ")}`];
    return (
      <tr data-condition={condition}>
        <th scope="row">
          <label>
            <input
              type="checkbox"
              checked={chosen}
              disabled={condition === "unmanaged"}
              onChange={() => toggle(name)}
            />
            <span>
              <b>{name}</b> {version && <span className="soft">{version}</span>}
              {source && <small>{plainSource(source)}</small>}
              {notes.filter(Boolean).map((note) => (
                <small className="note" key={String(note)}>
                  {note}
                </small>
              ))}
            </span>
          </label>
        </th>
        {agents.map((agent) => {
          const sees = skill.visibleTo.includes(agent.id);
          return (
            <td key={agent.id}>
              <i
                className={sees ? "dot on" : "dot"}
                role="img"
                aria-label={sees ? `${agent.name} can use it` : `${agent.name} cannot see it`}
                title={sees ? `${agent.name} can use ${name}` : `${agent.name} cannot see ${name}`}
              />
            </td>
          );
        })}
      </tr>
    );
  },
  (a, b) => a.skill === b.skill && a.chosen === b.chosen && a.agents.length === b.agents.length,
);

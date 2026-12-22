import {
  Cancel01Icon,
  Delete02Icon,
  File01Icon,
  PackageReceiveIcon,
  PauseIcon,
  PlayIcon,
  Refresh01Icon,
  ShieldCheckIcon,
} from "@hugeicons/core-free-icons";
import { useEffect, useState } from "react";
import { api, type Ask, count, plainSource } from "../api";
import type { AgentRow, Details, SkillRow, Update } from "../bindings";
import { Dialog } from "./Dialog";
import { Findings } from "./Findings";
import { Glyph } from "./Glyph";
import { AgentIcon, Icon } from "./Icon";

interface Props {
  skill: SkillRow;
  agents: AgentRow[];
  update?: Update;
  busy: boolean;
  ask: Ask;
  close: () => void;
}

const size = (bytes: number) => (bytes < 1024 ? `${bytes} B` : `${Math.ceil(bytes / 1024).toLocaleString()} KB`);

export function SkillPanel({ skill, agents, update, busy, ask, close }: Props) {
  const { name, condition } = skill;
  const [details, setDetails] = useState<Details>();
  const [problem, setProblem] = useState<string>();
  const [file, setFile] = useState<{ path: string; text: string }>();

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

  const open = (path: string) =>
    api.readFile(name, path).then(
      (text) => setFile({ path, text }),
      (error) => setFile({ path, text: `Cannot be shown: ${error}` }),
    );

  const names = [name];
  const sees = agents.filter((agent) => skill.visibleTo.includes(agent.id));
  return (
    <aside className="panel" aria-label={`About ${name}`}>
      <button className="ghost square panel-close" aria-label="Close details" onClick={close}>
        <Icon of={Cancel01Icon} />
      </button>
      <div className="panel-head">
        <Glyph name={name} source={skill.source} size={56} />
        <h2>{name}</h2>
        <p className="soft">
          {skill.source ? plainSource(skill.source) : "Not installed by Prowess"}
          {skill.version && <span className="version">{skill.version}</span>}
        </p>
      </div>

      <div className="panel-actions">
        {condition === "unmanaged" ? (
          <button className="primary" disabled={busy} onClick={() => ask({ kind: "adopt", names })}>
            <Icon of={PackageReceiveIcon} />
            Take over
          </button>
        ) : (
          <>
            {condition === "disabled" ? (
              <button className="primary" disabled={busy} onClick={() => ask({ kind: "enable", names })}>
                <Icon of={PlayIcon} />
                Enable
              </button>
            ) : (
              <>
                <button
                  className={update?.ready ? "primary" : undefined}
                  disabled={busy}
                  onClick={() => ask({ kind: "update", names })}
                >
                  <Icon of={Refresh01Icon} />
                  Update
                </button>
                <button disabled={busy} onClick={() => ask({ kind: "disable", names })}>
                  <Icon of={PauseIcon} />
                  Disable
                </button>
              </>
            )}
            <button className="danger" disabled={busy} onClick={() => ask({ kind: "remove", names })}>
              <Icon of={Delete02Icon} />
              Remove
            </button>
          </>
        )}
      </div>
      {condition === "unmanaged" && (
        <p className="soft">
          Something else put this here. If Prowess finds where it came from, it can keep it up to date from now on.
        </p>
      )}
      {update && <p className="hint">{update.message}</p>}
      {problem && <p className="hint bad">{problem}</p>}
      {details?.description && <p className="description">{details.description}</p>}

      <h3>Who can use it</h3>
      {sees.length > 0 ? (
        <ul className="agent-tags lit">
          {sees.map((agent) => (
            <li key={agent.id}>
              <AgentIcon id={agent.id} size={15} />
              {agent.name}
            </li>
          ))}
        </ul>
      ) : (
        <p className="soft">No agent sees it at the moment.</p>
      )}
      {skill.neededBy.length > 0 && <p>Needed by {skill.neededBy.join(", ")}</p>}

      {details && (
        <>
          {details.folder && (
            <>
              <h3>Safety check</h3>
              {details.findings.length > 0 ? (
                <Findings of={details.findings} label="Findings" />
              ) : (
                <p className="clear">
                  <Icon of={ShieldCheckIcon} />
                  No known danger signs. That does not prove it is safe.
                </p>
              )}
            </>
          )}
          {details.files.length > 0 && (
            <>
              <h3>{count(details.files.length, "file")}</h3>
              <ul className="files">
                {details.files.map((entry) => (
                  <li key={entry.path}>
                    <button onClick={() => void open(entry.path)}>
                      <Icon of={File01Icon} size={16} />
                      <span>{entry.path}</span>
                      <small>{size(entry.bytes)}</small>
                    </button>
                  </li>
                ))}
              </ul>
            </>
          )}
          <Facts details={details} />
        </>
      )}
      {file && (
        <Dialog wide title={file.path} close={() => setFile(undefined)}>
          {() => (
            <pre className="file" tabIndex={0}>
              {file.text}
            </pre>
          )}
        </Dialog>
      )}
    </aside>
  );
}

function Facts({ details }: { details: Details }) {
  const facts = [
    ["Follows", details.follows],
    ["Commit", details.commit],
    ["Licence", details.license],
    ["Requires", details.requires],
    ["Allowed tools", details.allowedTools],
    ["Folder", details.folder],
  ].filter(([, value]) => value);
  if (facts.length === 0) return null;
  return (
    <>
      <h3>Details</h3>
      <dl>
        {facts.map(([label, value]) => (
          <div key={label}>
            <dt>{label}</dt>
            <dd>{value}</dd>
          </div>
        ))}
      </dl>
    </>
  );
}

import { Alert02Icon, ShieldBanIcon } from "@hugeicons/core-free-icons";
import type { IconSvgElement } from "@hugeicons/react";
import { useState } from "react";
import { count, plainSource } from "../api";
import type { AgentRow, ItemView, PlanView } from "../bindings";
import { Dialog } from "./Dialog";
import { Findings } from "./Findings";
import { Glyph } from "./Glyph";
import { AgentIcon, Icon } from "./Icon";

const VERBS: Record<string, string> = {
  install: "Install",
  update: "Update",
  repair: "Complete",
  remove: "Remove",
  disable: "Disable",
  enable: "Enable",
  restore: "Restore",
  adopt: "Take over",
};

interface Props {
  plan: PlanView;
  agents: AgentRow[];
  apply: (allowCritical: boolean) => void;
  cancel: () => void;
}

export function PlanReview({ plan, agents, apply, cancel }: Props) {
  const [accepted, setAccepted] = useState(false);
  const actions = new Set(plan.items.map((item) => item.action));
  const verb = actions.size === 1 ? (VERBS[[...actions][0]!] ?? "Change") : "Change";
  const allowed = plan.items.length > 0 && plan.refused.length === 0;
  const removes = verb === "Remove";

  return (
    <Dialog title={allowed ? "Review the changes" : "Nothing can be changed"} close={cancel}>
      {(leave) => (
        <>
          <div className="plan">
            <Notice icon={ShieldBanIcon} title="Your policy does not allow this" lines={plan.refused} bad />
            <Notice icon={Alert02Icon} title="Left alone" lines={plan.skipped} />
            {plan.items.map((item) => (
              <Item key={item.name} item={item} agents={agents} />
            ))}
          </div>
          {allowed && plan.critical.length > 0 && (
            <label className="consent">
              <input type="checkbox" checked={accepted} onChange={() => setAccepted(!accepted)} />I have read the
              critical findings in {plan.critical.join(", ")} and want this anyway
            </label>
          )}
          <footer>
            <span className="soft">{allowed && "Nothing changes until you confirm."}</span>
            <button onClick={leave}>{allowed ? "Cancel" : "Back"}</button>
            {allowed && (
              <button
                className={removes ? "primary danger" : "primary"}
                disabled={plan.critical.length > 0 && !accepted}
                onClick={() => apply(accepted)}
              >
                {verb} {count(plan.items.length, "skill")}
              </button>
            )}
          </footer>
        </>
      )}
    </Dialog>
  );
}

function Notice({ icon, title, lines, bad }: { icon: IconSvgElement; title: string; lines: string[]; bad?: boolean }) {
  if (lines.length === 0) return null;
  return (
    <section className="notice" data-bad={bad || undefined}>
      <Icon of={icon} size={20} />
      <div>
        <h3>{title}</h3>
        <ul>
          {lines.map((line) => (
            <li key={line}>{line}</li>
          ))}
        </ul>
      </div>
    </section>
  );
}

function Item({ item, agents }: { item: ItemView; agents: AgentRow[] }) {
  const files = [
    ...item.added.map((file) => ["added", file] as const),
    ...item.changed.map((file) => ["changed", file] as const),
    ...item.removed.map((file) => ["removed", file] as const),
  ];
  const moved = item.from && item.to && item.from !== item.to;
  return (
    <section className="plan-item">
      <Glyph name={item.name} source={item.source} size={40} />
      <div>
        <h3>
          {VERBS[item.action] ?? item.action} {item.name}
          <span className="version">{moved ? `${item.from} to ${item.to}` : (item.to ?? item.from)}</span>
        </h3>
        {item.source && <p className="soft">From {plainSource(item.source)}</p>}
        {item.neededBy.length > 0 && <p>Needed by {item.neededBy.join(", ")}</p>}
        {item.agents.length > 0 && (
          <ul className="agent-tags" aria-label="For">
            {item.agents.map((id) => (
              <li key={id}>
                <AgentIcon id={id} size={15} />
                {agents.find((agent) => agent.id === id)?.name ?? id}
              </li>
            ))}
          </ul>
        )}
        {item.folders.map((folder) => (
          <code className="path" key={folder}>
            {folder}/{item.name}
          </code>
        ))}
        {item.action === "update" && files.length > 0 && (
          <details>
            <summary>{count(files.length, "file")} differ</summary>
            <ul className="changed-files">
              {files.map(([kind, file]) => (
                <li key={file} data-kind={kind}>
                  <code>{file}</code> <small>{kind}</small>
                </li>
              ))}
            </ul>
          </details>
        )}
        {item.findings.length > 0 && <Findings of={item.findings} label={`Findings in ${item.name}`} />}
        {item.action === "install" && item.findings.length === 0 && (
          <p className="soft">No known danger signs. That does not prove it is safe.</p>
        )}
      </div>
    </section>
  );
}

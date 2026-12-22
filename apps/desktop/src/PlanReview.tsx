import { useEffect, useRef, useState } from "react";
import { count, plainSource } from "./api";
import type { AgentRow, ItemView, PlanView } from "./bindings";

const VERBS: Record<string, string> = {
  install: "Install",
  update: "Update",
  repair: "Complete",
  remove: "Remove",
  disable: "Disable",
  enable: "Enable",
  restore: "Restore",
};

interface Props {
  plan: PlanView;
  agents: AgentRow[];
  apply: (allowCritical: boolean) => void;
  cancel: () => void;
}

export function PlanReview({ plan, agents, apply, cancel }: Props) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [accepted, setAccepted] = useState(false);
  useEffect(() => dialog.current?.showModal(), []);

  const actions = new Set(plan.items.map((item) => item.action));
  const verb = actions.size === 1 ? (VERBS[[...actions][0]!] ?? "Change") : "Change";
  const allowed = plan.items.length > 0 && plan.refused.length === 0;
  const names = (ids: string[]) => ids.map((id) => agents.find((agent) => agent.id === id)?.name ?? id).join(", ");

  return (
    <dialog ref={dialog} aria-labelledby="plan-title" onClose={cancel}>
      <h1 id="plan-title">{plan.items.length > 0 ? "This is what will change" : "Nothing can be changed"}</h1>
      <div className="plan">
        <Block title="Your policy does not allow this" lines={plan.refused} />
        <Block title="Left alone" lines={plan.skipped} />
        {plan.items.map((item) => (
          <Item key={item.name} item={item} names={names} />
        ))}
      </div>
      {allowed && plan.critical.length > 0 && (
        <label className="danger">
          <input type="checkbox" checked={accepted} onChange={() => setAccepted(!accepted)} />
          I have read the critical findings in {plan.critical.join(", ")} and want this anyway
        </label>
      )}
      <footer>
        <button onClick={() => dialog.current?.close()}>{allowed ? "Cancel" : "Close"}</button>
        {allowed && (
          <button
            className="primary"
            disabled={plan.critical.length > 0 && !accepted}
            onClick={() => apply(accepted)}
          >
            {verb} {count(plan.items.length, "skill")}
          </button>
        )}
      </footer>
    </dialog>
  );
}

function Block({ title, lines }: { title: string; lines: string[] }) {
  if (lines.length === 0) return null;
  return (
    <section className="danger">
      <h2>{title}</h2>
      <ul>
        {lines.map((line) => (
          <li key={line}>{line}</li>
        ))}
      </ul>
    </section>
  );
}

function Item({ item, names }: { item: ItemView; names: (ids: string[]) => string }) {
  const files = [
    ...item.added.map((file) => ["added", file] as const),
    ...item.changed.map((file) => ["changed", file] as const),
    ...item.removed.map((file) => ["removed", file] as const),
  ];
  const version = item.from && item.to && item.from !== item.to ? `${item.from} to ${item.to}` : (item.to ?? item.from);
  return (
    <section>
      <h2>
        {VERBS[item.action] ?? item.action} {item.name} {version && <span className="soft">{version}</span>}
      </h2>
      <dl>
        {item.source && (
          <>
            <dt>From</dt>
            <dd>{plainSource(item.source)}</dd>
          </>
        )}
        {item.agents.length > 0 && (
          <>
            <dt>For</dt>
            <dd>{names(item.agents)}</dd>
          </>
        )}
        {item.neededBy.length > 0 && (
          <>
            <dt>Needed by</dt>
            <dd>{item.neededBy.join(", ")}</dd>
          </>
        )}
        {item.folders.length > 0 && (
          <>
            <dt>In</dt>
            <dd>{item.folders.map((folder) => `${folder}/${item.name}`).join(", ")}</dd>
          </>
        )}
      </dl>
      {item.action === "update" && files.length > 0 && (
        <details>
          <summary>{count(files.length, "file")} differ</summary>
          <ul className="files">
            {files.map(([kind, file]) => (
              <li key={file}>
                {file} <span className="soft">{kind}</span>
              </li>
            ))}
          </ul>
        </details>
      )}
      {item.findings.length > 0 && (
        <ul className="findings" aria-label={`Findings in ${item.name}`}>
          {item.findings.map((finding, index) => (
            <li key={index} data-severity={finding.severity}>
              <b>{finding.severity}</b>
              <div>
                {finding.title} <small>{finding.place}</small>
                <code>{finding.evidence}</code>
                <small>{finding.advice}</small>
              </div>
            </li>
          ))}
        </ul>
      )}
      {item.action === "install" && item.findings.length === 0 && (
        <p className="soft">No known danger signs. That does not prove it is safe.</p>
      )}
    </section>
  );
}

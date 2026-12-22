import { Alert02Icon } from "@hugeicons/core-free-icons";
import { useState } from "react";
import type { AgentRow, ServerPlanView } from "../bindings";
import { Dialog } from "./Dialog";
import { Findings } from "./Findings";
import { AgentIcon } from "./Icon";
import { Notice } from "./Notice";
import { ServerWhat } from "./ServerWhat";
import { suggested, Together } from "./Together";

const VERBS: Record<string, string> = {
  add: "Add",
  replace: "Replace",
  remove: "Remove",
  enable: "Turn on",
  disable: "Turn off",
};

interface Props {
  plan: ServerPlanView;
  agents: AgentRow[];
  apply: (allowCritical: boolean, also: string[]) => void;
  cancel: () => void;
}

export function ServerPlan({ plan, agents, apply, cancel }: Props) {
  const [accepted, setAccepted] = useState(false);
  const [also, setAlso] = useState<ReadonlySet<string>>(() => suggested(plan.related));
  const kinds = new Set(plan.steps.map((step) => step.kind));
  const verb = kinds.size === 1 ? VERBS[[...kinds][0]!]! : "Change";
  const allowed = plan.steps.length > 0;
  const unset = plan.unset.length > 0 && [`Set ${plan.unset.join(", ")} before you start the agent.`];
  return (
    <Dialog title={allowed ? `${verb} ${plan.name}` : "Nothing to change"} close={cancel}>
      {(leave) => (
        <>
          <div className="plan server-plan">
            {!allowed && plan.skipped.length === 0 && <p>These agents have it like this already.</p>}
            <Notice icon={Alert02Icon} title="Left alone" lines={plan.skipped} />
            {allowed && plan.what && (
              <section>
                <h3>{plan.local ? "The agents will run this program" : "The agents will connect to"}</h3>
                <ServerWhat what={plan.what} values={plan.values} />
                {plan.findings.length > 0 ? (
                  <Findings of={plan.findings} label={`Findings in ${plan.name}`} />
                ) : (
                  <p className="soft">
                    No known danger signs. That does not prove it is safe: {plan.local ? "the program can do whatever you can do on this computer." : "it gets what the agent sends to it."}
                  </p>
                )}
              </section>
            )}
            {allowed && <Notice icon={Alert02Icon} title="Before you use it" lines={[...(unset || []), ...plan.notes]} />}
            {allowed && <Together of={plan.related} what="skill" agents={agents} chosen={also} choose={setAlso} />}
            {allowed && (
              <section>
                <h3>Files that change</h3>
                <ul className="server-steps">
                  {plan.steps.map((step) => (
                    <li key={step.path + step.agents.join()}>
                      <span className="step-agents">
                        {step.agents.map((id) => (
                          <span key={id}>
                            <AgentIcon id={id} size={16} />
                            {agents.find((agent) => agent.id === id)?.name ?? id}
                          </span>
                        ))}
                        {step.kind === "replace" && <span className="tag warn">Replaces its own</span>}
                      </span>
                      <code className="path">{step.path}</code>
                    </li>
                  ))}
                </ul>
              </section>
            )}
          </div>
          {allowed && plan.critical && (
            <label className="consent">
              <input type="checkbox" checked={accepted} onChange={() => setAccepted(!accepted)} />I have read the
              critical finding and want this anyway
            </label>
          )}
          <footer>
            <span className="soft">{allowed && "Everything else in these files stays as it is."}</span>
            <button onClick={leave}>{allowed ? "Cancel" : "Back"}</button>
            {allowed && (
              <button
                className={verb === "Remove" ? "primary danger" : "primary"}
                disabled={plan.critical && !accepted}
                onClick={() => apply(accepted, [...also])}
              >
                {verb}
              </button>
            )}
          </footer>
        </>
      )}
    </Dialog>
  );
}

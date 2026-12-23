// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Alert02Icon, File02Icon, Folder01Icon, Key01Icon } from "@hugeicons/core-free-icons";
import { type ReactNode, useState } from "react";
import { api, count, type Run } from "../api";
import type { SetupPlanView, SetupSaved } from "../bindings";
import { Dialog } from "./Dialog";
import { Icon } from "./Icon";
import { Notice } from "./Notice";

interface Props {
  run: Run;
  busy: boolean;
  /** Reads everything again. */
  changed: () => Promise<void>;
  children: (save: () => void, load: () => void) => ReactNode;
}

/** Saves what the account has, and loads it on another computer. */
export function Setup({ run, busy, changed, children }: Props) {
  const [saved, setSaved] = useState<SetupSaved>();
  const [asking, setAsking] = useState(false);
  const [plan, setPlan] = useState<SetupPlanView>();
  const save = () => void run("Saving your setup", async () => setSaved((await api.saveSetup()) ?? undefined));
  const look = (read: () => Promise<SetupPlanView | null>) => {
    setAsking(false);
    void run("Working out what is not here yet", async () => setPlan((await read()) ?? undefined), true);
  };
  const load = (allowCritical: boolean) => {
    if (!plan) return;
    setPlan(undefined);
    void run("Loading the setup", async () => {
      try {
        await api.loadSetup(plan.id, allowCritical);
      } finally {
        await changed();
      }
      return "Done. Agents notice it when they start again.";
    });
  };
  return (
    <>
      {children(save, () => setAsking(true))}
      {saved && <Saved saved={saved} close={() => setSaved(undefined)} />}
      {asking && <From busy={busy} look={look} close={() => setAsking(false)} />}
      {plan && (
        <Loads
          plan={plan}
          load={load}
          cancel={() => {
            setPlan(undefined);
            void api.discard();
          }}
        />
      )}
    </>
  );
}

export function Saved({ saved, title = "Your setup is saved", close }: { saved: SetupSaved; title?: string; close: () => void }) {
  const { path, skills, servers, plugins, sets, instructions, own, keys, left } = saved;
  const parts = [
    count(skills, "skill"),
    count(servers, "MCP server"),
    count(plugins, "plugin"),
    count(sets, "set"),
    ...(instructions.length > 0 ? [count(instructions.length, "file") + " with instructions"] : []),
  ];
  return (
    <Dialog title={title} close={close}>
      {(leave) => (
        <>
          <div className="plan set-plan">
            <p>{parts.join(", ")}.</p>
            <p className="soft path">{path}</p>
            <Notice
              icon={Key01Icon}
              title="Keys are not in it. On the other computer, set these"
              lines={keys.map(([server, variable]) => `${variable}, for ${server}`)}
            />
            <Notice icon={Alert02Icon} title="Not in it" lines={left} />
            {(own.length > 0 || instructions.length > 0) && (
              <p className="soft">
                Skills that exist only here and your instructions are in it as they are. Look through them before you give the file to
                somebody.
              </p>
            )}
          </div>
          <footer>
            <span className="soft">Choose Load in the settings of the other computer.</span>
            <button className="primary" onClick={leave}>
              Done
            </button>
          </footer>
        </>
      )}
    </Dialog>
  );
}

function From({ busy, look, close }: { busy: boolean; look: (read: () => Promise<SetupPlanView | null>) => void; close: () => void }) {
  const [address, setAddress] = useState("");
  return (
    <Dialog title="Load a setup" close={close}>
      {() => (
        <>
          <p className="report-note">You see what will be added before anything is. What is on this computer stays as it is.</p>
          <div className="setup-from">
            <button disabled={busy} onClick={() => look(api.setupFile)}>
              <Icon of={File02Icon} />
              Choose a file
            </button>
            <button disabled={busy} onClick={() => look(api.setupFolder)}>
              <Icon of={Folder01Icon} />
              Choose a folder
            </button>
          </div>
          <form
            className="setup-address"
            onSubmit={(event) => {
              event.preventDefault();
              if (address.trim()) look(() => api.setupAt(address.trim()));
            }}
          >
            <label>
              Or a repository
              <input value={address} placeholder="you/my-setup" spellCheck={false} onChange={(event) => setAddress(event.target.value)} />
            </label>
            <button className="primary" disabled={busy || !address.trim()}>
              Look
            </button>
          </form>
        </>
      )}
    </Dialog>
  );
}

function Loads({ plan, load, cancel }: { plan: SetupPlanView; load: (allowCritical: boolean) => void; cancel: () => void }) {
  const [accepted, setAccepted] = useState(false);
  const groups: [string, string[]][] = [
    ["Skills", plan.skills],
    ["Plugins", plan.plugins],
    ["Sets", plan.sets],
    ["Instructions", plan.instructions],
  ];
  const any = plan.servers.length > 0 || groups.some(([, names]) => names.length > 0);
  return (
    <Dialog wide title={any ? "What will be added" : "Nothing to add"} close={cancel}>
      {(leave) => (
        <>
          <div className="plan set-plan setup-plan">
            <Notice icon={Alert02Icon} title="Critical danger signs" lines={plan.critical} bad />
            {groups.map(([title, names]) =>
              names.length === 0 ? null : (
                <section key={title}>
                  <h3>{title}</h3>
                  <ul className="members">
                    {names.map((name) => (
                      <li key={name}>{name}</li>
                    ))}
                  </ul>
                </section>
              ),
            )}
            {plan.servers.length > 0 && (
              <section>
                <h3>MCP servers</h3>
                <dl className="setup-servers">
                  {plan.servers.map((server) => (
                    <div key={`${server.name} ${server.shown}`}>
                      <dt>{server.name}</dt>
                      <dd>
                        <code>{server.shown}</code>
                      </dd>
                    </div>
                  ))}
                </dl>
              </section>
            )}
            <Notice icon={Key01Icon} title="Set these variables before you start your agents" lines={plan.unset} />
            <Notice icon={Alert02Icon} title="Left out" lines={plan.left} />
            {plan.off.length > 0 && <p className="soft">Stays turned off, as it was: {plan.off.join(", ")}.</p>}
            {plan.absent.length > 0 && <p className="soft">Not on this computer: {plan.absent.join(", ")}. Load it again once you have them.</p>}
            {plan.here > 0 && <p className="soft">{plan.here} more {plan.here === 1 ? "is" : "are"} here already.</p>}
          </div>
          {plan.critical.length > 0 && (
            <label className="consent">
              <input type="checkbox" checked={accepted} onChange={() => setAccepted(!accepted)} />I know what these are and want them anyway
            </label>
          )}
          <footer>
            <span className="soft">{any && "Nothing that is here is replaced."}</span>
            <button onClick={leave}>{any ? "Cancel" : "Back"}</button>
            {any && (
              <button className="primary" disabled={plan.critical.length > 0 && !accepted} onClick={() => load(accepted)}>
                Add all
              </button>
            )}
          </footer>
        </>
      )}
    </Dialog>
  );
}

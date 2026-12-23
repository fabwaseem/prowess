// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { type ReactNode, useId, useState } from "react";
import { api, type Run } from "../api";
import { Dialog } from "../parts/Dialog";
import { SafeKeys } from "../parts/SafeKeys";
import { Setup } from "../parts/Setup";
import type { Adoption } from "../useAdoption";
import type { Updates } from "../useUpdates";
import { applyTheme, savedTheme, type Theme } from "../theme";

/** The system has either, so its picture is half of each. */
const THEMES = [
  { id: "system", name: "System", looks: ["light", "dark"] },
  { id: "light", name: "Light", looks: ["light"] },
  { id: "dark", name: "Dark", looks: ["dark"] },
] as const;

interface Props {
  run: Run;
  busy: boolean;
  /** Reads everything again. */
  changed: () => Promise<void>;
  updates: Updates;
  showNew: () => void;
  adoption: Adoption;
}

export function Settings({ run, busy, changed, updates, showNew, adoption }: Props) {
  const { info, ready, auto, setAuto, look } = updates;
  const [report, setReport] = useState<string>();
  const [licences, setLicences] = useState<string>();
  const [theme, setTheme] = useState<Theme>(savedTheme);
  const lookNow = () =>
    run("Looking for a new version", async () =>
      (await look()) ? "A new version is ready." : "You have the newest version.",
    );
  return (
    <div className="page settings">
      <div className="page-head">
        <h1>Settings</h1>
      </div>

      <Group title="Appearance">
        <Setting title="Theme" text="System changes together with your computer.">
          <fieldset className="themes" aria-label="Theme">
            {THEMES.map(({ id, name, looks }) => (
              <label key={id}>
                <input
                  type="radio"
                  name="theme"
                  checked={theme === id}
                  onChange={() => {
                    setTheme(id);
                    applyTheme(id);
                  }}
                />
                <span className="theme-picture" aria-hidden="true">
                  {looks.map((one) => (
                    <span key={one} className={one}>
                      <i />
                      <i />
                      <i />
                    </span>
                  ))}
                </span>
                {name}
              </label>
            ))}
          </fieldset>
        </Setting>
      </Group>

      {info && (
        <Group title="Updates">
          <Setting
            title={`Prowess ${info.version}`}
            text={
              !info.updates
                ? "It was built from source, so it does not update itself."
                : ready
                  ? `Version ${ready.version} is ready to install.`
                  : "You decide when a new version is installed."
            }
          >
            {info.updates &&
              (ready ? (
                <button className="primary" onClick={showNew}>
                  See what is new
                </button>
              ) : (
                <button disabled={busy} onClick={lookNow}>
                  Check now
                </button>
              ))}
          </Setting>
          {info.updates && (
            <Switch
              title="Download new versions automatically"
              text="Asks GitHub once a day."
              on={auto}
              set={setAuto}
            />
          )}
        </Group>
      )}

      <Group title="Skills">
        <Switch
          title="Manage skills from other tools"
          text="Finds where a skill came from, so that you can update it or turn it off here. Its files do not change."
          on={adoption.auto}
          set={adoption.setAuto}
        />
      </Group>

      <Group title="Another computer">
        <Setup run={run} busy={busy} changed={changed}>
          {(save, load) => (
            <Setting
              title="Take your setup with you"
              text="Skills, MCP servers, plugins, sets and your own instructions, in one file. Keys are never in it."
            >
              <div className="setting-tools">
                <button disabled={busy} onClick={save}>
                  Save
                </button>
                <button disabled={busy} onClick={load}>
                  Load
                </button>
              </div>
            </Setting>
          )}
        </Setup>
      </Group>

      <SafeKeys run={run} busy={busy}>
        {(list) => (
          <Group title="Keys in the system's safe">
            <Setting title="Keys of MCP servers" text="A server that uses one of these stops working when you delete it." />
            {list}
          </Group>
        )}
      </SafeKeys>

      <Group title="Privacy and safety">
        <Setting title="You confirm every change" text="Skills, MCP servers and plugins change only after you have seen what will happen." />
        <Setting title="Skills are never run" text="Prowess reads what is in a skill, and runs none of it." />
        <Setting
          title="What goes online"
          text="Opening a source, installing, looking for updates, and asking whether servers are still maintained. The lists under Discover are files that are the same for everybody."
        />
      </Group>

      <Group title="About">
        <Setting title="Report a problem" text="Something does not work? Say so on GitHub, with a few facts about this computer that you see first.">
          <button disabled={busy} onClick={() => run("Collecting the facts", async () => setReport(await api.report()))}>
            Report
          </button>
        </Setting>
        <Setting title="Free and open source" text="© 2026 Waseem Anjum, under the GNU AGPL-3.0 and without any warranty. The source is at github.com/fabwaseem/prowess. Built on the work of many others.">
          <button onClick={() => run("Reading the licences", async () => setLicences(await api.licences()))}>
            Show licences
          </button>
        </Setting>
      </Group>

      {report !== undefined && (
        <Dialog wide title="Report a problem" close={() => setReport(undefined)}>
          {(close) => (
            <>
              <p className="report-note">This helps to find the cause. It has no names of skills, servers or plugins in it, no folders and no accounts.</p>
              <pre className="licences" tabIndex={0}>
                {report}
              </pre>
              <footer>
                <span className="soft">Nothing is sent. You paste it into the form.</span>
                <button onClick={close}>Cancel</button>
                <button
                  className="primary"
                  onClick={() => {
                    close();
                    void run("Opening the form", async () => {
                      await navigator.clipboard.writeText(report);
                      await api.openBugForm();
                      return "Copied. Paste it into the form.";
                    });
                  }}
                >
                  Copy and open the form
                </button>
              </footer>
            </>
          )}
        </Dialog>
      )}

      {licences !== undefined && (
        <Dialog wide title="Licences" close={() => setLicences(undefined)}>
          {() => (
            <pre className="licences" tabIndex={0}>
              {licences}
            </pre>
          )}
        </Dialog>
      )}
    </div>
  );
}

function Group({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="setting-group">
      <h2>{title}</h2>
      <div>{children}</div>
    </section>
  );
}

/** What it is on the left, and what to do about it on the right. */
function Setting({ title, text, children }: { title: string; text: string; children?: ReactNode }) {
  return (
    <div className="setting">
      <div>
        <h3>{title}</h3>
        <p>{text}</p>
      </div>
      {children}
    </div>
  );
}

/** The whole line can be pressed. */
function Switch({ title, text, on, set }: { title: string; text: string; on: boolean; set: (on: boolean) => void }) {
  const about = useId();
  return (
    <label className="setting switch">
      <span>
        <b>{title}</b>
        <small id={about}>{text}</small>
      </span>
      <input type="checkbox" role="switch" aria-label={title} aria-describedby={about} checked={on} onChange={() => set(!on)} />
    </label>
  );
}

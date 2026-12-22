import { ComputerIcon, Moon02Icon, Sun03Icon } from "@hugeicons/core-free-icons";
import { useState } from "react";
import { api, type Run } from "../api";
import { Dialog } from "../parts/Dialog";
import { Icon } from "../parts/Icon";
import type { Adoption } from "../useAdoption";
import type { Updates } from "../useUpdates";
import { applyTheme, savedTheme, type Theme } from "../theme";

const THEMES = [
  { id: "system", name: "Like the system", icon: ComputerIcon },
  { id: "light", name: "Light", icon: Sun03Icon },
  { id: "dark", name: "Dark", icon: Moon02Icon },
] as const;

interface Props {
  run: Run;
  busy: boolean;
  updates: Updates;
  showNew: () => void;
  adoption: Adoption;
}

export function Settings({ run, busy, updates, showNew, adoption }: Props) {
  const { info, ready, auto, setAuto, look } = updates;
  const [licences, setLicences] = useState<string>();
  const [theme, setTheme] = useState<Theme>(savedTheme);
  return (
    <div className="page">
      <div className="page-head">
        <h1>Settings</h1>
      </div>
      <fieldset className="themes">
        <legend>Appearance</legend>
        {THEMES.map(({ id, name, icon }) => (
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
            <span className={`theme-picture ${id}`} aria-hidden="true">
              <i />
              <i />
              <i />
            </span>
            <span className="theme-name">
              <Icon of={icon} />
              {name}
            </span>
          </label>
        ))}
      </fieldset>
      {info && (
        <section className="promises">
          <h2>Updates</h2>
          <p>
            This is Prowess {info.version}.
            {!info.updates && " It was built from source, so it does not update itself."}
          </p>
          {info.updates && (
            <>
              <label className="switch">
                <input type="checkbox" role="switch" checked={auto} onChange={() => setAuto(!auto)} />
                Download new versions by itself
              </label>
              <p className="soft">It asks GitHub once a day. You decide when one is installed.</p>
              {ready ? (
                <button className="primary" onClick={showNew}>
                  See what is new in {ready.version}
                </button>
              ) : (
                <button
                  disabled={busy}
                  onClick={() =>
                    run("Looking for a new version", async () =>
                      (await look()) ? "A new version is ready." : "You have the newest version.",
                    )
                  }
                >
                  Look for one now
                </button>
              )}
            </>
          )}
        </section>
      )}
      <section className="promises">
        <h2>Skills from other tools</h2>
        <label className="switch">
          <input type="checkbox" role="switch" checked={adoption.auto} onChange={() => adoption.setAuto(!adoption.auto)} />
          Look after them by itself
        </label>
        <p className="soft">
          When a skill is exactly what its source has, Prowess notes that source, so that you can update the skill and
          turn it off. The files of the skill do not change.
        </p>
      </section>
      <section className="promises">
        <h2>What Prowess does with your files</h2>
        <ul>
          <li>It changes no skill and no server before you have confirmed the list of changes.</li>
          <li>It never runs anything a skill contains.</li>
          <li>It goes online when you open a source, install, or look for updates. It also gets the list of popular skills, one file that is the same for everybody. Looking after skills from other tools and looking for new versions of Prowess need the network too, and both can be turned off.</li>
        </ul>
      </section>
      <section className="promises">
        <h2>Open source</h2>
        <p>Prowess is free software under the MIT licence, and built on the work of many others.</p>
        <button onClick={() => run("Reading the licences", async () => setLicences(await api.licences()))}>
          Show their licences
        </button>
      </section>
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

// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useState } from "react";
import { api, type Run } from "../api";
import type { ServerHolder } from "../bindings";
import { Dialog } from "./Dialog";

interface Props {
  name: string;
  copies: ServerHolder[];
  busy: boolean;
  run: Run;
  changed: () => Promise<void>;
}

const all = (names: string[][]) => [...new Set(names.flat())];

/** Where the keys of a server are, and a button to move them. */
export function ServerKeys({ name, copies, busy, run, changed }: Props) {
  const [asking, setAsking] = useState(false);
  const open = all(copies.map((copy) => copy.openKeys));
  const safe = all(copies.map((copy) => copy.safeKeys));
  const back = open.length === 0;
  const names = back ? safe : open;
  if (names.length === 0) return null;
  const title = back ? "Write the keys into the files again?" : "Move the keys into the system's safe?";
  const move = (close: () => void) => {
    close();
    void run("Moving the keys", async () => {
      await api.moveKeys(name, back);
      await changed();
      return "Done. Agents notice it when they start again.";
    });
  };
  return (
    <>
      <div className={back ? "hint keys" : "hint warn keys"} role="note">
        <span>
          <code>{names.join(", ")}</code> {back ? "is in the system's safe." : "is in the agent's file as plain text."}
        </span>
        <button disabled={busy} onClick={() => setAsking(true)}>
          {back ? "Write into the file" : "Move to the system's safe"}
        </button>
      </div>
      {asking && (
        <Dialog title={title} close={() => setAsking(false)}>
          {(close) => (
            <>
              <div className="plan">
                <ul className="plain">
                  {copies
                    .filter((copy) => (back ? copy.safeKeys : copy.openKeys).length > 0)
                    .map((copy) => (
                      <li key={copy.agent + copy.path}>
                        <code>{copy.path}</code>
                      </li>
                    ))}
                </ul>
                <p>
                  {back
                    ? "Every program you run can read them there. They also stay in the safe until you delete them under Settings."
                    : "The agent then starts Prowess, which gets the keys and starts the server with them. If you uninstall Prowess, write them back first. Older changes to this server that have a key in them can no longer be undone."}
                </p>
              </div>
              <footer>
                <button onClick={close}>Cancel</button>
                <button className="primary" onClick={() => move(close)}>
                  {back ? "Write them into the files" : "Move them"}
                </button>
              </footer>
            </>
          )}
        </Dialog>
      )}
    </>
  );
}

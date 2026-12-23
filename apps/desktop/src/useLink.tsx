// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { listen } from "@tauri-apps/api/event";
import { type ReactNode, useEffect, useState } from "react";
import { api } from "./api";
import type { Linked } from "./bindings";
import { Dialog } from "./parts/Dialog";

const KIND = { skill: "skill", server: "MCP server", plugin: "plugin" };

/** What a `prowess://` link names. Nothing is asked of its source before the
    user wants to see it, and seeing it installs nothing. */
export function useLink(show: (linked: Linked) => void): ReactNode {
  const [linked, setLinked] = useState<Linked>();
  useEffect(() => {
    const take = () => void api.takeLink().then((found) => found && setLinked(found), () => undefined);
    take();
    const listening = listen("link", take);
    return () => void listening.then((stop) => stop(), () => undefined);
  }, []);
  if (!linked) return null;
  const close = () => setLinked(undefined);
  return (
    <Dialog title={`Look at this ${KIND[linked.kind]}?`} close={close}>
      {(leave) => (
        <>
          <div className="linked">
            <p>
              A link names <strong>{linked.name}</strong>
              {linked.kind === "skill" && (
                <>
                  {" "}
                  from <code>{linked.source.replace("github:", "github.com/")}</code>
                </>
              )}
              . Whoever made the link chose it, not Prowess.
            </p>
            <p className="soft">You see what is in it first. Nothing is installed without your yes.</p>
          </div>
          <footer>
            <button onClick={leave}>Not now</button>
            <button
              className="primary"
              onClick={() => {
                close();
                show(linked);
              }}
            >
              Look at it
            </button>
          </footer>
        </>
      )}
    </Dialog>
  );
}

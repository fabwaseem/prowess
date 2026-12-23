// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Refresh01Icon } from "@hugeicons/core-free-icons";
import type { NewVersion } from "../bindings";
import { Dialog } from "./Dialog";
import { Icon } from "./Icon";
import { Markdown } from "./Markdown";

interface Props {
  found: NewVersion;
  install: () => void;
  close: () => void;
}

/** What is new in Prowess, before it is installed. */
export function UpdateDialog({ found, install, close }: Props) {
  return (
    <Dialog title={`Prowess ${found.version}`} close={close}>
      {(leave) => (
        <>
          <div className="offer-body">
            {found.notes ? <Markdown text={found.notes} /> : <p className="soft">This version came without notes.</p>}
          </div>
          <footer>
            <span className="soft">Downloaded, and its signature is right.</span>
            <button onClick={leave}>Later</button>
            <button
              className="primary"
              onClick={() => {
                leave();
                install();
              }}
            >
              <Icon of={Refresh01Icon} />
              Update and restart
            </button>
          </footer>
        </>
      )}
    </Dialog>
  );
}

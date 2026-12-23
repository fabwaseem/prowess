// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { type FormEvent, useState } from "react";
import { api, type Run } from "../api";
import type { ServerDraft } from "../bindings";
import { Dialog } from "./Dialog";
import { Glyph } from "./Glyph";
import type { Wanted } from "./ServerForm";

const EXAMPLE = '{\n  "mcpServers": {\n    "example": { "command": "npx", "args": ["-y", "example-server"] }\n  }\n}';

interface Props {
  busy: boolean;
  run: Run;
  choose: (wanted: Wanted) => void;
  close: () => void;
}

/** Adds a server from what its instructions say, whichever agent they are for. */
export function ServerPaste({ busy, run, choose, close }: Props) {
  const [text, setText] = useState("");
  const [drafts, setDrafts] = useState<ServerDraft[]>([]);
  return (
    <Dialog title="Add a server from its instructions" close={close}>
      {(leave) => {
        const take = (index: number, draft: ServerDraft) => {
          leave();
          choose({ text, index, draft });
        };
        const read = (event: FormEvent) => {
          event.preventDefault();
          void run("Reading it", async () => {
            const all = await api.understandServer(text);
            if (all.length === 1) take(0, all[0]!);
            else setDrafts(all);
          });
        };
        return (
          <form className="create paste" onSubmit={read}>
            <div className="create-fields">
              <label htmlFor="pasted" className="soft">
                Paste the settings, the command or the address from a server's page. It does not matter which agent
                they are written for.
              </label>
              <textarea
                id="pasted"
                rows={8}
                spellCheck={false}
                value={text}
                placeholder={EXAMPLE}
                onChange={(event) => {
                  setText(event.target.value);
                  setDrafts([]);
                }}
              />
              {drafts.length > 0 && (
                <>
                  <h2>Which one?</h2>
                  <ul className="offers">
                    {drafts.map((draft, index) => (
                      <li key={index}>
                        <Glyph name={draft.name || "mcp"} size={40} />
                        <h3>
                          <button type="button" aria-label={`Add ${draft.name}`} onClick={() => take(index, draft)}>
                            {draft.name}
                          </button>
                        </h3>
                        <p className="mono">{draft.what}</p>
                      </li>
                    ))}
                  </ul>
                </>
              )}
            </div>
            <footer>
              <button type="button" onClick={leave}>
                Cancel
              </button>
              <button className="primary" disabled={busy || !text.trim()}>
                Continue
              </button>
            </footer>
          </form>
        );
      }}
    </Dialog>
  );
}

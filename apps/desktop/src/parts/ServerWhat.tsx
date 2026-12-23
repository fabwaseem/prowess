// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Code } from "./Code";

interface Props {
  what: string;
  values: [name: string, shown: string][];
}

/** The command or address, and which keys go with it. Never the keys. */
export function ServerWhat({ what, values }: Props) {
  return (
    <div className="server-what">
      <code className="command">
        <Code text={what} language={/^https?:/.test(what) ? undefined : "bash"} />
      </code>
      {values.length > 0 && (
        <ul aria-label="Variables and headers">
          {values.map(([name, shown]) => (
            <li key={name}>
              <code>{name}</code>
              <small>{shown.startsWith("$") ? `read from ${shown}` : shown}</small>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

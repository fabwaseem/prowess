// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useCallback, useEffect, useState } from "react";
import { api, type Run } from "../api";
import type { SafeKeys as Kept } from "../bindings";

interface Props {
  run: Run;
  busy: boolean;
  children: (list: React.ReactNode) => React.ReactNode;
}

/** What Prowess has put into the system's safe. Nothing at all if that is nothing. */
export function SafeKeys({ run, busy, children }: Props) {
  const [kept, setKept] = useState<Kept[]>([]);
  const [sure, setSure] = useState<string>();
  const read = useCallback(() => api.safeKeys().then(setKept, () => setKept([])), []);
  useEffect(() => void read(), [read]);
  const forget = (place: string) =>
    void run("Deleting the keys", async () => {
      await api.forgetKeys(place);
      await read();
      return "Deleted.";
    });
  if (kept.length === 0) return null;
  return children(
    <ul className="kept-keys">
      {kept.map(({ place, server, names }) => (
        <li key={place}>
          <span>
            <b>{server}</b> <code>{names.join(", ")}</code>
          </span>
          <button className="danger" disabled={busy} onClick={() => (sure === place ? forget(place) : setSure(place))}>
            {sure === place ? "Delete for good" : "Delete"}
          </button>
        </li>
      ))}
    </ul>,
  );
}

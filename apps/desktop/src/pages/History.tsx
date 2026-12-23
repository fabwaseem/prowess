// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import {
  Delete02Icon,
  Download04Icon,
  PackageReceiveIcon,
  PauseIcon,
  PlayIcon,
  Refresh01Icon,
  UndoIcon,
} from "@hugeicons/core-free-icons";
import type { IconSvgElement } from "@hugeicons/react";
import type { Change } from "../bindings";
import { Empty } from "../parts/Empty";
import { Icon } from "../parts/Icon";

const ICONS: Record<string, IconSvgElement> = {
  install: Download04Icon,
  update: Refresh01Icon,
  remove: Delete02Icon,
  disable: PauseIcon,
  enable: PlayIcon,
  add: Download04Icon,
  replace: Refresh01Icon,
  adopt: PackageReceiveIcon,
  rollback: UndoIcon,
};
const day = new Intl.DateTimeFormat(undefined, { weekday: "long", day: "numeric", month: "long", year: "numeric" });
const hour = new Intl.DateTimeFormat(undefined, { timeStyle: "short" });

interface Props {
  /** To skills. The newest first, as the others. */
  changes: Change[];
  servers: Change[];
  busy: boolean;
  undo: () => void;
  undoServer: () => void;
}

export function History({ changes, servers, busy, undo, undoServer }: Props) {
  const all = [
    ...changes.map((change) => ({ ...change, server: false, undo: change === changes[0] ? undo : undefined })),
    ...servers.map((change) => ({ ...change, server: true, undo: change === servers[0] ? undoServer : undefined })),
  ].sort((a, b) => b.time - a.time);
  if (all.length === 0) {
    return (
      <Empty title="No changes yet">
        <p>Every skill and MCP server you add, update or remove is listed here, and the last change can be undone.</p>
      </Empty>
    );
  }
  const days = Map.groupBy(all, (change) => day.format(change.time * 1000));
  return (
    <div className="page">
      <div className="page-head">
        <div>
          <h1>History</h1>
          <p className="soft">Undo takes back the newest change to skills or to MCP servers. Do it again to go further back. Agents change plugins themselves, so those are not listed.</p>
        </div>
      </div>
      {[...days].map(([name, list]) => (
        <section key={name} className="day">
          <h2>{name}</h2>
          <ol>
            {list.map((change) => {
              const [verb = "", ...rest] = change.command.split(" ");
              return (
                <li key={`${change.server} ${change.id}`}>
                  <span className="day-icon">
                    <Icon of={ICONS[verb] ?? Refresh01Icon} />
                  </span>
                  <p>
                    <b>{verb}</b> {rest.join(" ")} {change.server && <span className="tag">MCP server</span>}
                  </p>
                  <time dateTime={new Date(change.time * 1000).toISOString()}>{hour.format(change.time * 1000)}</time>
                  {change.undo && (
                    <button disabled={busy} aria-label={`Undo ${change.command}`} onClick={change.undo}>
                      <Icon of={UndoIcon} />
                      Undo
                    </button>
                  )}
                </li>
              );
            })}
          </ol>
        </section>
      ))}
    </div>
  );
}

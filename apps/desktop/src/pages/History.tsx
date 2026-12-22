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
  adopt: PackageReceiveIcon,
  rollback: UndoIcon,
};
const day = new Intl.DateTimeFormat(undefined, { weekday: "long", day: "numeric", month: "long", year: "numeric" });
const hour = new Intl.DateTimeFormat(undefined, { timeStyle: "short" });

export function History({ changes, busy, undo }: { changes: Change[]; busy: boolean; undo: () => void }) {
  if (changes.length === 0) {
    return (
      <Empty title="No changes yet">
        <p>Everything you install, update or remove is listed here, and the last change can be undone.</p>
      </Empty>
    );
  }
  const days = Map.groupBy(changes, (change) => day.format(change.time * 1000));
  return (
    <div className="page">
      <div className="page-head">
        <div>
          <h1>History</h1>
          <p className="soft">Undo takes back the newest change. Do it again to go further back.</p>
        </div>
      </div>
      {[...days].map(([name, list]) => (
        <section key={name} className="day">
          <h2>{name}</h2>
          <ol>
            {list.map((change) => {
              const [verb = "", ...rest] = change.command.split(" ");
              return (
                <li key={change.id}>
                  <span className="day-icon">
                    <Icon of={ICONS[verb] ?? Refresh01Icon} />
                  </span>
                  <p>
                    <b>{verb}</b> {rest.join(" ")}
                  </p>
                  <time dateTime={new Date(change.time * 1000).toISOString()}>{hour.format(change.time * 1000)}</time>
                  {change === changes[0] && (
                    <button disabled={busy} onClick={undo}>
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

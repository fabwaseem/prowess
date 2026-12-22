import type { Change } from "./bindings";

const when = new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeStyle: "short" });

export function History({ changes, busy, undo }: { changes: Change[]; busy: boolean; undo: () => void }) {
  if (changes.length === 0) {
    return (
      <div className="empty">
        <h1>No changes yet</h1>
        <p>Everything you install, update or remove is listed here, and the last change can be undone.</p>
      </div>
    );
  }
  return (
    <ol className="history" aria-label="Changes, newest first">
      {changes.map((change, index) => (
        <li key={change.id}>
          <time dateTime={new Date(change.time * 1000).toISOString()}>{when.format(change.time * 1000)}</time>
          <span>{change.command}</span>
          {index === 0 && (
            <button disabled={busy} onClick={undo}>
              Undo
            </button>
          )}
        </li>
      ))}
    </ol>
  );
}

import { useEffect, useState } from "react";
import { api } from "./api";
import type { Health } from "./bindings";

const LEVELS: Record<string, string> = { ok: "Fine", info: "Good to know", warning: "Look at this", error: "Broken" };
const ORDER = ["error", "warning", "info", "ok"];

export function HealthPage({ run }: { run: (doing: string, work: () => Promise<void>) => Promise<void> }) {
  const [checks, setChecks] = useState<Health[]>();
  useEffect(() => {
    void run("Checking", async () => {
      const found = await api.health();
      setChecks(found.toSorted((a, b) => ORDER.indexOf(a.level) - ORDER.indexOf(b.level)));
    });
  }, [run]);
  return (
    <ul className="checks" aria-label="Checks">
      {checks?.map((check) => (
        <li key={check.message} data-level={check.level}>
          <b>{LEVELS[check.level] ?? check.level}</b>
          <div>
            {check.message}
            {check.fix && <small>{check.fix}</small>}
          </div>
        </li>
      ))}
    </ul>
  );
}

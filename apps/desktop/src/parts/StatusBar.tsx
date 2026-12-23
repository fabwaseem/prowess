import { Alert02Icon, CheckmarkCircle02Icon, ShieldCheckIcon, SparklesIcon } from "@hugeicons/core-free-icons";
import { count } from "../api";
import type { Overview } from "../bindings";
import type { Place, Test } from "../place";
import { Icon } from "./Icon";

interface Props {
  overview?: Overview;
  scanned: boolean;
  test: Test;
  busy?: string;
  go: (place: Place) => void;
  /** The version of Prowess that waits to be installed. */
  newVersion?: string;
  showNew: () => void;
}

export function StatusBar({ overview, scanned, test, busy, go, newVersion, showNew }: Props) {
  const skills = overview?.skills ?? [];
  const risky = skills.filter((skill) => test(skill, "risky")).length;
  return (
    <footer className="statusbar">
      {overview && (
        <>
          <span className="where">{overview.project ?? "All my projects"}</span>
          <span>{count(skills.length, "skill")}</span>
          <span>{count(overview.agents.filter((agent) => agent.found).length, "agent")}</span>
          {!scanned ? (
            <span>Checking for danger signs</span>
          ) : (
            <button data-warn={risky > 0 || undefined} onClick={() => go({ page: "Safety", filter: "all" })}>
              <Icon of={risky > 0 ? Alert02Icon : ShieldCheckIcon} size={13} />
              {risky > 0 ? `${count(risky, "skill")} with serious danger signs` : "No serious danger signs in skills"}
            </button>
          )}
        </>
      )}
      {newVersion && (
        <button className="new-version" onClick={showNew}>
          <Icon of={SparklesIcon} size={13} />
          Prowess {newVersion} is ready
        </button>
      )}
      <span className="doing" role="status">
        {busy ? <i className="spinner" /> : <Icon of={CheckmarkCircle02Icon} size={13} />}
        {busy ? `${busy}…` : "Ready"}
      </span>
    </footer>
  );
}

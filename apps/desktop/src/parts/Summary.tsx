import {
  Alert02Icon,
  BulbIcon,
  CompassIcon,
  FileEditIcon,
  PackageReceiveIcon,
  Refresh01Icon,
} from "@hugeicons/core-free-icons";
import type { IconSvgElement } from "@hugeicons/react";
import { type Ask, count, folderName, plainSource } from "../api";
import type { Overview, Update } from "../bindings";
import type { Filter, Place, Test } from "../place";
import { Icon } from "./Icon";
import { MAC } from "./TitleBar";

const LATEST = 6;
const day = new Intl.DateTimeFormat(undefined, { day: "numeric", month: "short" });
const CTRL = MAC ? "⌘" : "Ctrl";
const KEYS = [
  ["Move through the list", "↑ ↓"],
  ["Choose a skill", "Space"],
  ["Filter the list", `${CTRL} F`],
  ["Go anywhere", `${CTRL} K`],
  ["Everything a skill can do", "Right click"],
];

interface Props {
  overview: Overview;
  test: Test;
  updates?: ReadonlyMap<string, Update>;
  busy: boolean;
  ask: Ask;
  go: (place: Place) => void;
  review: (id: string) => void;
  dismiss: (id: string) => void;
  checkUpdates: () => void;
}

/** What the details pane shows while no skill is selected. */
export function Summary({ overview, test, updates, busy, ask, go, review, dismiss, checkUpdates }: Props) {
  const { skills, history, suggestions } = overview;
  const many = (filter: Filter) => skills.filter((skill) => test(skill, filter)).length;
  const risky = many("risky");
  const changed = many("changed");
  const foreign = many("foreign");
  const ready = skills.filter((skill) => test(skill, "updates")).map((skill) => skill.name);
  const canCheck = skills.length > foreign && !updates;
  const quiet = risky + changed + foreign + ready.length + suggestions.length === 0 && !canCheck && skills.length > 0;
  return (
    <aside className="panel summary" aria-label="Overview">
      {suggestions.length > 0 && (
        <>
          <h2>Your agents ask for</h2>
          <ul className="tasks">
            {suggestions.map(({ id, name, source, reason, project }) => (
              <li key={id} data-tone="warn">
                <Icon of={BulbIcon} size={18} />
                <div>
                  <h3>{name}</h3>
                  <p>“{reason}”</p>
                  <p className="soft">
                    {plainSource(source)}, for {project ? folderName(project) : "all your projects"}
                  </p>
                  <button disabled={busy} aria-label={`Review ${name}`} onClick={() => review(id)}>
                    Review
                  </button>
                  <button className="ghost" disabled={busy} aria-label={`Dismiss ${name}`} onClick={() => dismiss(id)}>
                    Dismiss
                  </button>
                </div>
              </li>
            ))}
          </ul>
        </>
      )}
      <h2>To do</h2>
      <ul className="tasks">
        {risky > 0 && (
          <Task icon={Alert02Icon} tone="bad" title={`${count(risky, "skill")} with serious danger signs`} text="Read what was found before your agents use them." action="Review" act={() => go({ page: "Safety", filter: "all" })} />
        )}
        {changed > 0 && (
          <Task icon={FileEditIcon} tone="warn" title={`${count(changed, "skill")} changed on disk`} text="Edited or missing since they were installed." action="Look" act={() => go({ page: "Skills", filter: "changed" })} />
        )}
        {ready.length > 0 && (
          <Task icon={Refresh01Icon} tone="good" title={`${count(ready.length, "update")} ready`} text={ready.slice(0, 4).join(", ")} action="Update" busy={busy} act={() => ask({ kind: "update", names: ready })} />
        )}
        {foreign > 0 && (
          <Task icon={PackageReceiveIcon} title={`${count(foreign, "skill")} from other tools`} text="If their source can be found, Prowess can keep them up to date." action="Find sources" busy={busy} act={() => ask({ kind: "adopt", names: [] })} />
        )}
        {canCheck && (
          <Task icon={Refresh01Icon} title="Look for updates" text={`Asks the sources of ${count(skills.length - foreign, "skill")}.`} action="Check" busy={busy} act={checkUpdates} />
        )}
        {skills.length === 0 && (
          <Task icon={CompassIcon} title="Add your first source" text="A repository or a website that offers skills." action="Discover" act={() => go({ page: "Discover", filter: "all" })} />
        )}
      </ul>
      {quiet && <p className="soft">Nothing needs you right now.</p>}

      {history.length > 0 && (
        <>
          <h2>Latest changes</h2>
          <ul className="latest">
            {history.slice(0, LATEST).map((change) => (
              <li key={change.id}>
                <span>{change.command}</span>
                <time>{day.format(change.time * 1000)}</time>
              </li>
            ))}
          </ul>
        </>
      )}

      <h2>Shortcuts</h2>
      <dl className="keys">
        {KEYS.map(([what, keys]) => (
          <div key={what}>
            <dt>{what}</dt>
            <dd>
              <kbd>{keys}</kbd>
            </dd>
          </div>
        ))}
      </dl>
    </aside>
  );
}

interface TaskProps {
  icon: IconSvgElement;
  tone?: "bad" | "warn" | "good";
  title: string;
  text: string;
  action: string;
  busy?: boolean;
  act: () => void;
}

function Task({ icon, tone, title, text, action, busy, act }: TaskProps) {
  return (
    <li data-tone={tone}>
      <Icon of={icon} size={18} />
      <div>
        <h3>{title}</h3>
        <p className="soft">{text}</p>
        <button disabled={busy} onClick={act}>
          {action}
        </button>
      </div>
    </li>
  );
}

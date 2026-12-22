import { Alert02Icon, CheckmarkCircle02Icon, Download04Icon, FileValidationIcon } from "@hugeicons/core-free-icons";
import { useCallback, useEffect, useState } from "react";
import { api, type Ask, count, folderName, plainSource, type Run } from "../api";
import type { Overview, ProjectView } from "../bindings";
import { Glyph } from "../parts/Glyph";
import { Icon } from "../parts/Icon";

interface Props {
  overview: Overview;
  busy: boolean;
  run: Run;
  ask: Ask;
  show: (skill: string) => void;
}

/** The file that lets everyone in a project have the same skills. */
export function ProjectPage({ overview, busy, run, ask, show }: Props) {
  const [project, setProject] = useState<ProjectView | null>();
  const load = useCallback(() => run("Reading the project file", async () => setProject(await api.project())), [run]);
  // `overview` is new after every change, and the file may be too.
  useEffect(() => void load(), [load, overview]);
  if (!project) return null;

  const missing = project.wanted.filter((skill) => !skill.inStep);
  const installed = new Set(overview.skills.map((skill) => skill.name));
  return (
    <div className="page">
      <div className="page-head">
        <div>
          <h1>{folderName(overview.project ?? "")}</h1>
          <p className="soft path">{overview.project}</p>
        </div>
        {missing.length > 0 && (
          <button className="primary" disabled={busy} onClick={() => ask({ kind: "sync", prune: false })}>
            <Icon of={Download04Icon} />
            Install {count(missing.length, "skill")}
          </button>
        )}
      </div>
      {!project.exists ? (
        <div className="verdict" data-level="warning">
          <Icon of={FileValidationIcon} size={34} />
          <div>
            <h2>This project has no list of skills yet</h2>
            <p>
              A <code>prowess.toml</code> in the project lets everyone who works on it install the same skills. It is
              made from what is installed here now, and stays up to date by itself.
            </p>
          </div>
          <button
            className="primary"
            disabled={busy}
            onClick={() =>
              void run("Writing prowess.toml", async () => {
                await api.startProjectFile();
                setProject(await api.project());
                return "Wrote prowess.toml. Commit it together with prowess.lock.";
              })
            }
          >
            Create the file
          </button>
        </div>
      ) : (
        <>
          <div className="verdict" data-level={missing.length > 0 ? "warning" : "ok"}>
            <Icon of={missing.length > 0 ? Alert02Icon : CheckmarkCircle02Icon} size={34} />
            <div>
              <h2>
                {missing.length > 0
                  ? `${count(missing.length, "skill")} not as the file says`
                  : "Installed just as the file says"}
              </h2>
              <p>{project.policy ? "The file also has a policy; Health shows what it finds." : "The file sets no policy."}</p>
            </div>
          </div>
          <h2>Skills in prowess.toml</h2>
          <ul className="wanted">
            {project.wanted.map((skill) => (
              <li key={skill.name}>
                <Glyph name={skill.name} />
                <div>
                  <b>{skill.name}</b>
                  <small>
                    {plainSource(skill.source)}
                    {skill.follows && `, follows ${skill.follows}`}
                  </small>
                </div>
                <span className={skill.inStep ? "tag new" : "tag warn"}>
                  {skill.inStep ? "In step" : installed.has(skill.name) ? "Differs" : "Not installed"}
                </span>
                {installed.has(skill.name) && <button onClick={() => show(skill.name)}>Open</button>}
              </li>
            ))}
          </ul>
          {project.wanted.length === 0 && <p className="nothing">The file lists no skills yet. Install one and it appears here.</p>}
          {project.unlisted.length > 0 && (
            <>
              <h2>Installed, but not in the file</h2>
              <p className="soft">{project.unlisted.join(", ")}</p>
              <button className="danger prune" disabled={busy} onClick={() => ask({ kind: "sync", prune: true })}>
                Remove what is not listed
              </button>
            </>
          )}
        </>
      )}
    </div>
  );
}

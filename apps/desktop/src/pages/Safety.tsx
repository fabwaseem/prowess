import { ArrowDown01Icon, ShieldCheckIcon } from "@hugeicons/core-free-icons";
import { useEffect, useMemo, useState } from "react";
import { api, bySeverity, count } from "../api";
import type { FindingView, Scanned, ServerRow } from "../bindings";
import { Findings } from "../parts/Findings";
import { Glyph } from "../parts/Glyph";
import { Icon } from "../parts/Icon";

const LEVELS = ["critical", "high", "medium", "low", "info"] as const;

interface Props {
  scan?: ReadonlyMap<string, Scanned>;
  /** Changes when everything is to be read again. */
  reads: number;
  show: (skill: string) => void;
  showServer: (server: string) => void;
}

interface Checked {
  name: string;
  server: boolean;
  findings: FindingView[];
  problem: string | null;
}

/** Several agents can have the same server, and then it has one set of signs. */
function checked(server: ServerRow): Checked {
  const all = server.copies.filter((copy) => copy.enabled).flatMap((copy) => copy.findings);
  const findings = new Map(all.map((finding) => [finding.title + finding.advice, finding]));
  return { name: server.name, server: true, findings: [...findings.values()], problem: null };
}

export function Safety({ scan, reads, show, showServer }: Props) {
  const [servers, setServers] = useState<ServerRow[]>();
  const [failed, setFailed] = useState<string>();
  useEffect(() => {
    api.servers().then(
      (found) => {
        setServers(found.servers);
        setFailed(found.unreadable.join("; ") || undefined);
      },
      (error) => setFailed(String(error)),
    );
  }, [reads]);
  const [level, setLevel] = useState<string>();
  const all = useMemo<Checked[]>(
    () => [...[...(scan?.values() ?? [])].map((skill) => ({ ...skill, server: false })), ...(servers ?? []).map(checked)],
    [scan, servers],
  );
  if (!scan || !(servers || failed)) return <p className="nothing">Checking every file of every skill…</p>;

  const of = (wanted: string) => all.filter((skill) => skill.findings.some((finding) => finding.severity === wanted));
  const listed = all
    .map((skill) => ({
      ...skill,
      findings: skill.findings.filter((finding) => !level || finding.severity === level).sort(bySeverity),
    }))
    .filter((skill) => skill.findings.length > 0 || (skill.problem && !level))
    .sort((a, b) => (a.findings[0] && b.findings[0] ? bySeverity(a.findings[0], b.findings[0]) : 0));
  const clean = all.filter((skill) => skill.findings.length === 0 && !skill.problem).length;

  return (
    <div className="page">
      <div className="page-head">
        <div>
          <h1>Safety</h1>
          <p className="soft">
            {count(scan.size, "skill")} and {count(servers?.length ?? 0, "MCP server")} checked against known danger signs. The check can miss things, and it can warn
            about harmless ones.
          </p>
        </div>
      </div>
      <div className="levels" role="group" aria-label="Show">
        {LEVELS.map((name) => (
          <button
            key={name}
            data-severity={name}
            aria-pressed={level === name}
            disabled={of(name).length === 0}
            onClick={() => setLevel(level === name ? undefined : name)}
          >
            <b>{of(name).length}</b>
            <span>{name}</span>
          </button>
        ))}
        <div className="levels-clean">
          <b>{clean}</b>
          <span>nothing found</span>
        </div>
      </div>
      {failed && <p className="hint bad">Some servers could not be checked. {failed}</p>}
      {listed.length === 0 && (
        <p className="nothing clear">
          <Icon of={ShieldCheckIcon} />
          No known danger signs anywhere.
        </p>
      )}
      <ul className="risks">
        {listed.map((skill) => (
          <li key={`${skill.server}${skill.name}`}>
            <details>
              <summary>
                <Glyph name={skill.name} />
                <b>
                  {skill.name} {skill.server && <span className="tag">MCP server</span>}
                </b>
                <span className="risk-dots" aria-label={count(skill.findings.length, "finding")}>
                  {skill.findings.slice(0, 12).map((finding, index) => (
                    <i key={index} data-severity={finding.severity} />
                  ))}
                </span>
                <span className="soft">{skill.problem ? "Cannot be read" : count(skill.findings.length, "finding")}</span>
                <Icon of={ArrowDown01Icon} />
              </summary>
              {skill.problem && <p className="hint bad">{skill.problem}</p>}
              <Findings of={skill.findings} label={`Findings in ${skill.name}`} />
              <button onClick={() => (skill.server ? showServer : show)(skill.name)}>Open {skill.name}</button>
            </details>
          </li>
        ))}
      </ul>
    </div>
  );
}

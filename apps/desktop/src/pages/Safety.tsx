import { ArrowDown01Icon, ShieldCheckIcon } from "@hugeicons/core-free-icons";
import { useState } from "react";
import { bySeverity, count } from "../api";
import type { Scanned } from "../bindings";
import { Findings } from "../parts/Findings";
import { Glyph } from "../parts/Glyph";
import { Icon } from "../parts/Icon";

const LEVELS = ["critical", "high", "medium", "low", "info"] as const;

interface Props {
  scan?: ReadonlyMap<string, Scanned>;
  show: (skill: string) => void;
}

export function Safety({ scan, show }: Props) {
  const [level, setLevel] = useState<string>();
  if (!scan) return <p className="nothing">Checking every file of every skill…</p>;

  const all = [...scan.values()];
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
            {count(all.length, "skill")} checked against known danger signs. The check can miss things, and it can warn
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
      {listed.length === 0 && (
        <p className="nothing clear">
          <Icon of={ShieldCheckIcon} />
          No known danger signs anywhere.
        </p>
      )}
      <ul className="risks">
        {listed.map((skill) => (
          <li key={skill.name}>
            <details>
              <summary>
                <Glyph name={skill.name} />
                <b>{skill.name}</b>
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
              <button onClick={() => show(skill.name)}>Open {skill.name}</button>
            </details>
          </li>
        ))}
      </ul>
    </div>
  );
}

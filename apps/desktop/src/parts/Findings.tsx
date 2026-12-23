import type { FindingView } from "../bindings";
import { Code, languageOf } from "./Code";

/** Places are written as `folder/file:line`. What is quoted from instructions is mostly a command. */
function languageIn(place: string) {
  const language = languageOf(place.replace(/:\d+$/, ""));
  return language === "md" ? "bash" : language;
}

/** Text in which `backticks` mark code. */
export function Words({ of }: { of: string }) {
  return of.split("`").map((part, at) => (at % 2 ? <code key={at}>{part}</code> : part));
}

export function Findings({ of, label }: { of: FindingView[]; label: string }) {
  return (
    <ul className="findings" aria-label={label}>
      {of.map((finding, index) => (
        <li key={index} data-severity={finding.severity}>
          <div className="finding-head">
            <b>{finding.title}</b>
            <span className="tag">{finding.severity}</span>
          </div>
          {finding.evidence && (
            <code>
              <Code text={finding.evidence} language={languageIn(finding.place)} />
            </code>
          )}
          <p>
            <Words of={finding.advice} />
          </p>
          {finding.place && <small>{finding.place}</small>}
        </li>
      ))}
    </ul>
  );
}

import type { FindingView } from "../bindings";

export function Findings({ of, label }: { of: FindingView[]; label: string }) {
  return (
    <ul className="findings" aria-label={label}>
      {of.map((finding, index) => (
        <li key={index} data-severity={finding.severity}>
          <div className="finding-head">
            <b>{finding.title}</b>
            <span className="tag">{finding.severity}</span>
          </div>
          <code>{finding.evidence}</code>
          <p>{finding.advice}</p>
          <small>{finding.place}</small>
        </li>
      ))}
    </ul>
  );
}

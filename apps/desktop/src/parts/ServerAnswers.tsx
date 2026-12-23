// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import type { ServerField } from "../bindings";

interface Props {
  fields: ServerField[];
  answers: Record<string, string>;
  change: (key: string, answer: string) => void;
}

/** What a server from the registry wants to know. */
export function ServerAnswers({ fields, answers, change }: Props) {
  const one = (field: ServerField) => {
    const id = `field-${field.key}`;
    const { key, choices, secret } = field;
    const shared = {
      id,
      value: answers[key] ?? "",
      "aria-describedby": `${id}-about`,
      required: field.required && !secret && !field.default,
    };
    return (
      <div key={key} className="answer">
        <label htmlFor={id}>
          {key}
          {!field.required && <span className="soft"> optional</span>}
        </label>
        {choices.length > 0 ? (
          <select {...shared} onChange={(event) => change(key, event.target.value)}>
            <option value="">{field.default ?? "Choose one"}</option>
            {choices.map((choice) => (
              <option key={choice}>{choice}</option>
            ))}
          </select>
        ) : (
          <input
            {...shared}
            type={secret ? "password" : "text"}
            autoComplete="off"
            spellCheck={false}
            placeholder={secret ? `From the variable ${field.variable}` : (field.default ?? field.example ?? "")}
            onChange={(event) => change(key, event.target.value)}
          />
        )}
        <small id={`${id}-about`} className="soft">
          {field.description}
          {secret && (
            <>
              {field.description && " "}
              Leave it empty to keep the key out of the agents' files: they then read it from the environment variable{" "}
              <code>{field.variable}</code>.
            </>
          )}
        </small>
      </div>
    );
  };
  // Many servers have a dozen settings that nobody needs at first.
  const needed = fields.filter((field) => field.required);
  const rest = fields.filter((field) => !field.required);
  return (
    <>
      {needed.map(one)}
      {rest.length > 0 && (
        <details>
          <summary>
            {needed.length > 0 ? "More settings" : "Settings"} ({rest.length})
          </summary>
          {rest.map(one)}
        </details>
      )}
    </>
  );
}

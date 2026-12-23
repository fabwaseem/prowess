// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useState } from "react";
import type { OwnAgent } from "../api";
import { Dialog } from "./Dialog";

interface Field {
  key: "skills" | "projectSkills" | "servers" | "projectServers";
  label: string;
  example: string;
}
const FIELDS: Field[] = [
  { key: "skills", label: "Skills folder", example: "~/.mytool/skills" },
  { key: "projectSkills", label: "Skills folder in projects", example: ".mytool/skills" },
  { key: "servers", label: "MCP server file", example: "~/.mytool/mcp.json" },
  { key: "projectServers", label: "MCP server file in projects", example: ".mytool/mcp.json" },
];

/** Describes a program that Prowess does not know. */
export function OwnAgentForm({ add, close }: { add: (agent: OwnAgent) => void; close: () => void }) {
  const [name, setName] = useState("");
  const [places, setPlaces] = useState<Partial<Record<Field["key"], string>>>({});
  const [variables, setVariables] = useState(false);
  const ready = name.trim() && (places.skills || places.servers);
  return (
    <Dialog title="Add an agent" close={close}>
      {(leave) => (
        <form
          onSubmit={(event) => {
            event.preventDefault();
            if (ready) add({ name: name.trim(), ...places, variables });
          }}
        >
          <p className="report-note">For a program that Prowess does not know. Fill in what it has: a folder for skills, a file for MCP servers, or both.</p>
          <div className="own-agent">
            <label>
              Name
              <input value={name} placeholder="My Tool" onChange={(event) => setName(event.target.value)} />
            </label>
            {FIELDS.map(({ key, label, example }) => (
              <label key={key}>
                {label}
                <input
                  value={places[key] ?? ""}
                  placeholder={example}
                  spellCheck={false}
                  onChange={(event) => setPlaces({ ...places, [key]: event.target.value.trim() || undefined })}
                />
              </label>
            ))}
          </div>
          {places.servers && (
            <label className="consent">
              <input type="checkbox" checked={variables} onChange={() => setVariables(!variables)} />
              <span>
                It replaces <code>{"${NAME}"}</code> in that file with the variable
              </span>
            </label>
          )}
          <footer>
            <span className="soft">The server file is JSON with mcpServers.</span>
            <button type="button" onClick={leave}>
              Cancel
            </button>
            <button className="primary" disabled={!ready}>
              Add
            </button>
          </footer>
        </form>
      )}
    </Dialog>
  );
}

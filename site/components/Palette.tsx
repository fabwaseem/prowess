// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

"use client";

import { ArrowRight01Icon, Copy01Icon, Download04Icon, Search01Icon } from "@hugeicons/core-free-icons";
import { type KeyboardEvent, useEffect, useRef, useState } from "react";
import { SYSTEM_NAMES, useDevice } from "../lib/device";
import { DOCS } from "../lib/docs";
import { REPOSITORY, SYSTEMS } from "../lib/release";
import { Icon } from "./Icon";
import css from "./Palette.module.css";

type Action = { name: string; hint: string; icon: typeof Copy01Icon; go: string } | { name: string; hint: string; icon: typeof Copy01Icon; copy: string };
const page = (name: string, go: string): Action => ({ name, hint: "Go", icon: ArrowRight01Icon, go });
const copy = (text: string): Action => ({ name: text, hint: "Copy", icon: Copy01Icon, copy: text });
const REST: Action[] = [
  page("Try the app", "/#main"), page("One install, every agent", "/#reach"), page("Inside the app", "/#inside"), page("Safety check", "/#safety"),
  page("Terminal", "/#terminal"), page("Supported agents", "/#agents"), page("What is new", "/#news"), page("Questions", "/#questions"),
  ...DOCS.map(({ slug, title }) => page(title, `/docs/${slug}`)),
  page("Source code on GitHub", REPOSITORY), page("Report a problem", `${REPOSITORY}/issues`),
  copy("prowess discover postgres"), copy("prowess install"), copy("prowess audit"), copy("prowess rollback"),
];

export function Palette() {
  const dialog = useRef<HTMLDialogElement>(null);
  const [query, setQuery] = useState("");
  const [at, setAt] = useState(0);
  const [copied, setCopied] = useState<string>();
  const { system } = useDevice();
  const systems = SYSTEMS.slice(0, 4).sort((a, b) => Number(b === system) - Number(a === system));
  const actions: Action[] = [
    ...systems.map((one) => ({ name: `Download for ${SYSTEM_NAMES[one]}`, hint: one === system ? "Your computer" : "Download", icon: Download04Icon, go: `/download/${one}` })),
    ...REST,
  ].filter(({ name }) => name.toLowerCase().includes(query.trim().toLowerCase()));

  const open = () => {
    setQuery("");
    setAt(0);
    setCopied(undefined);
    dialog.current?.showModal();
  };
  useEffect(() => {
    const listen = (event: globalThis.KeyboardEvent) => {
      if (event.key.toLowerCase() !== "k" || !(event.ctrlKey || event.metaKey)) return;
      event.preventDefault();
      if (dialog.current?.open) dialog.current.close();
      else open();
    };
    addEventListener("keydown", listen);
    return () => removeEventListener("keydown", listen);
  }, []);

  const run = (action: Action) => {
    if ("copy" in action) {
      navigator.clipboard.writeText(action.copy).then(() => setCopied(action.name), () => setCopied(undefined));
      return;
    }
    dialog.current?.close();
    location.assign(action.go);
  };
  const keys = (event: KeyboardEvent) => {
    const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (step && actions.length) {
      event.preventDefault();
      const next = (at + step + actions.length) % actions.length;
      setAt(next);
      document.getElementById(`action-${next}`)?.scrollIntoView({ block: "nearest" });
    }
    const chosen = actions[at];
    if (event.key === "Enter" && chosen) {
      event.preventDefault();
      run(chosen);
    }
  };

  return (
    <>
      <button type="button" className={css.open} onClick={open} aria-label="Search this page">
        <Icon icon={Search01Icon} /><kbd>Ctrl K</kbd>
      </button>
      <dialog ref={dialog} className={css.dialog} aria-label="Search this page" onClick={(event) => event.target === dialog.current && dialog.current.close()}>
        <div onKeyDown={keys}>
          <label className={css.field}>
            <Icon icon={Search01Icon} size={20} />
            <span className="hidden">Find a section, download or command</span>
            <input autoFocus role="combobox" aria-expanded="true" aria-controls="actions" aria-activedescendant={actions[at] && `action-${at}`} value={query} placeholder="Find a section, download or command" onChange={(event) => { setQuery(event.target.value); setAt(0); }} />
          </label>
          <ul id="actions" role="listbox" aria-label="Results">
            {actions.map((action, index) => (
              <li key={action.name} id={`action-${index}`} role="option" aria-selected={index === at} onPointerMove={() => setAt(index)} onClick={() => run(action)}>
                <Icon icon={action.icon} />
                <span className={"copy" in action ? css.code : undefined}>{action.name}</span>
                <small>{copied === action.name ? "Copied" : action.hint}</small>
              </li>
            ))}
          </ul>
          {actions.length === 0 && <p className={css.none}>Nothing here is called “{query}”.</p>}
        </div>
      </dialog>
    </>
  );
}

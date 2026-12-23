// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Search01Icon } from "@hugeicons/core-free-icons";
import { type KeyboardEvent, useEffect, useRef, useState } from "react";
import { plainSource } from "../api";
import type { PluginRow, ServerRow, SkillRow } from "../bindings";
import { Glyph } from "./Glyph";
import { Icon } from "./Icon";
import { useOutside } from "./Dialog";
import type { MenuItem } from "./Menu";
import type { Page } from "../place";
import { type Chosen, keyOf } from "../usePluginPlan";
import { PAGE_ICONS, pagesFor } from "./Sidebar";

const MOST = 40;

interface Props {
  project: boolean;
  skills: SkillRow[];
  servers: ServerRow[];
  plugins: PluginRow[];
  commands: MenuItem[];
  go: (page: Page) => void;
  show: (skill: string) => void;
  showServer: (server: string) => void;
  showPlugin: (plugin: Chosen) => void;
  /** Looks for something new on one of the pages for that. */
  discover: (page: Page, words: string) => void;
  close: () => void;
}

export function Palette({ project, skills, servers, plugins, commands, go, show, showServer, showPlugin, discover, close }: Props) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [text, setText] = useState("");
  const [at, setAt] = useState(0);
  useEffect(() => dialog.current?.showModal(), []);

  const wanted = text.trim().toLowerCase();
  const pages = pagesFor(project).filter((page) => page.toLowerCase().includes(wanted)).map((page) => ({
    key: `page ${page}`,
    icon: <Icon of={PAGE_ICONS[page]} size={18} />,
    name: page as string,
    note: "Page",
    pick: () => go(page),
  }));
  const found = skills
    .filter((skill) => skill.name.toLowerCase().includes(wanted))
    .slice(0, MOST)
    .map((skill) => ({
      key: `skill ${skill.name}`,
      icon: <Glyph name={skill.name} size={24} />,
      name: skill.name,
      note: skill.source ? plainSource(skill.source) : "From another tool",
      pick: () => show(skill.name),
    }));
  const foundServers = servers
    .filter((server) => server.name.toLowerCase().includes(wanted))
    .slice(0, MOST)
    .map(({ name }) => ({ key: `server ${name}`, icon: <Glyph name={name} size={24} />, name, note: "MCP server", pick: () => showServer(name) }));
  const foundPlugins = plugins
    .filter((plugin) => plugin.name.toLowerCase().includes(wanted))
    .slice(0, MOST)
    .map((plugin) => ({
      key: `plugin ${keyOf(plugin)}`,
      icon: <Glyph name={plugin.name} size={24} />,
      name: plugin.name,
      note: "Plugin",
      pick: () => showPlugin(plugin),
    }));
  const searches = (["Discover skills", "Discover MCP servers", "Discover plugins"] as const).map((page) => ({
    key: `search ${page}`,
    icon: <Icon of={PAGE_ICONS[page]} size={18} />,
    name: `${page} for “${text.trim()}”`,
    note: "Search",
    pick: () => discover(page, text.trim()),
  }));
  const orders = commands
    .filter((command) => !command.off && command.label.toLowerCase().includes(wanted))
    .map((command) => ({
      key: `command ${command.label}`,
      icon: <Icon of={command.icon} size={18} />,
      name: command.label,
      note: command.keys ?? "Command",
      pick: command.act,
    }));
  // Someone who types is looking for a thing; someone who does not, for a page.
  const things = [...found, ...foundServers, ...foundPlugins];
  const items = wanted ? [...things, ...pages, ...orders, ...searches] : [...pages, ...orders, ...things];

  const leave = () => dialog.current?.close();
  const outside = useOutside(dialog, leave);
  const pick = (index: number) => {
    const item = items[index];
    if (!item) return;
    leave();
    item.pick();
  };
  const press = (event: KeyboardEvent) => {
    const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (step && items.length > 0) {
      event.preventDefault();
      const next = (at + step + items.length) % items.length;
      setAt(next);
      document.getElementById(`palette-${next}`)?.scrollIntoView?.({ block: "nearest" });
    } else if (event.key === "Enter") {
      event.preventDefault();
      pick(at);
    }
  };

  return (
    <dialog ref={dialog} className="palette" aria-label="Go to" onClose={close} {...outside}>
      <div className="palette-field">
        <Icon of={Search01Icon} size={20} />
        <input
          autoFocus
          role="combobox"
          aria-expanded="true"
          aria-controls="palette-list"
          aria-activedescendant={items.length > 0 ? `palette-${at}` : undefined}
          aria-label="Skill, server, plugin, page or command"
          placeholder="Skill, server, plugin, page or command"
          value={text}
          onKeyDown={press}
          onChange={(event) => {
            setText(event.target.value);
            setAt(0);
          }}
        />
      </div>
      <ul id="palette-list" role="listbox" aria-label="Results">
        {items.map((item, index) => (
          <li
            key={item.key}
            id={`palette-${index}`}
            role="option"
            aria-selected={index === at}
            onMouseMove={() => setAt(index)}
            onClick={() => pick(index)}
          >
            {item.icon}
            <b>{item.name}</b>
            <small>{item.note}</small>
          </li>
        ))}
      </ul>
    </dialog>
  );
}

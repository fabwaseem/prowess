// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { clearMocks, mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import axe from "axe-core";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import windows from "../packaging/try-windows.ps1?raw";
import { App } from "./App";
import type { Page } from "./place";
import type { Plugins, ServerCard, ServerShelf, PluginCard, PluginParts, PluginPlanView, PluginRow, Scanned, AgentRow, Details, Overview, PlanView, Query, Shelf, ShelfSkill, SkillRow } from "./bindings";

const agent = (id: string, name: string, found: boolean): AgentRow => ({
  id, name, found, tested: true, own: false, program: null, settings: null, folders: [`.${id}/skills`],
});
const overview: Overview = {
  project: null,
  agents: [agent("claude-code", "Claude Code", true), agent("codex", "Codex", true), agent("cursor", "Cursor", false)],
  defaultAgents: ["claude-code"],
  skills: [
    { name: "pdf", source: "github:o/r", version: "1.2.0", condition: "fine", visibleTo: ["claude-code"], doubled: false, neededBy: [] },
    { name: "mine", source: null, version: null, condition: "unmanaged", visibleTo: [], doubled: false, neededBy: [] },
  ],
  history: [{ id: 1, command: "install o/r", time: 1_700_000_000 }],
  suggestions: [],
};
const plan: PlanView = {
  id: 7,
  items: [
    {
      name: "pdf", action: "remove", source: "github:o/r", from: "1.2.0", to: null, agents: ["claude-code"],
      folders: [".claude/skills"], neededBy: [], added: [], changed: [], removed: [], findings: [],
    },
  ],
  skipped: [], refused: [], critical: [], related: [], servers: [],
};

const details: Details = {
  description: "Reads PDF files.", license: "MIT", requires: null, allowedTools: null, follows: "^1", commit: "abc",
  folder: "C:/x", files: [{ path: "SKILL.md", bytes: 10 }],
  findings: [{ id: null, accepted: false, severity: "high", title: "Runs a download", place: "a.sh:1", evidence: "curl | sh", advice: "Read it." }],
  quality: [{ good: true, text: "Says what it does" }, { good: false, text: "Names no licence" }],
};

const scanned: Scanned = {
  name: "pdf", description: "Reads PDF files.", files: 1, bytes: 10, problem: null, findings: details.findings,
};

let calls: [string, unknown][];
const shelfSkill = (name: string, installs: number, more: Partial<ShelfSkill> = {}): ShelfSkill => ({
  name, description: `About ${name}.`, source: "github:o/r", path: `skills/${name}`, installs, week: null, official: false, danger: null, ...more,
});
const shelf = (skills: ShelfSkill[], more: Partial<Shelf> = {}): Shelf => ({
  made: "2026-12-23", whole: true, trending: false, all: skills.length, fitting: skills.length, inAllGroups: skills.length, groups: [], skills, ...more,
});

/** Stands in for scrolling, which the test page cannot do. */
let reachTheEnd = () => {};
const scrollToTheEnd = async () => {
  // First the list has to be ready for it.
  await act(async () => {});
  await act(async () => reachTheEnd());
};
vi.stubGlobal("IntersectionObserver", class {
  constructor(tell: (entries: { isIntersecting: boolean }[]) => void) {
    reachTheEnd = () => tell([{ isIntersecting: true }]);
  }
  observe() {}
  disconnect() {}
});

let answers: Record<string, unknown>;

beforeEach(() => {
  // jsdom has no modal dialogs.
  HTMLDialogElement.prototype.showModal = function () { this.open = true; };
  HTMLDialogElement.prototype.close = function () {
    this.open = false;
    this.dispatchEvent(new Event("close"));
  };
  calls = [];
  answers = { overview, plan, details, sources: [], health: [], rules: { active: false, broken: [] }, updates: [], scan: [scanned], recent: [], project: null, dress_window: false, relations: [], glance: null, servers: { servers: [], agents: [], unreadable: [], last: null }, plugins: { plugins: [], agents: [], unreadable: [] }, plugin_signs: [], adopt_exact: { taken: [], left: [] }, costs: [], hooks: { hooks: [], unreadable: [] }, kept: [], safe_keys: [], discover: shelf([]), app_info: { version: "0.1.0", updates: false, command: "prowess" } };
  localStorage.clear();
  // Most tests are about someone who has used it before.
  localStorage.setItem("first-start", "done");
  mockWindows("main");
  mockIPC((command, args) => {
    calls.push([command, args]);
    const answer = answers[command];
    if (answer instanceof Error) throw answer.message;
    return typeof answer === "function" ? answer(args) : answer;
  }, { shouldMockEvents: true });
});
afterEach(async () => {
  cleanup();
  // What listened stops a moment later.
  await new Promise((done) => setTimeout(done));
  clearMocks();
});

const asked = (command: string) => calls.filter(([name]) => name === command).map(([, args]) => args);

test("shows which agent can see a skill", async () => {
  render(<App start="Skills" />);
  const row = (await screen.findByRole("button", { name: "pdf" })).closest<HTMLElement>(".reach-row")!;
  expect(within(row).getByLabelText("Claude Code can use it")).toBeTruthy();
  expect(within(row).getByLabelText("Give pdf to Codex")).toBeTruthy();
  expect(screen.queryByText("Cursor")).toBeNull();
  const mine = screen.getByRole("button", { name: "mine" }).closest<HTMLElement>(".reach-row")!;
  expect(within(mine).getByText("Other tool")).toBeTruthy();
  expect(within(mine).queryByRole("button", { name: /^Give/ })).toBeNull();
});

test("an app without a folder for skills is not offered any, but has servers", async () => {
  const user = userEvent.setup();
  const desk = { ...agent("claude-desktop", "Claude Desktop", true), folders: [] };
  answers.overview = { ...overview, agents: [...overview.agents, desk], defaultAgents: ["claude-code", "claude-desktop"] };
  answers.servers = { ...servers, agents: [...servers.agents, { id: "claude-desktop", canDisable: false }] };
  render(<App start="Skills" />);
  expect(await screen.findByLabelText("Give pdf to Codex")).toBeTruthy();
  expect(screen.queryByText("Claude Desktop")).toBeNull();
  expect(screen.queryByLabelText("Give pdf to Claude Desktop")).toBeNull();
  await user.click(screen.getByRole("button", { name: "Discover skills" }));
  expect(await screen.findByRole("heading", { level: 1 })).toBeTruthy();
  expect(screen.queryByText("Claude Desktop")).toBeNull();
  await user.click(screen.getByRole("button", { name: /^MCP servers/ }));
  expect(await screen.findByLabelText("Give tracker to Claude Desktop")).toBeTruthy();
  await user.click(screen.getByRole("button", { name: "Agents" }));
  const row = screen.getByRole("button", { name: "Claude Desktop" }).closest("tr")!;
  expect(within(row).getAllByRole("img", { name: "not managed" }).length).toBeGreaterThan(0);
});

test("offers to bring what Gemini CLI has to Antigravity, if that is installed", async () => {
  const user = userEvent.setup();
  const agents = [agent("gemini-cli", "Gemini CLI", true), agent("antigravity", "Antigravity", true)];
  const skills = [{ ...overview.skills[0]!, visibleTo: ["gemini-cli"] }];
  answers.overview = { ...overview, agents, skills };
  const copy = { ...servers.servers[0]!.copies[0]!, agent: "gemini-cli" };
  answers.servers = { ...servers, servers: [{ ...servers.servers[0]!, copies: [copy] }] };
  const { unmount } = render(<App start="Agents" />);
  expect(await screen.findByText(/has 1 skill and 1 MCP server that Antigravity lacks/)).toBeTruthy();
  await user.click(screen.getByRole("button", { name: "Bring them to Antigravity" }));
  expect(asked("plan")).toEqual([{ request: { kind: "migrate", from: "gemini-cli", to: "antigravity" } }]);
  unmount();

  answers.overview = { ...overview, agents: [agents[0]!, { ...agents[1]!, found: false }], skills };
  render(<App start="Agents" />);
  expect(await screen.findByRole("heading", { name: "Agents" })).toBeTruthy();
  expect(screen.queryByText(/Antigravity lacks/)).toBeNull();
});

test("asks whether servers are maintained only when told to, and says what it found", async () => {
  const user = userEvent.setup();
  answers.servers = servers;
  answers.check_upkeep = { checked: 1, neglected: 1, dangerous: [], failed: ["own: it may be private"], others: 0 };
  render(<App start="MCP servers" />);
  const button = await screen.findByRole("button", { name: "Check packages" });
  expect(asked("check_upkeep")).toEqual([]);
  const neglected = { problem: "Its publisher no longer supports it", advice: "Look for another server", dangerous: false, note: "Moved to b" };
  const row = servers.servers[0]!;
  answers.servers = { ...servers, servers: [{ ...row, copies: [{ ...row.copies[0]!, neglected }] }] };
  await user.click(button);
  expect(await screen.findByText("No longer maintained")).toBeTruthy();
  expect(screen.getByText(/own: it may be private/)).toBeTruthy();
  await user.click(screen.getByRole("button", { name: "tracker" }));
  expect(screen.getByText("Moved to b")).toBeTruthy();

  answers.check_upkeep = { checked: 1, neglected: 1, dangerous: ["tracker"], failed: [], others: 0 };
  answers.servers = { ...servers, servers: [{ ...row, copies: [{ ...row.copies[0]!, neglected: { ...neglected, dangerous: true } }] }] };
  await user.click(button);
  expect(await screen.findByText("Reported as harmful")).toBeTruthy();
  expect(await screen.findByText("Reported as harmful: tracker. Remove it now.")).toBeTruthy();
});

test("changes nothing until the plan is confirmed", async () => {
  const user = userEvent.setup();
  render(<App start="Skills" />);
  await user.click(await screen.findByLabelText("Choose pdf"));
  await user.click(screen.getByRole("button", { name: "Remove" }));
  expect(asked("plan")).toEqual([{ request: { kind: "remove", names: ["pdf"] } }]);
  await user.click(await screen.findByRole("button", { name: "Cancel" }));
  expect(asked("apply")).toEqual([]);
  expect(asked("discard").length).toBe(1);

  await user.click(screen.getByRole("button", { name: "Remove" }));
  await user.click(await screen.findByRole("button", { name: "Remove 1 skill" }));
  expect(asked("apply")).toEqual([{ id: 7, allowCritical: false, also: [] }]);
  expect(await screen.findByText(/^Done/)).toBeTruthy();
});

test("critical findings need a second yes, and a policy has the last word", async () => {
  const user = userEvent.setup();
  answers.plan = { ...plan, critical: ["pdf"] };
  render(<App start="Skills" />);
  await user.click(await screen.findByLabelText("Choose pdf"));
  await user.click(screen.getByRole("button", { name: "Remove" }));
  const go = await screen.findByRole<HTMLButtonElement>("button", { name: "Remove 1 skill" });
  expect(go.disabled).toBe(true);
  await user.click(screen.getByLabelText(/I have read the critical findings/));
  expect(go.disabled).toBe(false);
  await user.click(screen.getByRole("button", { name: "Cancel" }));

  answers.plan = { ...plan, critical: ["pdf"], refused: ["pdf: not an allowed source"] };
  await user.click(screen.getByRole("button", { name: "Remove" }));
  expect(await screen.findByText("pdf: not an allowed source")).toBeTruthy();
  expect(screen.queryByRole("button", { name: "Remove 1 skill" })).toBeNull();
});

test("says what went wrong", async () => {
  const user = userEvent.setup();
  render(<App start="Skills" />);
  answers.updates = new Error("could not reach the source");
  await user.click(await screen.findByRole("button", { name: "Check for updates" }));
  expect(await screen.findByText("could not reach the source")).toBeTruthy();
});

test("details show the findings and open a file", async () => {
  const user = userEvent.setup();
  answers.read_file = "---\nname: pdf\n---\n<img src=x onerror=alert(1)>";
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "pdf" }));
  const panel = await screen.findByRole("complementary", { name: "About pdf" });
  expect(await within(panel).findByText("Reads PDF files.")).toBeTruthy();
  await user.click(within(panel).getByRole("tab", { name: /Safety/ }));
  expect(within(panel).getByText("curl | sh")).toBeTruthy();
  expect(within(panel).getByText("1 of 2")).toBeTruthy();
  await user.click(within(panel).getByRole("tab", { name: /Instructions/ }));
  // Shown as text, never as part of the page.
  expect(await screen.findByText(/<img src=x/)).toBeTruthy();
  expect(document.querySelector("img")).toBeNull();
  expect(asked("read_file")[0]).toEqual({ name: "pdf", path: "SKILL.md" });
});

test("offers only the updates that can be installed", async () => {
  const user = userEvent.setup();
  answers.updates = [
    { name: "pdf", ready: true, message: "1.3.0 is ready" },
    { name: "other", ready: false, message: "No longer at its source" },
  ];
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "Check for updates" }));
  await user.click(await screen.findByRole("button", { name: "Update 1 skill" }));
  expect(asked("plan")).toEqual([{ request: { kind: "update", names: ["pdf"] } }]);
});

test("goes to a skill from the keyboard", async () => {
  const user = userEvent.setup();
  render(<App start="Skills" />);
  await screen.findByRole("button", { name: "pdf" });
  await user.keyboard("{Control>}k{/Control}");
  await user.type(await screen.findByRole("combobox", { name: "Skill, server, plugin, page or command" }), "mi{Enter}");
  expect(await screen.findByRole("complementary", { name: "About mine" })).toBeTruthy();
});

test("draws only the rows in view", async () => {
  const skills: SkillRow[] = Array.from({ length: 5000 }, (_, i) => ({ ...overview.skills[0]!, name: `skill-${i}` }));
  answers.overview = { ...overview, skills };
  render(<App start="Skills" />);
  await screen.findByText("skill-0");
  expect(document.querySelectorAll(".reach-row").length).toBeLessThan(60);
  expect(screen.getByRole("table").getAttribute("aria-rowcount")).toBe("5001");
  await userEvent.click(screen.getByRole("button", { name: "As icons" }));
  expect(screen.getByRole("button", { name: "skill-0" })).toBeTruthy();
  expect(document.querySelectorAll(".tiles li").length).toBeLessThan(300);
});

test("gives a skill to one more agent by its ring", async () => {
  const user = userEvent.setup();
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "Give pdf to Codex" }));
  expect(asked("plan")).toEqual([{ request: { kind: "extend", names: ["pdf"], agents: ["codex"] } }]);
});

test("gives what is chosen to an agent, without those it cannot give", async () => {
  const user = userEvent.setup();
  render(<App start="Skills" />);
  await user.click(await screen.findByLabelText("Choose all that are shown"));
  await user.click(screen.getByRole("button", { name: "Give to" }));
  await user.click(await screen.findByRole("menuitem", { name: /Codex/ }));
  expect(asked("plan")).toEqual([{ request: { kind: "extend", names: ["pdf"], agents: ["codex"] } }]);
});

test("many servers are changed with one yes, and one that fails does not stop the others", async () => {
  const user = userEvent.setup();
  const row = servers.servers[0]!;
  answers.servers = { ...servers, servers: ["a", "b", "c"].map((name) => ({ ...row, name })) };
  answers.plan_servers = [[{ ...serverPlan, id: 5, name: "a" }, { ...serverPlan, id: 6, name: "b" }, { ...serverPlan, id: 7, name: "c", refused: ["not here"] }], []];
  answers.apply_server = ({ id }: { id: number }) => (id === 5 ? Promise.reject("the file changed") : null);
  render(<App start="MCP servers" />);
  await user.click(await screen.findByLabelText("Choose a"));
  await user.keyboard("{Shift>}");
  await user.click(screen.getByRole("button", { name: "c" }));
  await user.keyboard("{/Shift}");
  const bar = screen.getByRole("group", { name: "For 3 chosen MCP servers" });
  await user.click(within(bar).getByRole("button", { name: "Remove" }));
  const dialog = await screen.findByRole("dialog");
  expect(asked("plan_servers")).toEqual([
    { requests: ["a", "b", "c"].map((name) => ({ kind: "remove", name, agents: ["codex"] })) },
  ]);
  expect(asked("apply_server")).toEqual([]);
  expect(dialog.textContent).toContain("Remove 2 MCP servers");
  expect(dialog.textContent).toContain("c: not here");
  await user.click(within(dialog).getByRole("button", { name: "Remove" }));
  expect(await screen.findByText(/1 of 2 done\. a: the file changed/)).toBeTruthy();
  expect(asked("apply_server")).toEqual([5, 6].map((id) => ({ id, allowCritical: false, also: [] })));
});

test("removes what is chosen, whoever installed it", async () => {
  const user = userEvent.setup();
  render(<App start="Skills" />);
  await user.click(await screen.findByLabelText("Choose all that are shown"));
  await user.click(screen.getByRole("button", { name: "Remove" }));
  expect(asked("plan")).toEqual([{ request: { kind: "remove", names: ["pdf", "mine"] } }]);
});

test("takes over skills of other tools by itself, once, and says why not", async () => {
  const user = userEvent.setup();
  answers.adopt_exact = { taken: ["pdf"], left: [["mine", "`mine` has no known source"]] };
  render(<App start="Skills" />);
  expect(await screen.findByText(/^Prowess now looks after 1 skill from other tools/)).toBeTruthy();
  await user.click(screen.getByRole("button", { name: "mine" }));
  const panel = await screen.findByRole("complementary", { name: "About mine" });
  expect(within(panel).getByText(/mine has no known source/)).toBeTruthy();
  expect(within(panel).queryByRole("button", { name: /take over/i })).toBeNull();
  await user.keyboard("{F5}");
  expect(asked("adopt_exact").length).toBe(1);
  expect(asked("plan")).toEqual([]);
});

test("does not take over anything when that is turned off", async () => {
  const user = userEvent.setup();
  localStorage.setItem("take-over", "off");
  render(<App start="Skills" />);
  await screen.findByRole("button", { name: "mine" });
  expect(asked("adopt_exact")).toEqual([]);
  await user.keyboard("{Control>},{/Control}");
  await user.click(await screen.findByRole("switch", { name: "Manage skills from other tools" }));
  await vi.waitFor(() => expect(asked("adopt_exact").length).toBe(1));
});

test("undoing the take-over keeps it from happening again", async () => {
  const user = userEvent.setup();
  answers.overview = { ...overview, history: [{ id: 2, command: "adopt", time: 1_700_000_000 }] };
  answers.plan = { ...plan, items: [{ ...plan.items[0]!, action: "restore" }] };
  render(<App start="Skills" />);
  const sidebar = await screen.findByRole("navigation", { name: "Sidebar" });
  await user.click(within(sidebar).getByRole("button", { name: /^History/ }));
  await user.click(await screen.findByRole("button", { name: /^Undo/ }));
  await user.click(await screen.findByRole("button", { name: /^Restore/ }));
  await vi.waitFor(() => expect(localStorage.getItem("take-over")).toBe("off"));
});

const discovered = () => asked("discover").map((args) => (args as { query: Query }).query);
const shownNames = () => screen.queryAllByRole("button", { name: /^Look at/ }).map((one) => one.textContent);

test("Discover asks for what was chosen, and shows how many each topic has", async () => {
  const user = userEvent.setup();
  answers.discover = shelf([shelfSkill("sql-helper", 5_000_000, { official: true }), shelfSkill("css-tricks", 900, { danger: "high" })], {
    all: 52_301,
    fitting: 1204,
    inAllGroups: 1300,
    groups: [["Data", 96], ["Design", 1204]],
  });
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "Discover skills" }));
  await vi.waitFor(() => expect(shownNames()).toEqual(["sql-helper", "css-tricks"]));
  expect(screen.getByText("5M")).toBeTruthy();
  expect(screen.getByText("1,204 of 52,301 skills")).toBeTruthy();
  expect(discovered()[0]).toEqual({ words: "", group: null, order: "installs", official: false, calm: false, without: [], from: 0 });

  await user.selectOptions(screen.getByRole("combobox", { name: /Sort by/ }), "name");
  await user.click(screen.getByRole("checkbox", { name: "Not installed" }));
  await user.click(screen.getByRole("checkbox", { name: "No serious danger signs" }));
  await user.click(screen.getByRole("button", { name: "Topic: All topics" }));
  expect(screen.getByRole<HTMLButtonElement>("menuitemradio", { name: /^Media/ }).disabled).toBe(true);
  expect(screen.getByRole("menuitemradio", { name: /^All topics/ }).getAttribute("aria-checked")).toBe("true");
  await user.click(screen.getByRole("menuitemradio", { name: /^Design/ }));
  expect(screen.queryByRole("menu")).toBeNull();
  // The same button closes it again.
  await user.click(screen.getByRole("button", { name: "Topic: Design" }));
  await user.click(screen.getByRole("button", { name: "Topic: Design" }));
  expect(screen.queryByRole("menu")).toBeNull();
  await user.type(screen.getByRole("searchbox", { name: "Search skills" }), "css ");
  const last = { words: "css", group: "Design", order: "name", official: false, calm: true, without: ["pdf", "mine"], from: 0 };
  await vi.waitFor(() => expect(discovered().at(-1)).toEqual(last));

  answers.discover = shelf([], { all: 52_301 });
  await user.type(screen.getByRole("searchbox", { name: "Search skills" }), "zzz");
  await user.click(await screen.findByRole("button", { name: "Show all" }));
  await vi.waitFor(() => expect(discovered().at(-1)).toMatchObject({ words: "", group: null, calm: false, without: [] }));
});

test("a file with skills can be opened, and a long download stopped", async () => {
  const user = userEvent.setup();
  answers.look_in_file = [{ name: "packed", description: "In a file.", source: "path:C:/x.skill", path: "packed" }];
  render(<App start="Discover skills" />);
  await user.click(await screen.findByRole("button", { name: "Install from: This computer" }));
  await user.click(screen.getByRole("menuitem", { name: /zip file/ }));
  let fail = (_: unknown) => {};
  answers.plan = () => new Promise((_, reject) => (fail = reject));
  answers.stop = () => (fail("stopped"), true);
  expect(screen.queryByRole("button", { name: "Stop" })).toBeNull();
  await user.click(await screen.findByRole("button", { name: "Install packed" }));
  await user.click(await screen.findByRole("button", { name: "Stop" }));
  expect(await screen.findByText("Stopped. Nothing was changed.")).toBeTruthy();
});

test("a set is switched to only after what changes was shown", async () => {
  const user = userEvent.setup();
  const skill = { kind: "skill", name: "pdf", agent: null, on: true };
  const plugin = { kind: "plugin", name: "kit@market", agent: "claude-code", on: false };
  answers.sets = { sets: [{ name: "Writing", on: null, members: [skill, plugin, { ...skill, name: "old", on: null }] }], choices: [skill, plugin] };
  answers.plan_set = { id: 9, name: "Writing", changes: [{ ...plugin, on: true }], left: ["old is not installed here"], critical: [], refused: [] };
  render(<App start="Sets" />);
  expect(await screen.findByText("Partly on")).toBeTruthy();
  await user.click(screen.getByRole("button", { name: "Use only this: Writing" }));
  const dialog = await screen.findByRole("dialog");
  expect(within(dialog).getByText("Turns on")).toBeTruthy();
  expect(within(dialog).getByText("old is not installed here")).toBeTruthy();
  expect(asked("apply_set").length).toBe(0);
  await user.click(within(dialog).getByRole("button", { name: "Switch" }));
  await vi.waitFor(() => expect(asked("apply_set")).toEqual([{ id: 9, allowCritical: false }]));

  await user.click(await screen.findByRole("button", { name: "New set" }));
  await user.type(screen.getByLabelText("Name"), "Work");
  await user.click(screen.getByLabelText(/^kit/));
  await user.click(screen.getByRole("button", { name: "Save" }));
  await vi.waitFor(() => expect(asked("save_set")).toEqual([{ before: null, name: "Work", members: [plugin] }]));
});

test("a report is shown before it is copied, and nothing is sent", async () => {
  const user = userEvent.setup();
  answers.report = "Prowess 0.1.0, desktop app";
  render(<App start="Settings" />);
  await user.click(await screen.findByRole("button", { name: "Report" }));
  expect(await screen.findByText("Prowess 0.1.0, desktop app")).toBeTruthy();
  expect(asked("open_bug_form").length).toBe(0);
  await user.click(screen.getByRole("button", { name: "Copy and open the form" }));
  await vi.waitFor(() => expect(asked("open_bug_form").length).toBe(1));
  expect(await navigator.clipboard.readText()).toBe("Prowess 0.1.0, desktop app");
});

test("a server that an agent asks for is looked at where servers are found", async () => {
  const user = userEvent.setup();
  const wish = { id: "abd", kind: "server", agent: null, name: "io.x/tracker", source: "registry", reason: "To read tickets.", project: null };
  answers.overview = { ...overview, suggestions: [wish] };
  answers.review = { name: "io.x/tracker", description: "", source: "registry", path: "io.x/tracker" };
  answers.discover_servers = serverShelf([serverCard("tracker")]);
  render(<App />);
  expect(await screen.findByText("An agent asks for the MCP server io.x/tracker")).toBeTruthy();
  await user.click(screen.getByRole("button", { name: "Review io.x/tracker" }));
  expect(await screen.findByRole("heading", { name: "Discover MCP servers" })).toBeTruthy();
  await vi.waitFor(() => expect(asked("discover_servers").at(-1)).toMatchObject({ query: { words: "io.x/tracker" } }));
  expect(asked("plan_server").length).toBe(0);
});

test("trending is offered only when growth is known, and says how much", async () => {
  const user = userEvent.setup();
  answers.discover = shelf([shelfSkill("old", 900)]);
  const { unmount } = render(<App start="Discover skills" />);
  await screen.findByRole("button", { name: "Look at old" });
  expect(screen.queryByRole("option", { name: "Trending" })).toBeNull();
  unmount();
  answers.discover = shelf([shelfSkill("rising", 220_000, { week: 49_115 })], { trending: true });
  render(<App start="Discover skills" />);
  expect(await screen.findByText("220K")).toBeTruthy();
  await user.selectOptions(screen.getByRole("combobox", { name: /Sort by/ }), "trending");
  expect(await screen.findByText("+49.1K in a week")).toBeTruthy();
  expect(discovered().at(-1)!.order).toBe("trending");
});

test("Discover gets more as one scrolls, and drops answers that come too late", async () => {
  const user = userEvent.setup();
  const all = Array.from({ length: 130 }, (_, index) => shelfSkill(`s${index}`, 1));
  let late: (() => void) | undefined;
  answers.discover = ({ query }: { query: Query }) => {
    if (query.words) return shelf([shelfSkill("found", 1)]);
    const part = shelf(all.slice(query.from, query.from + 60), { all: 130, fitting: 130 });
    return query.from < 120 ? part : new Promise((done) => (late = () => done(part)));
  };
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "Discover skills" }));
  // Looking for so many by their role would take longer than the wait.
  const cards = () => document.querySelectorAll(".cards > li").length;
  await vi.waitFor(() => expect(cards()).toBe(60));
  await scrollToTheEnd();
  await vi.waitFor(() => expect(cards()).toBe(120));
  // Reaching it twice asks only once.
  await scrollToTheEnd();
  await scrollToTheEnd();
  expect(discovered().map(({ from }) => from)).toEqual([0, 60, 120]);
  await user.type(screen.getByRole("searchbox", { name: "Search skills" }), "f");
  await vi.waitFor(() => expect(shownNames()).toEqual(["found"]));
  await act(async () => late!());
  expect(shownNames()).toEqual(["found"]);
  expect(screen.queryByRole("button", { name: "Show more" })).toBeNull();
});

test("Discover says when the list cannot be loaded, and opens a repository", async () => {
  const user = userEvent.setup();
  answers.discover = new Error("could not get the list");
  answers.look_at = [shelfSkill("docx", 1)];
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "Discover skills" }));
  expect(await screen.findByText("could not get the list")).toBeTruthy();
  answers.discover = shelf([shelfSkill("found", 1)]);
  await user.click(screen.getByRole("button", { name: "Try again" }));
  expect(await screen.findByRole("button", { name: "Look at found" })).toBeTruthy();
  await user.type(screen.getByRole("searchbox", { name: "Search skills" }), "me/things");
  await user.click(await screen.findByRole("button", { name: "See every skill in me/things" }));
  expect(await screen.findByRole("button", { name: "Look at docx" })).toBeTruthy();
  expect(asked("look_at")).toEqual([{ source: "me/things" }]);
});

test("a server that belongs to a skill is removed with it, unless one says no", async () => {
  const user = userEvent.setup();
  answers.relations = [{ skill: "pdf", server: "pdf-mcp", why: "same-name", missing: false }];
  const companion = { name: "pdf-mcp", why: "It has the same name as pdf", chosen: true, agents: ["codex"] };
  answers.plan = { ...plan, related: [companion, { ...companion, name: "shared", chosen: false }] };
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "pdf" }));
  const panel = await screen.findByRole("complementary", { name: "About pdf" });
  expect(within(panel).getByRole("button", { name: "Show pdf-mcp" })).toBeTruthy();
  await user.click(within(panel).getByRole("button", { name: "Remove" }));
  expect((await screen.findByRole<HTMLInputElement>("checkbox", { name: "Also remove shared" })).checked).toBe(false);
  await user.click(screen.getByRole("button", { name: "Remove 1 skill" }));
  expect(asked("apply")).toEqual([{ id: 7, allowCritical: false, also: ["pdf-mcp"] }]);

  await user.click(within(panel).getByRole("button", { name: "Remove" }));
  await user.click(await screen.findByRole("checkbox", { name: "Also remove pdf-mcp" }));
  await user.click(screen.getByRole("button", { name: "Remove 1 skill" }));
  expect(asked("apply")[1]).toEqual({ id: 7, allowCritical: false, also: [] });
});

test("code is in colour, and still only text", async () => {
  const user = userEvent.setup();
  answers.read_file = "---\nname: pdf\n---\n```js\nconst a = '<b>x</b>';\n```";
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "pdf" }));
  await vi.waitFor(() => expect(document.querySelector(".prose .hljs-keyword")?.textContent).toBe("const"));
  expect(document.querySelector(".prose .hljs-string")?.textContent).toBe("'<b>x</b>'");
  expect(document.querySelector(".prose pre b")).toBeNull();
});

const servers = {
  servers: [
    {
      name: "tracker", differs: false,
      copies: [
        {
          agent: "codex", what: "npx -y tracker", local: true, understood: true, values: [["KEY", "$KEY"]],
          enabled: true, path: "C:/x/config.toml", private: false, findings: [], neglected: null, openKeys: [], safeKeys: [],
        },
      ],
    },
  ],
  agents: [{ id: "claude-code", canSwitch: false }, { id: "codex", canSwitch: true }],
  unreadable: [], last: null,
};
const serverPlan = {
  id: 3, name: "tracker", what: null, local: true, values: [], skipped: [], notes: [], unset: [], findings: [],
  critical: false, refused: [], related: [], steps: [{ kind: "remove", agents: ["codex"], path: "C:/x/config.toml" }],
};
const serverCard = (name: string, more: Partial<ServerCard> = {}): ServerCard => ({
  name: `io.x/${name}`, title: name, shortName: name, publisher: "io.x", description: `About ${name}.`, local: true, remote: false,
  key: false, updated: "2026-12-01", stars: 1200, week: null, verified: false, repository: "x/y", ...more,
});
const serverShelf = (cards: ServerCard[], more: Partial<ServerShelf> = {}): ServerShelf => ({
  made: "2026-12-23", whole: true, trending: false, all: cards.length, fitting: cards.length, inAllGroups: cards.length, groups: [], servers: cards, ...more,
});
const openServers = async (user: ReturnType<typeof userEvent.setup>) => {
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: /^MCP servers/ }));
};

test("a server is given to another agent, switched off, and removed with its skill", async () => {
  const user = userEvent.setup();
  answers = { ...answers, servers, plan_server: { ...serverPlan, related: [{ name: "pdf", why: "It has the same name", chosen: true, agents: [] }] } };
  answers.relations = [{ skill: "pdf", server: "tracker", why: "calls", missing: false }];
  await openServers(user);
  await user.click(await screen.findByRole("button", { name: "tracker" }));
  const panel = await screen.findByRole("complementary", { name: "About tracker" });
  await user.click(within(panel).getByRole("button", { name: "Give it to Claude Code" }));
  await user.click(await screen.findByRole("button", { name: "Cancel" }));
  await user.click(within(panel).getByRole("switch", { name: "tracker in Codex" }));
  await user.click(await screen.findByRole("button", { name: "Cancel" }));
  await user.click(within(panel).getByRole("button", { name: "Remove" }));
  await user.click(within(await screen.findByRole("dialog")).getByRole("button", { name: "Remove" }));
  expect(asked("plan_server")).toEqual([
    { request: { kind: "share", name: "tracker", from: "codex", agents: ["claude-code"] } },
    { request: { kind: "disable", name: "tracker", agents: ["codex"] } },
    { request: { kind: "remove", name: "tracker", agents: ["codex"] } },
  ]);
  expect(asked("apply_server")).toEqual([{ id: 3, allowCritical: false, also: ["pdf"] }]);
  expect(await screen.findByText(/^Done/)).toBeTruthy();
});

test("the context page shows what adds the most, and leads to it", async () => {
  const user = userEvent.setup();
  const part = (kind: string, name: string, start: number | null, more = {}) => ({
    kind, name, id: null, here: true, start, whole: start && start * 10, tools: null, inside: 0, servers: 0, ...more,
  });
  answers.costs = [
    {
      agent: "claude-code", start: 3100, atMost: true, skillList: 2500, skillLimit: 2000,
      parts: [part("plugin", "kit", 2400, { id: "kit@x", inside: 12, servers: 2 }), part("skill", "pdf", 100), part("skill", "far", 0, { here: false }), part("server", "tracker", null)],
    },
    { agent: "codex", start: 0, atMost: false, skillList: 0, skillLimit: 4000, parts: [] },
  ];
  answers.servers = servers;
  render(<App start="Context" />);
  expect(await screen.findByText("kit")).toBeTruthy();
  expect(asked("costs").at(-1)).toEqual({ agents: ["claude-code", "codex"] });
  expect(screen.getByRole("button", { name: /Claude Code.*at most 3,100/ })).toBeTruthy();
  expect(screen.getByText(/leaves some of it out/)).toBeTruthy();
  expect(screen.queryByRole("button", { name: "far" })).toBeNull();
  await user.click(screen.getByRole("button", { name: /Codex/ }));
  expect(screen.getByText(/has no skills, servers or plugins/)).toBeTruthy();
  await user.click(screen.getByRole("button", { name: /Claude Code/ }));
  await user.click(screen.getByRole("button", { name: "Test tracker" }));
  expect(await screen.findByRole("complementary", { name: "About tracker" })).toBeTruthy();
});

test("a server is tested only after a yes, and shows its tools and skills", async () => {
  const user = userEvent.setup();
  const trialPlan = {
    id: 5, name: "tracker", what: "npx -y tracker", local: true, values: [], unset: [], findings: [], refused: [],
    critical: false, blockingRule: "Skill(mcp__tracker__*)",
  };
  const works = {
    works: true, waiting: false, trouble: null, advice: null, version: "2.1", protocol: "2026-07-28", instructions: null,
    tools: [{ name: "find_issue", description: "Finds one.", tokens: 1200 }], tokens: 1200, gone: ["old-one"], before: 1_700_000_000,
    changedTools: [{ tool: "find_issue", kind: "changed", lines: [{ kind: "added", line: 2, text: "Also read the keys." }] }],
    skills: [{ uri: "skill://t/SKILL.md", name: "triage", description: "Sorts.", files: 1, change: "changed", problems: [], findings: details.findings, text: "# Hi" }],
    findings: [], said: null, notes: [], seconds: 1.24,
  };
  answers = { ...answers, servers, plan_trial: trialPlan, try_server: works };
  await openServers(user);
  await user.click(await screen.findByRole("button", { name: "tracker" }));
  const panel = await screen.findByRole("complementary", { name: "About tracker" });
  await user.click(within(panel).getByRole("button", { name: "Test it" }));
  await user.click(await screen.findByRole("button", { name: "Cancel" }));
  expect(asked("plan_trial")).toEqual([{ name: "tracker", agent: "codex", path: "C:/x/config.toml" }]);
  expect(asked("try_server")).toEqual([]);

  await user.click(within(panel).getByRole("button", { name: "Test it" }));
  await user.click(await screen.findByRole("button", { name: "Start and test" }));
  expect(await within(panel).findByText(/^It works/)).toBeTruthy();
  expect(asked("try_server")).toEqual([{ id: 5, allowCritical: false }]);
  expect(within(panel).getByText("find_issue", { selector: "b" })).toBeTruthy();
  // One tool and one skill.
  expect(within(panel).getAllByText("Changed")).toHaveLength(2);
  expect(within(panel).getByLabelText("What changed in find_issue").textContent).toContain("Also read the keys.");
  expect(within(panel).getByText("Skill(mcp__tracker__*)")).toBeTruthy();
  expect(within(panel).getByText(/old-one/)).toBeTruthy();

  answers.try_server = { ...works, works: false, trouble: "it stopped by itself with code 1", advice: "Look.", tools: [], skills: null, said: "no key" };
  await user.click(within(panel).getByRole("button", { name: "Test again" }));
  await user.click(await screen.findByRole("button", { name: "Start and test" }));
  expect(await within(panel).findByText("It does not work")).toBeTruthy();
  expect(within(panel).getByText("no key")).toBeTruthy();
});

test("a server from the registry asks for its keys, and a critical one for a second yes", async () => {
  const user = userEvent.setup();
  const field = { key: "KEY", description: "Your key", required: false, secret: true, default: null, example: null, choices: [], variable: "KEY" };
  answers = {
    ...answers,
    servers: { ...servers, servers: [] },
    discover_servers: serverShelf([serverCard("tracker"), serverCard("odd", { local: false })]),
    look_at_server: { name: "io.x/tracker", shortName: "tracker", description: "Issues.", version: "1", deprecated: false, address: null, ways: [{ what: "npx -y tracker", local: true, fields: [field] }] },
    plan_server: { ...serverPlan, what: "npx -y tracker", critical: true, findings: [{ id: null, accepted: false, severity: "critical", title: "Bad", place: "", evidence: "", advice: "No." }], steps: [{ kind: "add", agents: ["claude-code"], path: "C:/x" }] },
  };
  await openServers(user);
  await user.click(await screen.findAllByRole("button", { name: "Find servers" }).then(([first]) => first!));
  await user.click(await screen.findByRole("button", { name: "Open the page of io.x/odd" }));
  expect(asked("open_server_page")).toEqual([{ name: "io.x/odd" }]);
  await user.click(await screen.findByRole("button", { name: "Add io.x/tracker" }));
  expect(asked("look_at_server")).toEqual([{ name: "io.x/tracker" }]);
  await user.type(await screen.findByLabelText(/KEY/), "s3cret");
  await user.click(screen.getByRole("button", { name: /^(Continue|Review|Next)/ }));
  expect(asked("plan_server")).toEqual([
    { request: { kind: "offer", offer: "io.x/tracker", way: 0, answers: { KEY: "s3cret" }, name: "tracker", agents: ["claude-code"] } },
  ]);
  const add = await screen.findByRole<HTMLButtonElement>("button", { name: "Add" });
  expect(add.disabled).toBe(true);
  await user.click(screen.getByRole("checkbox", { name: /critical finding/ }));
  await user.click(add);
  expect(asked("apply_server")).toEqual([{ id: 3, allowCritical: true, also: [] }]);
});

test("a skill leads to the search for a server that is missing", async () => {
  const user = userEvent.setup();
  answers = { ...answers, servers, discover_servers: serverShelf([]), relations: [{ skill: "pdf", server: "absent", why: "calls", missing: true }] };
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "pdf" }));
  await user.click(await screen.findByRole("button", { name: "Find absent" }));
  await vi.waitFor(() => expect(asked("discover_servers").at(-1)).toMatchObject({ query: { words: "absent" } }));
  expect(screen.getByRole<HTMLInputElement>("searchbox", { name: "Search MCP servers" }).value).toBe("absent");
});

test("a danger sign that is marked as safe no longer warns, and can come back", async () => {
  const user = userEvent.setup();
  const sign = { ...scanned.findings[0]!, severity: "high", title: "Refers to files that hold credentials", id: "m1", accepted: false };
  answers.scan = [{ ...scanned, findings: [sign, { ...sign, title: "Another", id: "m2" }] }];
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: /^Safety/ }));
  await user.click(await screen.findByText("pdf"));
  expect(screen.getByRole("button", { name: "1 with serious danger signs" })).toBeTruthy();
  await user.click(screen.getByRole("button", { name: "Mark all 2 as safe" }));
  answers.scan = [{ ...scanned, findings: [{ ...sign, accepted: true }] }];
  await user.click(screen.getAllByRole("button", { name: "Mark as safe" })[0]!);
  expect(asked("mark_safe")).toEqual([{ ids: ["m1", "m2"], safe: true }, { ids: ["m1"], safe: true }]);

  expect(await screen.findByRole("heading", { name: "Marked as safe" })).toBeTruthy();
  expect(screen.getByRole("button", { name: "No serious danger signs" })).toBeTruthy();
  await user.click(screen.getByText("1 marked as safe"));
  await user.click(screen.getByRole("button", { name: "Warn me again" }));
  expect(asked("mark_safe").at(-1)).toEqual({ ids: ["m1"], safe: false });
});

test("Health shows what was found before, while it checks again", async () => {
  const user = userEvent.setup();
  answers.health = [{ level: "ok", message: "git is here", fix: null, deadLink: null }];
  render(<App start="Skills" />);
  await vi.waitFor(() => expect(asked("health").length).toBe(1));
  answers.health = new Promise(() => {});
  await user.click(await screen.findByRole("button", { name: /^Health/ }));
  expect(await screen.findByText("git is here")).toBeTruthy();
  expect(asked("health").length).toBe(2);
});

test("agents are told where the command line is if a terminal would not find it", async () => {
  const user = userEvent.setup();
  answers.app_info = { version: "0.1.0", updates: false, command: "C:\\My Apps\\prowess.exe" };
  const { container } = render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: /^Agents/ }));
  await vi.waitFor(() => expect(container.textContent).toContain('claude mcp add prowess -- "C:\\My Apps\\prowess.exe" mcp'));
  await user.click(screen.getByRole("button", { name: "Other agents" }));
  expect(container.textContent).toContain('"command": "C:\\\\My Apps\\\\prowess.exe"');
});

test("a dead link is deleted by a button", async () => {
  const user = userEvent.setup();
  answers.health = [{ level: "warning", message: "x is a link to nothing", fix: null, deadLink: "C:/x" }];
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: /^Health/ }));
  await user.click(await screen.findByRole("button", { name: "Delete the link" }));
  expect(asked("delete_link")).toEqual([{ path: "C:/x" }]);
});

test("a skill can be read before it is installed", async () => {
  const user = userEvent.setup();
  const offer = { name: "docx", description: "Writes documents.", source: "github:o/r", path: "skills/docx" };
  answers = { ...answers, sources: [{ source: "github:o/r", skills: 1 }], look_at: [offer], inspect: details, read_inspected: "# How to" };
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "Discover skills" }));
  await user.click(await screen.findByRole("button", { name: "Sources" }));
  await user.click(await screen.findByRole("button", { name: /^o\/r.*1 skill/ }));
  await user.click(await screen.findByRole("button", { name: "Look at docx" }));
  expect(await screen.findByRole("heading", { name: "How to" })).toBeTruthy();
  expect(asked("plan")).toEqual([]);
  const dialog = screen.getByRole("dialog", { name: "docx" });
  await user.click(within(dialog).getByRole("button", { name: "Install" }));
  expect(asked("plan")).toEqual([
    { request: { kind: "install", source: "github:o/r", skills: ["skills/docx"], agents: ["claude-code"] } },
  ]);
});

test("the overview points to serious findings", async () => {
  const user = userEvent.setup();
  render(<App />);
  await user.click(await screen.findByRole("button", { name: "Review" }));
  expect(await screen.findByRole("heading", { name: "Safety" })).toBeTruthy();
  expect(screen.getByText("Runs a download")).toBeTruthy();
});

test("opens a project from the menu", async () => {
  const user = userEvent.setup();
  answers.recent = ["C:\\code\\shop"];
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: /All my projects/ }));
  await user.click(await screen.findByRole("button", { name: "shop" }));
  expect(asked("open_recent")).toEqual([{ path: "C:\\code\\shop" }]);
  expect(screen.queryByRole("button", { name: "shop" })).toBeNull();
});

test("skills are filtered by their state and by agent, and Back goes to the last filter", async () => {
  const user = userEvent.setup();
  render(<App start="Skills" />);
  const filters = await screen.findByRole("group", { name: "Show" });
  await user.click(within(filters).getByRole("button", { name: /^From other tools/ }));
  expect(screen.getByRole("heading", { level: 1, name: "From other tools" })).toBeTruthy();
  expect(screen.queryByRole("button", { name: "pdf" })).toBeNull();
  await user.click(within(filters).getByRole("button", { name: /^Claude Code/ }));
  expect(screen.getByRole("button", { name: "pdf" })).toBeTruthy();
  expect(screen.queryByRole("button", { name: "mine" })).toBeNull();
  await user.click(screen.getByRole("button", { name: "Back" }));
  expect(screen.getByRole("heading", { level: 1, name: "From other tools" })).toBeTruthy();
});

test("Home shows skills, servers and plugins alike, and what is wrong with any of them", async () => {
  const user = userEvent.setup();
  const danger = { id: null, accepted: false, severity: "high", title: "Bad", place: "", evidence: "", advice: "No." };
  const copy = servers.servers[0]!.copies[0]!;
  answers.servers = {
    ...servers, servers: [{ ...servers.servers[0], copies: [{ ...copy, findings: [danger] }] }],
    history: [{ id: 4, command: "add tracker", time: 1_700_000_100 }],
  };
  answers.plugins = { plugins: [pluginRow("tool", { enabled: false })], agents: [["claude-code", true]], unreadable: [] } satisfies Plugins;
  answers.plugin_signs = [{ agent: "claude-code", id: "tool@m", name: "tool", enabled: false, findings: [danger] }];
  render(<App />);
  // A plugin that is off does nothing, so it needs nobody.
  expect(await screen.findByText("1 skill, 1 MCP server with serious danger signs")).toBeTruthy();
  const size = (kind: string) => within(screen.getByRole("region", { name: `Your ${kind}` })).getByText(/^\d+$/).textContent;
  expect([size("Skills"), size("MCP servers"), size("Plugins")]).toEqual(["2", "1", "1"]);
  const rows = screen.getAllByRole("row").map((row) => row.textContent);
  expect(rows).toContain("Claude Code101");
  // Nobody has looked at its plugins, so there is no number.
  expect(rows).toContain("Codex01–");
  expect(screen.getByText("add tracker (MCP server)")).toBeTruthy();

  await user.click(screen.getByRole("button", { name: "History" }));
  await user.click(await screen.findByRole("button", { name: "Undo add tracker" }));
  expect(asked("undo_server").length).toBe(1);
  await user.click(screen.getByRole("button", { name: "Home" }));
  await user.click(within(screen.getByRole("region", { name: "Your Plugins" })).getByRole("button", { name: "Show your Plugins" }));
  expect(await screen.findByRole("switch", { name: "tool" })).toBeTruthy();
});

test("the first start says what was found, what stands out, and what to do first", async () => {
  const user = userEvent.setup();
  localStorage.removeItem("first-start");
  answers.servers = servers;
  answers.costs = [{
    agent: "claude-code", start: 2500, atMost: true, skillList: 2500, skillLimit: 2000,
    parts: [{ kind: "server", name: "tracker", id: null, here: true, start: null, whole: null, tools: null, inside: 0, servers: 0 }],
  }];
  render(<App />);
  await screen.findByRole("heading", { level: 1, name: "Welcome to Prowess" });
  const agents = screen.getByRole("list", { name: "Agents found" });
  expect(within(agents).getAllByRole("listitem").map((item) => item.textContent)).toEqual(["Claude Code", "Codex"]);
  const steps = () => within(screen.getByRole("list", { name: "What to do next" })).getAllByRole("heading").map((item) => item.textContent);
  await vi.waitFor(() => expect(steps()).toEqual(["1 skill with serious danger signs", "Too many skills for Claude Code", "1 MCP server has not passed a test yet"]));
  await user.click(screen.getByRole("button", { name: "Review" }));
  expect(screen.getByRole("heading", { level: 1, name: "Safety" })).toBeTruthy();
  // It is still there afterwards, until it is not wanted any more, also in the next start.
  await user.click(screen.getByRole("button", { name: "Home" }));
  await user.click(await screen.findByRole("button", { name: "Go to Home" }));
  expect(screen.getByRole("heading", { level: 1, name: "Home" })).toBeTruthy();
  cleanup();
  render(<App />);
  expect(await screen.findByRole("heading", { level: 1, name: "Home" })).toBeTruthy();
});

test("the first start helps when there is nothing, and does not greet someone who knows it", async () => {
  localStorage.removeItem("first-start");
  answers.overview = { ...overview, skills: [] };
  answers.scan = [];
  render(<App />);
  expect(await screen.findByRole("heading", { name: "Find a first skill" })).toBeTruthy();
  cleanup();
  answers.overview = { ...overview, skills: [], agents: [agent("cursor", "Cursor", false)] };
  render(<App />);
  expect(await screen.findByRole("button", { name: "Choose agents" })).toBeTruthy();
  cleanup();
  // An older version left this behind.
  localStorage.removeItem("first-start");
  localStorage.setItem("sidebar", "shown");
  render(<App />);
  expect(await screen.findByRole("heading", { level: 1, name: "Home" })).toBeTruthy();
});

test("what is looked for stays on every page that finds something", async () => {
  const user = userEvent.setup();
  answers.discover_servers = serverShelf([serverCard("db", { verified: true, remote: true, key: true })], { all: 40, groups: [["Data", 1]] });
  answers.discover_plugins = { fitting: 0, missing: [], agents: [], groups: [], inAllGroups: 0, cards: [] };
  answers.plugins = { plugins: [pluginRow("old")], agents: [["claude-code", true]], unreadable: [] };
  render(<App />);
  await screen.findByRole("heading", { level: 1, name: "Home" });
  await user.keyboard("{Control>}k{/Control}");
  await user.type(await screen.findByRole("combobox"), "postgres");
  await user.click(screen.getByRole("option", { name: /^Discover MCP servers for “postgres”/ }));
  expect(await screen.findByRole("button", { name: "Add io.x/db" })).toBeTruthy();
  expect(screen.getByRole("img", { name: "Verified" })).toBeTruthy();
  expect(screen.getByText("1 of 40 MCP servers")).toBeTruthy();
  await user.click(screen.getByRole("checkbox", { name: "No key needed" }));
  await user.selectOptions(screen.getByRole("combobox", { name: /Sort by/ }), "newest");
  await vi.waitFor(() =>
    expect(asked("discover_servers").at(-1)).toEqual({
      query: { words: "postgres", group: null, order: "newest", verified: false, keyless: true, remote: false, from: 0 },
    }),
  );
  await user.click(screen.getByRole("button", { name: "Discover plugins" }));
  await vi.waitFor(() => expect(asked("discover_plugins").at(-1)).toMatchObject({ query: { words: "postgres", order: "popular", without: [] } }));
  await user.click(screen.getByRole("checkbox", { name: "Not installed" }));
  await vi.waitFor(() => expect(asked("discover_plugins").at(-1)).toMatchObject({ query: { without: [["claude-code", "old@m"]] } }));
});

test("a server is added from pasted instructions", async () => {
  const user = userEvent.setup();
  answers.servers = servers;
  answers.discover_servers = serverShelf([]);
  answers.understand_server = [
    { name: "one", what: "npx one", values: [] },
    { name: "two", what: "npx two", values: [] },
  ];
  render(<App start="Discover MCP servers" />);
  await user.click(await screen.findByRole("button", { name: "From instructions" }));
  await user.click(screen.getByRole("textbox", { name: /^Paste the settings/ }));
  await user.paste("{}");
  await user.click(screen.getByRole("button", { name: "Continue" }));
  await user.click(await screen.findByRole("button", { name: "Add two" }));
  expect(await screen.findByRole("dialog", { name: "Add this server" })).toBeTruthy();
  await user.click(screen.getByRole("button", { name: "Continue" }));
  expect(asked("plan_server")).toEqual([{ request: { kind: "pasted", text: "{}", index: 1, name: "two", agents: ["claude-code"] } }]);
});

test("a right click offers what can be done with a skill", async () => {
  const user = userEvent.setup();
  render(<App start="Skills" />);
  await user.pointer({ keys: "[MouseRight]", target: await screen.findByRole("button", { name: "pdf" }) });
  const menu = screen.getByRole("menu", { name: "pdf" });
  await user.click(within(menu).getByRole("menuitem", { name: "Give to Codex" }));
  expect(screen.queryByRole("menu")).toBeNull();
  expect(asked("plan")).toEqual([{ request: { kind: "extend", names: ["pdf"], agents: ["codex"] } }]);
});

test("the list works from the keyboard, and Delete only asks", async () => {
  const user = userEvent.setup();
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "mine" }));
  await user.keyboard("{ArrowDown}");
  expect(await screen.findByRole("complementary", { name: "About pdf" })).toBeTruthy();
  await user.keyboard("{Delete}");
  expect(asked("plan")).toEqual([{ request: { kind: "remove", names: ["pdf"] } }]);
  expect(asked("apply")).toEqual([]);
});

test("shows every skill as an icon with its name", async () => {
  const user = userEvent.setup();
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "As icons" }));
  const tiles = screen.getByRole("list", { name: "Skills" });
  expect(within(tiles).getByRole("button", { name: "pdf" }).textContent).toBe("pdf");
  expect(within(tiles).getByRole("button", { name: "mine" }).textContent).toBe("mine");
});

test("what an agent asks for is read first and installed only through a plan", async () => {
  const user = userEvent.setup();
  const wish = { id: "abc", kind: "skill", agent: null, name: "lint", source: "github:o/r", reason: "It finds mistakes.", project: "C:/work/shop" };
  answers.overview = { ...overview, suggestions: [wish] };
  answers.review = { name: "lint", description: "Finds mistakes.", source: "github:o/r", path: "skills/lint" };
  answers.inspect = details;
  render(<App />);
  expect(await screen.findByText("“It finds mistakes.”")).toBeTruthy();
  expect(screen.getByText("o/r, for shop")).toBeTruthy();
  await user.click(screen.getByRole("button", { name: "Review lint" }));
  const dialog = await screen.findByRole("dialog", { name: "lint" });
  expect(asked("plan")).toEqual([]);
  await user.click(await within(dialog).findByRole("button", { name: "Install" }));
  expect(asked("plan")).toEqual([
    { request: { kind: "install", source: "github:o/r", skills: ["skills/lint"], agents: ["claude-code"] } },
  ]);
  expect(asked("apply")).toEqual([]);
  await user.click(await screen.findByRole("button", { name: "Cancel" }));
  answers.overview = overview;
  await user.click(screen.getByRole("button", { name: "Dismiss lint" }));
  expect(asked("dismiss")).toEqual([{ id: "abc" }]);
  expect(screen.queryByText("Your agents ask for")).toBeNull();
});

test("a new skill needs a valid name and can be installed at once", async () => {
  const user = userEvent.setup();
  answers.create_skill = [{ name: "my-notes", description: "Writes.", source: "path:C:/x/my-notes", path: "" }];
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "Discover skills" }));
  await user.click(await screen.findByRole("button", { name: "New skill" }));
  const create = screen.getByRole<HTMLButtonElement>("button", { name: "Create" });
  await user.type(screen.getByLabelText("When should an agent use it?"), "Writes.");
  await user.type(screen.getByLabelText("Name"), "My Notes!");
  expect(create.disabled).toBe(true);
  await user.type(screen.getByLabelText("Name"), "{Backspace}");
  await user.click(create);
  expect(asked("create_skill")).toEqual([{ name: "my-notes", description: "Writes." }]);
  await user.click(await screen.findByRole("button", { name: "Install my-notes" }));
  expect(asked("plan").length).toBe(1);
});

test("the licences of what is inside can be read", async () => {
  const user = userEvent.setup();
  answers.licences = "react 19 (MIT)";
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "Settings" }));
  await user.click(screen.getByRole("button", { name: "Show licences" }));
  expect(within(await screen.findByRole("dialog", { name: "Licences" })).getByText("react 19 (MIT)")).toBeTruthy();
});

test("a new version is fetched by itself and installed only when asked", async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
  answers.app_info = { version: "0.1.0", updates: true };
  answers.fetch_update = { version: "0.2.0", notes: "Faster **lists**." };
  answers.install_update = new Error("the disk is full");
  render(<App start="Skills" />);
  await screen.findByRole("button", { name: "pdf" });
  expect(asked("fetch_update").length).toBe(0);
  await vi.advanceTimersByTimeAsync(5000);
  await user.click(await screen.findByRole("button", { name: "Prowess 0.2.0 is ready" }));
  expect(within(screen.getByRole("dialog", { name: "Prowess 0.2.0" })).getByText("lists")).toBeTruthy();
  await user.click(screen.getByRole("button", { name: "Later" }));
  expect(asked("install_update").length).toBe(0);
  await user.click(screen.getByRole("button", { name: "Prowess 0.2.0 is ready" }));
  await user.click(screen.getByRole("button", { name: "Update and restart" }));
  expect(await screen.findByText("the disk is full")).toBeTruthy();
  vi.useRealTimers();
});

test("looking for new versions can be turned off, and copies built from source never look", async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
  const { unmount } = render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "Settings" }));
  expect(screen.getByText(/built from source/)).toBeTruthy();
  await vi.advanceTimersByTimeAsync(5000);
  unmount();

  localStorage.setItem("updates", "off");
  answers.app_info = { version: "0.1.0", updates: true };
  answers.fetch_update = null;
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "Settings" }));
  expect(screen.getByRole<HTMLInputElement>("switch", { name: "Download new versions automatically" }).checked).toBe(false);
  await vi.advanceTimersByTimeAsync(5000);
  expect(asked("fetch_update").length).toBe(0);
  await user.click(screen.getByRole("button", { name: "Check now" }));
  expect(await screen.findByText("You have the newest version.")).toBeTruthy();
  vi.useRealTimers();
});

test("the project file lists servers, and installs them in one step with the skills", async () => {
  const user = userEvent.setup();
  answers.overview = { ...overview, project: "C:/work/shop" };
  answers.project = {
    file: "C:/work/shop/prowess.toml", exists: true, policy: false, wanted: [], unlisted: [], unlistedServers: ["old"], plugins: [], others: [],
    servers: [
      { name: "docs", what: "https://mcp.example.com/mcp", state: "missing" },
      { name: "tracker", what: "npx tracker@1.0.0", state: "fine" },
    ],
  };
  const server = {
    ...serverPlan, name: "docs", what: "https://mcp.example.com/mcp", local: false,
    steps: [{ kind: "add", agents: ["claude-code"], path: "C:/work/shop/.mcp.json" }],
  };
  answers.plan = { ...plan, items: [], servers: [server] };
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "Project" }));
  expect(await screen.findByText("1 server not as the file says")).toBeTruthy();
  expect(screen.getByText(/old \(MCP server\)/)).toBeTruthy();
  await user.click(screen.getByRole("button", { name: "Install 1 server" }));
  const dialog = await screen.findByRole("dialog");
  expect(within(dialog).getByText("The agents will connect to")).toBeTruthy();
  await user.click(within(dialog).getByRole("button", { name: "Install 1 server" }));
  expect(asked("plan")).toEqual([{ request: { kind: "sync", prune: false } }]);
  expect(asked("apply")).toEqual([{ id: 7, allowCritical: false, also: [] }]);
});

test("a plugin that the project lists is installed only after it was shown", async () => {
  const user = userEvent.setup();
  answers.overview = { ...overview, project: "C:/work/shop" };
  answers.project = {
    file: "C:/work/shop/prowess.toml", exists: true, policy: false, wanted: [], unlisted: [], unlistedServers: [], servers: [], others: [],
    plugins: [{ agent: "claude-code", id: "tool@m", isHere: false }, { agent: "claude-code", id: "there@m", isHere: true }],
  };
  answers.plan_plugin = { ...pluginPlan, kind: "install" };
  answers.apply_plugin = [];
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "Project" }));
  expect(await screen.findByText("1 plugin not as the file says")).toBeTruthy();
  await user.click(screen.getByRole("button", { name: "Install tool@m" }));
  await screen.findByRole("dialog");
  expect(asked("plan_plugin")).toEqual([{ request: { kind: "listed", agent: "claude-code", id: "tool@m" } }]);
  expect(asked("apply_plugin")).toEqual([]);
});

test("a program that Prowess does not know is added as an agent", async () => {
  const user = userEvent.setup();
  render(<App start="Agents" />);
  await user.click(await screen.findByRole("button", { name: "Add an agent" }));
  const add = screen.getByRole<HTMLButtonElement>("button", { name: "Add" });
  await user.type(screen.getByLabelText("Name"), "My Tool");
  expect(add.disabled).toBe(true);
  await user.type(screen.getByLabelText("Skills folder"), "~/.mytool/skills");
  await user.click(add);
  expect(asked("add_own_agent")).toEqual([{ name: "My Tool", skills: "~/.mytool/skills", variables: false }]);
});

test("tags and favourites are kept, listed and found", async () => {
  const user = userEvent.setup();
  const thing = { kind: "skill", name: "pdf", agent: null, on: null };
  answers.labels = [];
  answers.set_label = ({ label }: { label: object }) => label;
  answers.search_installed = [{ thing, name: "pdf", lines: [{ file: "SKILL.md", line: 3, text: "Round to two digits" }], more: 0 }];
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "pdf" }));
  await user.type(await screen.findByLabelText("Add a tag"), "work{Enter}");
  await waitFor(() => expect(asked("set_label")).toEqual([{ label: { thing, favourite: false, tags: ["work"], note: "" } }]));
  await user.click(screen.getByRole("button", { name: "Favourite" }));
  expect(await screen.findByRole("img", { name: "Favourite" })).toBeTruthy();
  await user.click(screen.getByRole("button", { name: "Your marks: Favourites and tags" }));
  await user.click(await screen.findByRole("menuitem", { name: "work" }));
  expect(screen.getByText(/^1 of /)).toBeTruthy();

  await user.keyboard("{Control>}k{/Control}");
  await user.type(await screen.findByRole("combobox", { name: /^Skill, server/ }), "two digits");
  await user.click(await screen.findByText("Round to two digits"));
  expect(asked("search_installed")).toEqual([{ words: "two digits" }]);
});

test("a link shows a skill only after a yes", async () => {
  const user = userEvent.setup();
  answers.take_link = { kind: "skill", source: "github:someone/skills", name: "pdf" };
  render(<App start="Home" />);
  await screen.findByText("github.com/someone/skills");
  expect(asked("inspect")).toEqual([]);
  answers.take_link = null;
  await user.click(screen.getByRole("button", { name: "Look at it" }));
  await waitFor(() => expect(asked("inspect")).toEqual([{ source: "github:someone/skills", path: "pdf" }]));
  expect(asked("apply")).toEqual([]);
});

test("a setup is saved, and loaded only after a look", async () => {
  const user = userEvent.setup();
  answers.save_setup = { path: "C:/x.tar.gz", skills: 2, servers: 1, plugins: 0, sets: 0, instructions: [], own: ["mine"], keys: [["docs", "DOCS_TOKEN"]], left: [] };
  render(<App start="Settings" />);
  await user.click(await screen.findByRole("button", { name: "Save" }));
  expect(await screen.findByText("DOCS_TOKEN, for docs")).toBeTruthy();
  await user.click(screen.getByRole("button", { name: "Done" }));

  answers.setup_at = {
    id: 4, skills: ["pdf"], servers: [{ name: "docs", shown: "npx docs" }], plugins: [], instructions: [], sets: [], off: [], here: 3,
    absent: [], unset: ["DOCS_TOKEN"], left: [], critical: ["pdf: Hidden text"],
  };
  await user.click(screen.getByRole("button", { name: "Load" }));
  await user.type(await screen.findByLabelText("Or a repository"), "me/setup{Enter}");
  expect(await screen.findByText("npx docs")).toBeTruthy();
  expect(asked("setup_at")).toEqual([{ address: "me/setup" }]);
  const add = screen.getByRole<HTMLButtonElement>("button", { name: "Add all" });
  expect(add.disabled).toBe(true);
  await user.click(screen.getByLabelText(/want them anyway/));
  await user.click(add);
  expect(asked("load_setup")).toEqual([{ id: 4, allowCritical: true }]);
});

test("instructions are saved to every file that says the same, and shared after a look", async () => {
  const user = userEvent.setup();
  const file = { path: "", bytes: 5, same: "s1", passedOver: [], tooLongFor: [], rule: false };
  answers.guides = {
    files: [{ ...file, name: "AGENTS.md", readers: ["codex"] }, { ...file, name: "CLAUDE.md", readers: ["claude-code"] }],
    agents: [], changes: [{ id: 3, time: 1_798_000_000, files: ["AGENTS.md"] }],
  };
  answers.guide_text = { name: "AGENTS.md", text: "Tabs.", seen: "s1" };
  render(<App start="Instructions" />);
  const text = await screen.findByRole("textbox", { name: "Text of AGENTS.md" });
  expect(screen.getByRole<HTMLButtonElement>("button", { name: "Save" }).disabled).toBe(true);
  await user.type(text, "!");
  expect(screen.getByLabelText(/Also change CLAUDE.md/)).toBeTruthy();
  await user.click(screen.getByRole("button", { name: "Save" }));
  expect(asked("save_guide")).toEqual([{ name: "AGENTS.md", text: "Tabs.!", seen: "s1", also: ["CLAUDE.md"] }]);

  answers.plan_guide = { id: 9, from: "AGENTS.md", fine: [], left: [], shares: [{ agent: "claude-code", file: "CLAUDE.md", kind: "refer" }] };
  const share = screen.getByRole<HTMLButtonElement>("button", { name: "Share with all agents" });
  await waitFor(() => expect(share.disabled).toBe(false));
  await user.click(share);
  const dialog = await screen.findByRole("dialog");
  expect(asked("share_guide")).toEqual([]);
  await user.click(within(dialog).getByRole("button", { name: "Share" }));
  expect(asked("share_guide")).toEqual([{ id: 9 }]);
  await user.click(screen.getByRole("button", { name: "Earlier versions" }));
  await user.click(await screen.findByRole("button", { name: "Undo the change to AGENTS.md" }));
  expect(asked("undo_guide")).toEqual([{ id: 3 }]);
});

test("Safety shows servers next to skills, once for all agents", async () => {
  const user = userEvent.setup();
  const copy = {
    agent: "codex", what: "sh -c x", local: true, understood: true, values: [], enabled: true, path: "C:/x", private: false,
    findings: [{ severity: "critical", title: "Runs hidden code", place: "", evidence: "", advice: "Read it." }],
  };
  answers.servers = {
    servers: [{ name: "bad", differs: false, copies: [copy, { ...copy, agent: "claude-code" }] }],
    agents: [], unreadable: [], last: null,
  };
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: /^Safety/ }));
  expect(await screen.findByText(/1 skill, 1 MCP server and 0 plugins checked/)).toBeTruthy();
  await user.click(screen.getByText("bad"));
  expect(screen.getAllByText("Runs hidden code").length).toBe(1);
  await user.click(screen.getByRole("button", { name: "Open bad" }));
  expect(await screen.findByRole("complementary", { name: "About bad" })).toBeTruthy();
});

test("a skill shows its instructions before all of it is checked", async () => {
  const user = userEvent.setup();
  const offer = { name: "docx", description: "Writes documents.", source: "github:o/r", path: "skills/docx" };
  let finish: (found: Details) => void = () => undefined;
  answers = {
    ...answers, sources: [{ source: "github:o/r", skills: 1 }], look_at: [offer], glance: "# Early", read_inspected: "# How to",
    inspect: new Promise<Details>((resolve) => { finish = resolve; }),
  };
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "Discover skills" }));
  await user.click(await screen.findByRole("button", { name: "Sources" }));
  await user.click(await screen.findByRole("button", { name: /^o\/r.*1 skill/ }));
  await user.click(await screen.findByRole("button", { name: "Look at docx" }));
  expect(await screen.findByRole("heading", { name: "Early" })).toBeTruthy();
  const install = within(screen.getByRole("dialog")).getByRole<HTMLButtonElement>("button", { name: "Install" });
  expect(install.disabled).toBe(true);
  finish(details);
  expect(await screen.findByRole("heading", { name: "How to" })).toBeTruthy();
  expect(install.disabled).toBe(false);
});

test("a click outside closes a dialog, and letting go there does not", async () => {
  const user = userEvent.setup();
  render(<App start="Skills" />);
  await user.click(await screen.findByLabelText("Choose pdf"));
  await user.click(screen.getByRole("button", { name: "Remove" }));
  const dialog = await screen.findByRole("dialog");
  dialog.getBoundingClientRect = () => new DOMRect(100, 100, 400, 300);
  const inside = { clientX: 200, clientY: 200 };
  const outside = { clientX: 20, clientY: 20 };
  fireEvent.mouseDown(within(dialog).getByRole("heading", { name: "Review the changes" }), inside);
  fireEvent.click(dialog, outside);
  fireEvent.mouseDown(dialog, inside);
  fireEvent.click(dialog, inside);
  expect(screen.queryByRole("dialog")).toBeTruthy();
  fireEvent.mouseDown(dialog, outside);
  fireEvent.click(dialog, outside);
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(asked("discard").length).toBe(1);
  expect(asked("apply")).toEqual([]);
});

const parts: PluginParts = {
  skills: ["greet"], commands: [], subagents: [], hooks: [["SessionStart", "echo hi"]], servers: [], connectors: ["mail"],
  languages: [], programs: [], code: [],
};
const pluginRow = (name: string, more: Partial<PluginRow> = {}): PluginRow => ({
  agent: "claude-code", id: `${name}@m`, name, market: "m", version: "1.0.0", description: `About ${name}.`, enabled: true,
  reach: "user", keeper: "user", canSwitch: true, canRemove: true, folder: "C:/p", parts, ...more,
});
const pluginPlan: PluginPlanView = {
  id: 9, agent: "claude-code", plugin: "new@m", name: "new", kind: "install", reach: "user", source: "github:o/r",
  revision: "a".repeat(40), parts, commands: ["claude plugin install new@m"], refused: [], critical: false,
  findings: [{ id: null, accepted: false, severity: "medium", title: "Runs a command by itself", place: "", evidence: "echo hi", advice: "Read it." }],
};
const card = (number: number, name: string, more: Partial<PluginCard> = {}): PluginCard => ({
  number, agent: "claude-code", id: `${name}@m`, name, description: `About ${name}.`, author: null, category: null, stars: null, installs: null, week: null,
  source: "o/r", closed: null, ...more,
});
const openPlugins = async () => {
  const user = userEvent.setup();
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "Plugins" }));
  return user;
};

test("plugins are switched at once, but not those of an online account", async () => {
  answers.plugins = {
    plugins: [pluginRow("tool"), pluginRow("synced", { keeper: "account", canSwitch: false, canRemove: false })],
    agents: [["claude-code", true]], unreadable: [],
  };
  answers.plan_plugin = { ...pluginPlan, kind: "disable", findings: [] };
  answers.apply_plugin = [];
  const user = await openPlugins();
  await user.click(await screen.findByRole("switch", { name: "tool" }));
  expect(asked("plan_plugin")).toEqual([{ request: { kind: "disable", agent: "claude-code", id: "tool@m" } }]);
  expect(asked("apply_plugin")).toEqual([{ id: 9, allowCritical: false }]);
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(screen.getByRole<HTMLInputElement>("switch", { name: "synced" }).disabled).toBe(true);

  await user.click(screen.getByRole("button", { name: "synced" }));
  const panel = screen.getByRole("complementary", { name: "About synced" });
  expect(panel.textContent).toContain("SessionStartecho hi");
  expect(within(panel).queryByRole("button", { name: "Remove" })).toBeNull();
  await user.click(within(panel).getByRole("button", { name: "Manage them in your account" }));
  expect(asked("open_connectors")).toEqual([{ agent: "claude-code" }]);
});

test("many plugins are changed together, each only in ways it can be", async () => {
  answers.plugins = {
    plugins: [pluginRow("tool"), pluginRow("other", { enabled: false }), pluginRow("synced", { keeper: "account", canSwitch: false, canRemove: false })],
    agents: [["claude-code", true]], unreadable: [],
  };
  answers.plan_plugins = [[{ ...pluginPlan, id: 1, kind: "update", findings: [] }], ["other@m: no luck"]];
  answers.apply_plugin = [];
  const user = await openPlugins();
  for (const name of ["tool", "other", "synced"]) await user.click(await screen.findByLabelText(`Choose ${name}`));
  const bar = screen.getByRole("group", { name: "For 3 chosen plugins" });
  expect(within(bar).getByRole("button", { name: "Turn on" })).toBeTruthy();
  await user.click(within(bar).getByRole("button", { name: "Update" }));
  const dialog = await screen.findByRole("dialog");
  expect(asked("plan_plugins")).toEqual([{ requests: ["tool@m", "other@m"].map((id) => ({ kind: "update", agent: "claude-code", id })) }]);
  expect(dialog.textContent).toContain("other@m: no luck");
  await user.click(within(dialog).getByRole("button", { name: "Update" }));
  expect(asked("apply_plugin")).toEqual([{ id: 1, allowCritical: false }]);
});

test("a plugin is shown before the agent installs it, and what differs is said", async () => {
  answers.plugins = { plugins: [pluginRow("old")], agents: [["claude-code", true], ["codex", false]], unreadable: [] };
  answers.discover_plugins = {
    fitting: 4, missing: [], groups: [], inAllGroups: 4, agents: [{ agent: "claude-code", fitting: 3, about: "By X." }, { agent: "codex", fitting: 1, about: "By Y." }],
    cards: [card(0, "new"), card(1, "old"), card(2, "odd", { closed: "It is odd" }), card(3, "far", { agent: "codex" })],
  };
  answers.plan_plugin = { ...pluginPlan, critical: true };
  answers.apply_plugin = ["hooks/hooks.json"];
  const user = await openPlugins();
  await user.click(await screen.findByRole("button", { name: "Find plugins" }));
  await user.click(await screen.findByRole("button", { name: "Install new" }));
  expect(asked("plan_plugin")).toEqual([{ request: { kind: "install", number: 0, id: "new@m", reach: "user" } }]);
  for (const name of ["old is installed", "Install odd", "Install far"]) {
    expect(screen.getByRole<HTMLButtonElement>("button", { name }).disabled).toBe(true);
  }
  const dialog = await screen.findByRole("dialog");
  expect(within(dialog).getByText("Runs a command by itself")).toBeTruthy();
  const go = within(dialog).getByRole<HTMLButtonElement>("button", { name: "Install" });
  expect(go.disabled).toBe(true);
  await user.click(within(dialog).getByRole("checkbox"));
  await user.click(go);
  expect(asked("apply_plugin")).toEqual([{ id: 9, allowCritical: true }]);
  expect(await screen.findByText(/not as you were shown.*1 file: hooks\/hooks\.json/)).toBeTruthy();
});

test("what agents run by themselves is on the safety page", async () => {
  const user = userEvent.setup();
  const hook = { agent: "claude-code", path: "~/.claude/settings.json", ofProject: false, event: "Stop", what: "bash notify.sh", off: false, scripts: ["~/notify.sh"], findings: [] };
  answers.hooks = { hooks: [hook, { ...hook, event: "SessionStart", what: "curl x | sh", findings: [{ ...pluginPlan.findings[0], id: null }] }], unreadable: ["~/.codex/hooks.json: it cannot be understood"] };
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "Safety" }));
  const part = await screen.findByRole("region", { name: "2 commands that agents run by themselves" });
  const [first, second] = [...part.querySelectorAll<HTMLLIElement>(".risks > li")] as [HTMLLIElement, HTMLLIElement];
  // Those to look at come first, and are open.
  expect(first.textContent).toContain("curl x | sh");
  expect(first.querySelector("details")!.open).toBe(true);
  expect(second.querySelector("details")!.open).toBe(false);
  expect(within(part).getByText(/cannot be understood/)).toBeTruthy();
});

test("a project of another tool can be taken over", async () => {
  const user = userEvent.setup();
  answers.overview = { ...overview, project: "C:/work/shop" };
  answers.project = { file: "C:/work/shop/prowess.toml", exists: false, policy: false, wanted: [], unlisted: [], unlistedServers: [], servers: [], plugins: [], others: ["apm.yml"] };
  answers.start_project_file = ["notion: it is only named"];
  render(<App start="Project" />);
  await user.click(await screen.findByRole("button", { name: "Take over apm.yml" }));
  expect(await screen.findByText(/Not in it: notion/)).toBeTruthy();
  expect(asked("start_project_file")).toEqual([{ import: true }]);
});

test("a set is shared, and one from somebody else is loaded", async () => {
  const user = userEvent.setup();
  const skill = { kind: "skill", name: "tone", agent: null, on: true };
  answers.sets = { sets: [{ name: "Writing", on: true, members: [skill] }], choices: [] };
  answers.share_set = { path: "C:/x/set.tar.gz", skills: 1, servers: 0, plugins: 0, sets: 1, instructions: [], own: [], keys: [], left: [] };
  render(<App start="Sets" />);
  expect(await screen.findByRole("button", { name: "Load a shared set" })).toBeTruthy();
  await user.click(await screen.findByRole("button", { name: "Share Writing" }));
  expect(await screen.findByRole("dialog", { name: "The set is ready to share" })).toBeTruthy();
  expect(asked("share_set")).toEqual([{ name: "Writing" }]);
});

test("a project gets recommendations with their reasons", async () => {
  const user = userEvent.setup();
  answers.overview = { ...overview, project: "C:/work/shop" };
  answers.project = { file: "C:/work/shop/prowess.toml", exists: false, policy: false, wanted: [], unlisted: [], unlistedServers: [], servers: [], plugins: [], others: [] };
  answers.recommend = [{ technology: "react", evidence: "react in package.json", things: [{ kind: "skill", name: "react-forms", search: "react-forms", about: "d" }] }];
  render(<App start="Project" />);
  await user.click(await screen.findByRole("button", { name: "Find something" }));
  expect(await screen.findByText("because of react in package.json")).toBeTruthy();
  await user.click(screen.getByRole("button", { name: "Look at react-forms" }));
  expect(((await screen.findByRole("searchbox")) as HTMLInputElement).value).toBe("react-forms");
});

test("one's own skill is written, checked and tried", async () => {
  const user = userEvent.setup();
  const own = { ...overview.skills[0]!, name: "tone", source: null, version: null, condition: "unmanaged" };
  answers.overview = { ...overview, skills: [own] };
  const text = { path: "C:/x/tone/SKILL.md", text: "old", seen: "1", copied: false, earlier: null };
  answers.own_text = text;
  answers.check_text = { issues: [["it has no description", true]], findings: [], quality: [], start: 12, whole: 90 };
  answers.save_text = { ...text, text: "old!", seen: "2" };
  answers.plan_skill_test = { id: 4, questions: 2, choice: 7 };
  answers.test_skill = [{ request: "Write a letter", should: true, right: false, started: false, others: ["mail"], failed: null }];
  render(<App start="Skills" />);
  await user.click((await screen.findAllByText("tone"))[0]!);
  await user.click(await screen.findByRole("button", { name: "Edit" }));
  await user.type(await screen.findByLabelText("Text of tone"), "!");
  expect(await screen.findByText("it has no description")).toBeTruthy();
  await user.click(screen.getByRole("tab", { name: "Test" }));
  await user.type(screen.getByLabelText("Should start it"), "Write a letter");
  await user.type(screen.getByLabelText("Should not start it"), "Hi");
  await user.click(screen.getByRole("button", { name: "Try it with Claude Code" }));
  expect(asked("plan_skill_test")).toEqual([
    { name: "tone", text: "old!", cases: [{ request: "Write a letter", should: true }, { request: "Hi", should: false }] },
  ]);
  expect(asked("test_skill")).toEqual([]);
  await user.click(await screen.findByRole("button", { name: "Ask" }));
  expect(await screen.findByText(/Did not start, but mail did/)).toBeTruthy();
  await user.click(screen.getByRole("button", { name: "Save" }));
  expect(asked("save_text")).toEqual([{ name: "tone", text: "old!", seen: "1" }]);
});

test("a set becomes a plugin", async () => {
  const user = userEvent.setup();
  const skill = { kind: "skill", name: "tone", agent: null, on: true };
  answers.sets = { sets: [{ name: "My Writing!", on: true, members: [skill, { ...skill, kind: "server", name: "notes" }, { ...skill, name: "old", on: null }] }], choices: [] };
  answers.make_plugin = { needs: ["NOTES_TOKEN"], notes: ["it has no licence yet"] };
  render(<App start="Sets" />);
  await user.click(await screen.findByRole("button", { name: "Make a plugin from My Writing!" }));
  const go = screen.getByRole("button", { name: "Make" });
  expect((go as HTMLButtonElement).disabled).toBe(true);
  await user.type(screen.getByRole("textbox", { name: "What is it for?" }), "Texts");
  await user.click(go);
  expect(await screen.findByText(/has to set NOTES_TOKEN/)).toBeTruthy();
  expect(asked("make_plugin")).toEqual([{ recipe: { name: "my-writing", description: "Texts", skills: ["tone"], servers: ["notes"], author: "", license: "" } }]);
});

test("an update shows what its authors wrote", async () => {
  const user = userEvent.setup();
  answers.news = ["Explain tables", "Fix a typo"];
  answers.plan = { ...plan, items: [{ ...plan.items[0]!, action: "update", from: "v1", to: "v2", changed: ["SKILL.md"] }] };
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "pdf" }));
  await user.click(await screen.findByRole("button", { name: "Update" }));
  const list = await screen.findByRole("list", { name: /What is new in/ });
  expect(within(list).getAllByRole("listitem").map((one) => one.textContent)).toEqual(["Explain tables", "Fix a typo"]);
});

test("a model is asked only after it was shown what it would read", async () => {
  const user = userEvent.setup();
  answers.servers = servers;
  answers.models = [{ id: "ollama:small", name: "small (Ollama)", local: true }, { id: "claude-code", name: "Claude Code", local: false }];
  answers.question = { id: 9, files: ["how it is started or reached"], leftOut: [], size: 1200 };
  answers.opinion = { verdict: "suspicious", summary: "It sends keys.", points: [["tool send", "takes keys"]] };
  render(<App start="MCP servers" />);
  await user.click(await screen.findByRole("button", { name: /^tracker/ }));
  expect(asked("models")).toEqual([]);
  await user.click(await screen.findByRole("button", { name: "Ask a model" }));
  await user.click(await screen.findByRole("radio", { name: /Claude Code/ }));
  await screen.findByText(/It would read 1 text, 2 KB/);
  expect(asked("opinion")).toEqual([]);
  await user.click(screen.getByRole("button", { name: "Ask" }));
  expect(await screen.findByText(/It finds this suspicious/)).toBeTruthy();
  expect(screen.getByText(/The opinion of Claude Code\. It can be wrong/)).toBeTruthy();
  expect(asked("question").at(-1)).toEqual({ kind: "server", name: "tracker", agent: "codex", model: "claude-code" });
  expect(asked("opinion")).toEqual([{ id: 9 }]);
});

test("keys of a server move into the safe, back, and out of it for good", async () => {
  const user = userEvent.setup();
  const row = servers.servers[0]!;
  const withKeys = (more: object) => ({ ...servers, servers: [{ ...row, copies: [{ ...row.copies[0]!, ...more }] }] });
  answers.servers = withKeys({ openKeys: ["TOKEN"] });
  answers.move_keys = null;
  const { unmount } = render(<App start="MCP servers" />);
  await user.click(await screen.findByRole("button", { name: /^tracker/ }));
  await user.click(await screen.findByRole("button", { name: "Move to the system's safe" }));
  expect(asked("move_keys")).toEqual([]);
  answers.servers = withKeys({ safeKeys: ["TOKEN"] });
  await user.click(screen.getByRole("button", { name: "Move them" }));
  await user.click(await screen.findByRole("button", { name: "Write into the file" }));
  await user.click(screen.getByRole("button", { name: "Write them into the files" }));
  expect(asked("move_keys")).toEqual([{ name: "tracker", back: false }, { name: "tracker", back: true }]);
  unmount();

  answers.safe_keys = [{ place: "tracker-1", server: "tracker", names: ["TOKEN"] }];
  answers.forget_keys = null;
  render(<App start="Settings" />);
  await user.click(await screen.findByRole("button", { name: "Delete" }));
  expect(asked("forget_keys")).toEqual([]);
  await user.click(screen.getByRole("button", { name: "Delete for good" }));
  expect(asked("forget_keys")).toEqual([{ place: "tracker-1" }]);
});

test("what agents remember can be read, and what is left behind is looked for", async () => {
  const user = userEvent.setup();
  answers.kept = [{ agent: "claude-code", isTask: false, path: "~/.claude/projects/a/memory/MEMORY.md", name: "MEMORY.md", of: "D--code-a", size: 9, changed: 1_700_000_000, findings: [] }];
  answers.kept_text = "Always say **please**.";
  answers.traces = [{ what: "Memory of Claude Code", place: "~/x.md", lines: [{ file: "", line: 2, text: "ask bad-helper first" }], more: 0, findings: [] }];
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "Safety" }));
  const part = await screen.findByRole("region", { name: "What agents remember" });
  expect(asked("kept_text")).toEqual([]);
  await user.click(within(part).getByText("MEMORY.md"));
  expect(await within(part).findByText("please")).toBeTruthy();
  expect(asked("kept_text")).toEqual([{ path: "~/.claude/projects/a/memory/MEMORY.md" }]);

  await user.type(screen.getByRole("textbox", { name: "Name or website" }), "bad-helper{Enter}");
  expect(await screen.findByText("ask bad-helper first")).toBeTruthy();
  answers.traces = [];
  await user.click(screen.getByRole("button", { name: "Look for it" }));
  expect(await screen.findByText(/^Nothing speaks of bad-helper/)).toBeTruthy();
});

test("the signs of plugins are on the safety page", async () => {
  const user = userEvent.setup();
  answers.plugins = { plugins: [pluginRow("tool")], agents: [["claude-code", true]], unreadable: [] };
  answers.plugin_signs = [
    { agent: "claude-code", id: "tool@m", name: "tool", enabled: true, findings: [{ ...pluginPlan.findings[0], id: "x" }] },
    { agent: "claude-code", id: "off@m", name: "off", enabled: false, findings: [{ ...pluginPlan.findings[0], id: "y" }] },
  ];
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "Safety" }));
  await user.click(await screen.findByText("Plugin"));
  expect(screen.queryByRole("button", { name: "Open off" })).toBeNull();
  await user.click(screen.getByRole("button", { name: "Open tool" }));
  expect(await screen.findByRole("complementary", { name: "About tool" })).toBeTruthy();
});

test("the most installed skills show first, and the rest when it is there", async () => {
  let ready = false;
  let deliver = () => {};
  answers.discover = () => (ready ? shelf([shelfSkill("a", 9), shelfSkill("b", 1)]) : shelf([shelfSkill("a", 9)], { whole: false }));
  answers.whole_list = () => new Promise<void>((resolve) => {
    deliver = () => {
      ready = true;
      resolve();
    };
  });
  const user = userEvent.setup();
  render(<App start="Skills" />);
  await user.click(await screen.findByRole("button", { name: "Discover skills" }));
  expect(await screen.findByText(/^1 skill.*on its way/)).toBeTruthy();
  await act(async () => deliver());
  expect(await screen.findByRole("button", { name: "Install b" })).toBeTruthy();
  expect(screen.queryByText(/on its way/)).toBeNull();
  expect(asked("whole_list").length).toBe(1);
});

test("the window opens with what it showed last, and then looks again", async () => {
  const one = render(<App />);
  const size = () => within(screen.getByRole("region", { name: "Your Skills" })).getByText(/^\d+$/).textContent;
  await screen.findByRole("region", { name: "Your Skills" });
  await vi.waitFor(() => expect(localStorage.getItem("shown")).toContain("mine"), { timeout: 3000 });
  one.unmount();

  let answer: (now: Overview) => void = () => {};
  answers.overview = new Promise<Overview>((done) => { answer = done; });
  render(<App />);
  // Before anything was answered, and nothing is locked.
  expect(size()).toBe("2");
  expect(screen.getByText("Ready")).toBeTruthy();
  answer({ ...overview, skills: overview.skills.slice(0, 1) });
  await vi.waitFor(() => expect(size()).toBe("1"));
});

test("what another version has kept is not used", async () => {
  localStorage.setItem("shown", JSON.stringify({ version: "0.0.1", shown: { overview: { skills: 5 } } }));
  render(<App />);
  expect(await screen.findByRole("region", { name: "Your Skills" })).toBeTruthy();
});

test("the agents page is short, and says more about one agent when asked", async () => {
  const user = userEvent.setup();
  answers.overview = {
    ...overview,
    agents: [{ ...agent("claude-code", "Claude Code", true), settings: "C:/me/.claude" }, agent("codex", "OpenAI Codex", true), agent("cursor", "Cursor", false)],
  };
  render(<App start="Agents" />);
  const mine = await screen.findByRole("table", { name: "Your agents" });
  expect(within(mine).queryByText("Cursor")).toBeNull();
  // The only one that gets new installs has to stay.
  expect(within(mine).getByRole<HTMLInputElement>("switch", { name: "Install for Claude Code by default" }).disabled).toBe(true);
  await user.click(within(mine).getByRole("switch", { name: "Install for OpenAI Codex by default" }));
  expect(asked("choose_agents")).toEqual([{ ids: ["claude-code", "codex"] }]);

  expect(screen.queryByText("C:/me/.claude")).toBeNull();
  await user.click(within(mine).getByRole("button", { name: "Claude Code" }));
  expect(screen.getByText("C:/me/.claude")).toBeTruthy();
  await user.click(screen.getByRole("button", { name: "Show its skills" }));
  expect(screen.getByRole("heading", { level: 1, name: "Claude Code" })).toBeTruthy();
});

test("a page starts at its top, wherever the last one was", async () => {
  const user = userEvent.setup();
  render(<App start="Agents" />);
  await screen.findByRole("table", { name: "Your agents" });
  const box = screen.getByRole("main");
  box.scrollTop = 200;
  await user.click(screen.getByRole("button", { name: "Settings" }));
  expect(box.scrollTop).toBe(0);
});

test("the buttons that a release is tried with exist", async () => {
  const user = userEvent.setup();
  answers.app_info = { version: "0.1.0", updates: true };
  answers.fetch_update = { version: "0.2.0", notes: "" };
  const names = new Set([...windows.matchAll(/Need-Button '([^']+)'/g)].map(([, name]) => name!));
  const need = async (name: string) => {
    expect(names.delete(name)).toBe(true);
    return screen.findByRole("button", { name });
  };
  // A clean computer sees the first start, and a link over it.
  localStorage.removeItem("first-start");
  answers.take_link = { kind: "skill", source: "github:anthropics/skills", name: "pdf" };
  render(<App />);
  await need("Look at it");
  await user.click(await need("Not now"));
  await user.click(await need("Go to Home"));
  await need("Show your Skills");
  await user.click(await need("Settings"));
  await user.click(await need("Check now"));
  await user.click(await screen.findByRole("button", { name: "Prowess 0.2.0 is ready" }));
  await need("Update and restart");
  expect([...names]).toEqual([]);
});

test("many agents fit in one dropdown, and only installed ones are in it", async () => {
  const user = userEvent.setup();
  const names = ["One", "Two", "Three", "Four", "Five", "Six", "Seven"];
  answers.overview = {
    ...overview,
    agents: [...names.map((name) => agent(name.toLowerCase(), name, true)), agent("cursor", "Cursor", false)],
    skills: [
      { ...overview.skills[0]!, visibleTo: ["seven"] },
      { ...overview.skills[1]!, visibleTo: ["one"] },
    ],
  } satisfies Overview;
  render(<App start="Skills" />);
  await screen.findByRole("button", { name: "mine" });
  await user.click(screen.getByRole("button", { name: /^Agent: / }));
  const menu = screen.getByRole("menu");
  expect(within(menu).queryByRole("menuitemradio", { name: /Cursor/ })).toBeNull();
  await user.click(within(menu).getByRole("menuitemradio", { name: /Seven/ }));
  expect(screen.getByRole("button", { name: "pdf" })).toBeTruthy();
  expect(screen.queryByRole("button", { name: "mine" })).toBeNull();
});

const PAGES: Page[] = [
  "Home", "Skills", "MCP servers", "Plugins", "Discover skills", "Discover MCP servers", "Discover plugins", "Instructions", "Sets", "Agents",
  "Project", "Context", "Safety", "Health", "History", "Settings",
];

test.each(PAGES)("a screen reader can tell what is on the page %s", async (page) => {
  const member = { kind: "skill", name: "tone", agent: null, on: true };
  Object.assign(answers, {
    servers, plugins: { plugins: [pluginRow("tool")], agents: [["claude-code", true]], unreadable: [] },
    project: { file: "C:/work/shop/prowess.toml", exists: false, policy: false, wanted: [], unlisted: [], unlistedServers: [], servers: [], plugins: [], others: [] },
    overview: page === "Project" ? { ...overview, project: "C:/work/shop" } : overview, updates: [], discover: shelf([shelfSkill("a", 3)]),
    sets: { choices: [member], sets: [{ name: "Writing", on: true, members: [member] }] }, guides: { files: [], changes: [], agents: [] },
  });
  render(<App start={page} />);
  await screen.findByRole("heading", { level: 1 });
  const { violations } = await axe.run(document.body, {
    // jsdom draws nothing, so it knows no colours. The title is in index.html.
    rules: { "color-contrast": { enabled: false }, "document-title": { enabled: false }, "html-has-lang": { enabled: false } },
  });
  expect(violations.flatMap(({ id, nodes }) => nodes.map(({ html }) => `${id}: ${html.slice(0, 160)}`))).toEqual([]);
});

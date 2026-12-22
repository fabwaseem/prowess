import { clearMocks, mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, test } from "vitest";
import { App } from "./App";
import type { AgentRow, Details, Overview, PlanView, SkillRow } from "./bindings";

const agent = (id: string, name: string, found: boolean): AgentRow => ({
  id, name, found, tested: true, program: null, settings: null, folders: [`.${id}/skills`],
});
const overview: Overview = {
  project: null,
  agents: [agent("claude-code", "Claude Code", true), agent("codex", "Codex", true), agent("cursor", "Cursor", false)],
  defaultAgents: ["claude-code"],
  skills: [
    { name: "pdf", source: "github:o/r", version: "1.2.0", condition: "fine", visibleTo: ["claude-code"], neededBy: [] },
    { name: "mine", source: null, version: null, condition: "unmanaged", visibleTo: [], neededBy: [] },
  ],
  history: [{ id: 1, command: "install o/r", time: 1_700_000_000 }],
};
const plan: PlanView = {
  id: 7,
  items: [
    {
      name: "pdf", action: "remove", source: "github:o/r", from: "1.2.0", to: null, agents: ["claude-code"],
      folders: [".claude/skills"], neededBy: [], added: [], changed: [], removed: [], findings: [],
    },
  ],
  skipped: [], refused: [], critical: [],
};

const details: Details = {
  description: "Reads PDF files.", license: "MIT", requires: null, allowedTools: null, follows: "^1", commit: "abc",
  folder: "C:/x", files: [{ path: "SKILL.md", bytes: 10 }],
  findings: [{ severity: "high", title: "Runs a download", place: "a.sh:1", evidence: "curl | sh", advice: "Read it." }],
};

let calls: [string, unknown][];
let answers: Record<string, unknown>;

beforeEach(() => {
  // jsdom has no modal dialogs.
  HTMLDialogElement.prototype.showModal = function () { this.open = true; };
  HTMLDialogElement.prototype.close = function () {
    this.open = false;
    this.dispatchEvent(new Event("close"));
  };
  calls = [];
  answers = { overview, plan, details, sources: [], health: [], rules: { active: false, broken: [] }, updates: [] };
  localStorage.clear();
  mockWindows("main");
  mockIPC((command, args) => {
    calls.push([command, args]);
    const answer = answers[command];
    if (answer instanceof Error) throw answer.message;
    return answer;
  });
});
afterEach(() => {
  cleanup();
  clearMocks();
});

const asked = (command: string) => calls.filter(([name]) => name === command).map(([, args]) => args);

test("shows which agent can see a skill", async () => {
  render(<App />);
  const row = (await screen.findByText("pdf")).closest<HTMLElement>(".reach-row")!;
  expect(within(row).getByLabelText("Claude Code can use it")).toBeTruthy();
  expect(within(row).getByLabelText("Codex cannot see it")).toBeTruthy();
  expect(screen.queryByText("Cursor")).toBeNull();
  const mine = screen.getByText("mine").closest<HTMLElement>(".reach-row")!;
  expect(within(mine).getByRole<HTMLInputElement>("checkbox").disabled).toBe(true);
});

test("changes nothing until the plan is confirmed", async () => {
  const user = userEvent.setup();
  render(<App />);
  await user.click(await screen.findByLabelText("Choose pdf"));
  await user.click(screen.getByRole("button", { name: "Remove" }));
  expect(asked("plan")).toEqual([{ request: { kind: "remove", names: ["pdf"] } }]);
  await user.click(await screen.findByRole("button", { name: "Cancel" }));
  expect(asked("apply")).toEqual([]);
  expect(asked("discard").length).toBe(1);

  await user.click(screen.getByRole("button", { name: "Remove" }));
  await user.click(await screen.findByRole("button", { name: "Remove 1 skill" }));
  expect(asked("apply")).toEqual([{ id: 7, allowCritical: false }]);
  expect(await screen.findByText(/^Done/)).toBeTruthy();
});

test("critical findings need a second yes, and a policy has the last word", async () => {
  const user = userEvent.setup();
  answers.plan = { ...plan, critical: ["pdf"] };
  render(<App />);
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
  render(<App />);
  answers.updates = new Error("could not reach the source");
  await user.click(await screen.findByRole("button", { name: "Check for updates" }));
  expect(await screen.findByText("could not reach the source")).toBeTruthy();
});

test("details show the findings and open a file", async () => {
  const user = userEvent.setup();
  answers.read_file = "---\nname: pdf\n---\n<img src=x onerror=alert(1)>";
  render(<App />);
  await user.click(await screen.findByRole("button", { name: "pdf" }));
  const panel = await screen.findByRole("complementary", { name: "About pdf" });
  expect(await within(panel).findByText("Reads PDF files.")).toBeTruthy();
  expect(within(panel).getByText("curl | sh")).toBeTruthy();
  await user.click(within(panel).getByRole("button", { name: /SKILL\.md/ }));
  // Shown as text, never as part of the page.
  expect(await screen.findByText(/<img src=x/)).toBeTruthy();
  expect(document.querySelector("img")).toBeNull();
  expect(asked("read_file")).toEqual([{ name: "pdf", path: "SKILL.md" }]);
});

test("offers only the updates that can be installed", async () => {
  const user = userEvent.setup();
  answers.updates = [
    { name: "pdf", ready: true, message: "1.3.0 is ready" },
    { name: "other", ready: false, message: "No longer at its source" },
  ];
  render(<App />);
  await user.click(await screen.findByRole("button", { name: "Check for updates" }));
  await user.click(await screen.findByRole("button", { name: "Update 1 skill" }));
  expect(asked("plan")).toEqual([{ request: { kind: "update", names: ["pdf"] } }]);
});

test("goes to a skill from the keyboard", async () => {
  const user = userEvent.setup();
  render(<App />);
  await screen.findByText("pdf");
  await user.keyboard("{Control>}k{/Control}");
  await user.type(await screen.findByRole("combobox"), "mi{Enter}");
  const panel = await screen.findByRole("complementary", { name: "About mine" });
  await user.click(within(panel).getByRole("button", { name: "Take over" }));
  expect(asked("plan")).toEqual([{ request: { kind: "adopt", names: ["mine"] } }]);
});

test("draws only the rows in view", async () => {
  const skills: SkillRow[] = Array.from({ length: 5000 }, (_, i) => ({ ...overview.skills[0]!, name: `skill-${i}` }));
  answers.overview = { ...overview, skills };
  render(<App />);
  await screen.findByText("skill-0");
  expect(document.querySelectorAll(".reach-row").length).toBeLessThan(60);
  expect(screen.getByRole("table").getAttribute("aria-rowcount")).toBe("5001");
});

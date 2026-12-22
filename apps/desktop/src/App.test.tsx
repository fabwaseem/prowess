import { mockIPC, clearMocks } from "@tauri-apps/api/mocks";
import { cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, test } from "vitest";
import { App } from "./App";
import type { Overview, PlanView } from "./bindings";

const overview: Overview = {
  project: null,
  agents: [
    { id: "claude-code", name: "Claude Code", found: true },
    { id: "codex", name: "Codex", found: true },
    { id: "cursor", name: "Cursor", found: false },
  ],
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
  answers = { overview, plan, sources: [], health: [] };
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
  const row = (await screen.findByText("pdf")).closest("tr")!;
  expect(within(row).getByLabelText("Claude Code can use it")).toBeTruthy();
  expect(within(row).getByLabelText("Codex cannot see it")).toBeTruthy();
  expect(screen.queryByText("Cursor")).toBeNull();
  const mine = screen.getByText("mine").closest("tr")!;
  expect(within(mine).getByRole<HTMLInputElement>("checkbox").disabled).toBe(true);
});

test("changes nothing until the plan is confirmed", async () => {
  const user = userEvent.setup();
  render(<App />);
  await user.click(await screen.findByLabelText(/pdf/, { selector: "input" }));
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
  await user.click(await screen.findByRole("button", { name: "Update all" }));
  const go = await screen.findByRole<HTMLButtonElement>("button", { name: "Remove 1 skill" });
  expect(go.disabled).toBe(true);
  await user.click(screen.getByLabelText(/I have read the critical findings/));
  expect(go.disabled).toBe(false);
  await user.click(screen.getByRole("button", { name: "Cancel" }));

  answers.plan = { ...plan, critical: ["pdf"], refused: ["pdf: not an allowed source"] };
  await user.click(screen.getByRole("button", { name: "Update all" }));
  expect(await screen.findByText("pdf: not an allowed source")).toBeTruthy();
  expect(screen.queryByRole("button", { name: "Remove 1 skill" })).toBeNull();
});

test("says what went wrong", async () => {
  const user = userEvent.setup();
  render(<App />);
  answers.plan = new Error("could not reach the source");
  await user.click(await screen.findByRole("button", { name: "Update all" }));
  expect(await screen.findByText("could not reach the source")).toBeTruthy();
});

import { clearMocks, mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { App } from "./App";
import type { Scanned, AgentRow, Details, Overview, PlanView, SkillRow } from "./bindings";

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
  skipped: [], refused: [], critical: [],
};

const details: Details = {
  description: "Reads PDF files.", license: "MIT", requires: null, allowedTools: null, follows: "^1", commit: "abc",
  folder: "C:/x", files: [{ path: "SKILL.md", bytes: 10 }],
  findings: [{ severity: "high", title: "Runs a download", place: "a.sh:1", evidence: "curl | sh", advice: "Read it." }],
};

const scanned: Scanned = {
  name: "pdf", description: "Reads PDF files.", files: 1, bytes: 10, problem: null, findings: details.findings,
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
  answers = { overview, plan, details, sources: [], health: [], rules: { active: false, broken: [] }, updates: [], scan: [scanned], recent: [], project: null, dress_window: false, app_info: { version: "0.1.0", updates: false } };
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
  const row = (await screen.findByRole("button", { name: "pdf" })).closest<HTMLElement>(".reach-row")!;
  expect(within(row).getByLabelText("Claude Code can use it")).toBeTruthy();
  expect(within(row).getByLabelText("Give pdf to Codex")).toBeTruthy();
  expect(screen.queryByText("Cursor")).toBeNull();
  const mine = screen.getByRole("button", { name: "mine" }).closest<HTMLElement>(".reach-row")!;
  expect(within(mine).getByText("Other tool")).toBeTruthy();
  expect(within(mine).queryByRole("button", { name: /^Give/ })).toBeNull();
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
  await user.click(within(panel).getByRole("tab", { name: /Safety/ }));
  expect(within(panel).getByText("curl | sh")).toBeTruthy();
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
  render(<App />);
  await user.click(await screen.findByRole("button", { name: "Check for updates" }));
  await user.click(await screen.findByRole("button", { name: "Update 1 skill" }));
  expect(asked("plan")).toEqual([{ request: { kind: "update", names: ["pdf"] } }]);
});

test("goes to a skill from the keyboard", async () => {
  const user = userEvent.setup();
  render(<App />);
  await screen.findByRole("button", { name: "pdf" });
  await user.keyboard("{Control>}k{/Control}");
  await user.type(await screen.findByRole("combobox", { name: "Skill, page or command" }), "mi{Enter}");
  const panel = await screen.findByRole("complementary", { name: "About mine" });
  await user.click(within(panel).getByRole("button", { name: /take over/ }));
  expect(asked("plan")).toEqual([{ request: { kind: "adopt", names: ["mine"] } }]);
});

test("draws only the rows in view", async () => {
  const skills: SkillRow[] = Array.from({ length: 5000 }, (_, i) => ({ ...overview.skills[0]!, name: `skill-${i}` }));
  answers.overview = { ...overview, skills };
  render(<App />);
  await screen.findByText("skill-0");
  expect(document.querySelectorAll(".reach-row").length).toBeLessThan(60);
  expect(screen.getByRole("table").getAttribute("aria-rowcount")).toBe("5001");
  await userEvent.click(screen.getByRole("button", { name: "As icons" }));
  expect(screen.getByRole("button", { name: "skill-0" })).toBeTruthy();
  expect(document.querySelectorAll(".tiles li").length).toBeLessThan(300);
});

test("gives a skill to one more agent by its ring", async () => {
  const user = userEvent.setup();
  render(<App />);
  await user.click(await screen.findByRole("button", { name: "Give pdf to Codex" }));
  expect(asked("plan")).toEqual([{ request: { kind: "extend", name: "pdf", agents: ["codex"] } }]);
});

test("takes over what is chosen, and removes only what is managed", async () => {
  const user = userEvent.setup();
  render(<App />);
  await user.click(await screen.findByLabelText("Choose all that are shown"));
  await user.click(screen.getByRole("button", { name: /^Take over/ }));
  await user.click(await screen.findByRole("button", { name: "Cancel" }));
  await user.click(screen.getByRole("button", { name: "Remove" }));
  expect(asked("plan")).toEqual([
    { request: { kind: "adopt", names: ["mine"] } },
    { request: { kind: "remove", names: ["pdf"] } },
  ]);
});

test("a skill can be read before it is installed", async () => {
  const user = userEvent.setup();
  const offer = { name: "docx", description: "Writes documents.", source: "github:o/r", path: "skills/docx" };
  answers = { ...answers, sources: [{ source: "github:o/r", skills: 1 }], look_at: [offer], inspect: details, read_inspected: "# How to" };
  render(<App />);
  await user.click(await screen.findByRole("button", { name: /^Discover/ }));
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
  render(<App />);
  await user.click(await screen.findByRole("button", { name: /All my projects/ }));
  await user.click(await screen.findByRole("button", { name: "shop" }));
  expect(asked("open_recent")).toEqual([{ path: "C:\\code\\shop" }]);
  expect(screen.queryByRole("button", { name: "shop" })).toBeNull();
});

test("the sidebar lists by group and by agent, and goes back", async () => {
  const user = userEvent.setup();
  render(<App />);
  const sidebar = await screen.findByRole("navigation", { name: "Sidebar" });
  await user.click(await within(sidebar).findByRole("button", { name: /^From other tools/ }));
  expect(screen.getByRole("heading", { level: 1, name: "From other tools" })).toBeTruthy();
  expect(screen.queryByRole("button", { name: "pdf" })).toBeNull();
  await user.click(within(sidebar).getByRole("button", { name: /^Claude Code/ }));
  expect(screen.getByRole("button", { name: "pdf" })).toBeTruthy();
  expect(screen.queryByRole("button", { name: "mine" })).toBeNull();
  await user.click(screen.getByRole("button", { name: "Back" }));
  expect(screen.getByRole("heading", { level: 1, name: "From other tools" })).toBeTruthy();
});

test("a right click offers what can be done with a skill", async () => {
  const user = userEvent.setup();
  render(<App />);
  await user.pointer({ keys: "[MouseRight]", target: await screen.findByRole("button", { name: "pdf" }) });
  const menu = screen.getByRole("menu", { name: "pdf" });
  await user.click(within(menu).getByRole("menuitem", { name: "Give to Codex" }));
  expect(screen.queryByRole("menu")).toBeNull();
  expect(asked("plan")).toEqual([{ request: { kind: "extend", name: "pdf", agents: ["codex"] } }]);
});

test("the list works from the keyboard, and Delete only asks", async () => {
  const user = userEvent.setup();
  render(<App />);
  await user.click(await screen.findByRole("button", { name: "mine" }));
  await user.keyboard("{Delete}");
  expect(asked("plan")).toEqual([]);
  await user.keyboard("{ArrowDown}");
  expect(await screen.findByRole("complementary", { name: "About pdf" })).toBeTruthy();
  await user.keyboard("{Delete}");
  expect(asked("plan")).toEqual([{ request: { kind: "remove", names: ["pdf"] } }]);
  expect(asked("apply")).toEqual([]);
});

test("shows every skill as an icon with its name", async () => {
  const user = userEvent.setup();
  render(<App />);
  await user.click(await screen.findByRole("button", { name: "As icons" }));
  const tiles = screen.getByRole("list", { name: "Skills" });
  expect(within(tiles).getByRole("button", { name: "pdf" }).textContent).toBe("pdf");
  expect(within(tiles).getByRole("button", { name: "mine" }).textContent).toBe("mine");
});

test("what an agent asks for is read first and installed only through a plan", async () => {
  const user = userEvent.setup();
  const wish = { id: "abc", name: "lint", source: "github:o/r", reason: "It finds mistakes.", project: "C:/work/shop" };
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
  render(<App />);
  await user.click(await screen.findByRole("button", { name: /^Discover/ }));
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
  render(<App />);
  await user.click(await screen.findByRole("button", { name: "Settings" }));
  await user.click(screen.getByRole("button", { name: "Show their licences" }));
  expect(within(await screen.findByRole("dialog", { name: "Licences" })).getByText("react 19 (MIT)")).toBeTruthy();
});

test("a new version is fetched by itself and installed only when asked", async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
  answers.app_info = { version: "0.1.0", updates: true };
  answers.fetch_update = { version: "0.2.0", notes: "Faster **lists**." };
  answers.install_update = new Error("the disk is full");
  render(<App />);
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
  const { unmount } = render(<App />);
  await user.click(await screen.findByRole("button", { name: "Settings" }));
  expect(screen.getByText(/built from source/)).toBeTruthy();
  await vi.advanceTimersByTimeAsync(5000);
  unmount();

  localStorage.setItem("updates", "off");
  answers.app_info = { version: "0.1.0", updates: true };
  answers.fetch_update = null;
  render(<App />);
  await user.click(await screen.findByRole("button", { name: "Settings" }));
  expect(screen.getByRole<HTMLInputElement>("switch", { name: "Download new versions by itself" }).checked).toBe(false);
  await vi.advanceTimersByTimeAsync(5000);
  expect(asked("fetch_update").length).toBe(0);
  await user.click(screen.getByRole("button", { name: "Look for one now" }));
  expect(await screen.findByText("You have the newest version.")).toBeTruthy();
  vi.useRealTimers();
});

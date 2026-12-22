// Generated from src-tauri/src/view.rs. Do not edit.

export type Condition = "fine" | "edited" | "missing" | "disabled" | "unmanaged";

export type SkillRow = { name: string, source: string | null, version: string | null, condition: Condition, 
/**
 * Agents that read it, by id.
 */
visibleTo: Array<string>, neededBy: Array<string>, };

export type AgentRow = { id: string, name: string, found: boolean, 
/**
 * Tried with the real program, not only read about.
 */
tested: boolean, program: string | null, settings: string | null, 
/**
 * Where it looks for skills here, its own folder first.
 */
folders: Array<string>, };

export type Overview = { 
/**
 * The open project, or nothing for the user's own skills.
 */
project: string | null, agents: Array<AgentRow>, 
/**
 * Who gets a skill when nobody is named, by id.
 */
defaultAgents: Array<string>, skills: Array<SkillRow>, history: Array<Change>, 
/**
 * From agents, for every project.
 */
suggestions: Array<Wish>, };

export type Details = { description: string | null, license: string | null, requires: string | null, allowedTools: string | null, 
/**
 * The branch, tag or range it follows.
 */
follows: string | null, commit: string | null, folder: string | null, files: Array<FileRow>, findings: Array<FindingView>, };

export type FileRow = { path: string, bytes: number, };

export type Scanned = { name: string, description: string | null, files: number, bytes: number, findings: Array<FindingView>, 
/**
 * Why it could not be read.
 */
problem: string | null, };

export type DiffLine = { kind: string, line: number | null, text: string, };

export type ProjectView = { file: string, exists: boolean, policy: boolean, wanted: Array<WantedRow>, 
/**
 * Installed, but not in the file.
 */
unlisted: Array<string>, };

export type WantedRow = { name: string, source: string, follows: string | null, 
/**
 * Installed just as the file says.
 */
inStep: boolean, };

export type Update = { name: string, 
/**
 * Whether updating would bring it.
 */
ready: boolean, message: string, };

export type Rules = { active: boolean, 
/**
 * Installed skills that break them.
 */
broken: Array<string>, };

export type Change = { id: number, command: string, time: number, };

export type Health = { level: string, message: string, fix: string | null, };

export type AppInfo = { version: string, 
/**
 * Whether this copy can be updated from within.
 */
updates: boolean, };

export type NewVersion = { version: string, 
/**
 * Markdown.
 */
notes: string, };

export type Wish = { id: string, name: string, source: string, 
/**
 * In the agent's own words.
 */
reason: string, 
/**
 * Nothing for the whole user account.
 */
project: string | null, };

export type Offer = { name: string, description: string, source: string, 
/**
 * What to pick within the source.
 */
path: string, };

export type Source = { source: string, skills: number, };

export type Request = { "kind": "install", source: string, skills: Array<string>, agents: Array<string>, } | { "kind": "update", names: Array<string>, } | { "kind": "adopt", names: Array<string>, } | { "kind": "extend", name: string, agents: Array<string>, } | { "kind": "sync", prune: boolean, } | { "kind": "remove", names: Array<string>, } | { "kind": "enable", names: Array<string>, } | { "kind": "disable", names: Array<string>, } | { "kind": "undo" };

export type PlanView = { id: number, items: Array<ItemView>, 
/**
 * Skills left alone, and why.
 */
skipped: Array<string>, 
/**
 * Rules that forbid it. Nothing can be done about these here.
 */
refused: Array<string>, 
/**
 * Skills with critical findings, which need a second confirmation.
 */
critical: Array<string>, };

export type ItemView = { name: string, action: string, source: string | null, from: string | null, to: string | null, agents: Array<string>, folders: Array<string>, neededBy: Array<string>, added: Array<string>, changed: Array<string>, removed: Array<string>, findings: Array<FindingView>, };

export type FindingView = { severity: string, title: string, place: string, evidence: string, advice: string, };

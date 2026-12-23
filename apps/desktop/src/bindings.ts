// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

// Generated from src-tauri/src/view.rs. Do not edit.

export type Condition = "fine" | "edited" | "missing" | "disabled" | "unmanaged";

export type SkillRow = { name: string, source: string | null, version: string | null, condition: Condition, 
/**
 * Agents that read it, by id.
 */
visibleTo: Array<string>, 
/**
 * Another tool has put one with this name somewhere else.
 */
doubled: boolean, neededBy: Array<string>, };

export type AgentRow = { id: string, name: string, found: boolean, 
/**
 * Tried with the real program, not only read about.
 */
tested: boolean, 
/**
 * The user has described it.
 */
own: boolean, program: string | null, settings: string | null, 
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
follows: string | null, commit: string | null, folder: string | null, files: Array<FileRow>, findings: Array<FindingView>, 
/**
 * How carefully it is made. Says nothing about danger.
 */
quality: Array<Trait>, };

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
unlisted: Array<string>, servers: Array<WantedServer>, 
/**
 * Shared with the project, but not in the file.
 */
unlistedServers: Array<string>, plugins: Array<WantedPlugin>, 
/**
 * Files of other tools here that ask for skills or servers.
 */
others: Array<string>, };

export type WantedRow = { name: string, source: string, follows: string | null, 
/**
 * Installed just as the file says.
 */
inStep: boolean, };

export type WantedServer = { name: string, 
/**
 * The command or address, without keys.
 */
what: string, 
/**
 * `fine`, `missing` or `changed`.
 */
state: string, };

export type WantedPlugin = { agent: string, id: string, isHere: boolean, };

export type LabelView = { thing: MemberView, favourite: boolean, tags: Array<string>, note: string, };

export type FoundLineView = { file: string, line: number, text: string, };

export type FoundView = { 
/**
 * `null` for a file with instructions.
 */
thing: MemberView | null, name: string, lines: Array<FoundLineView>, more: number, };

export type Linked = { "kind": "skill", source: string, name: string, } | { "kind": "server", name: string, } | { "kind": "plugin", name: string, };

export type SetupSaved = { path: string, skills: number, servers: number, plugins: number, sets: number, instructions: Array<string>, 
/**
 * Skills whose files are in it, because they exist only here.
 */
own: Array<string>, 
/**
 * The server, and the variable that needs its key again.
 */
keys: Array<[string, string]>, 
/**
 * What is not in it, and why.
 */
left: Array<string>, };

export type SetupServer = { name: string, 
/**
 * The command it runs, or its address.
 */
shown: string, };

export type SetupPlanView = { id: number, skills: Array<string>, servers: Array<SetupServer>, plugins: Array<string>, instructions: Array<string>, sets: Array<string>, 
/**
 * What stays turned off, as it was.
 */
off: Array<string>, 
/**
 * How much is here already.
 */
here: number, 
/**
 * Agents that only the other computer had.
 */
absent: Array<string>, 
/**
 * Variables that need a key.
 */
unset: Array<string>, left: Array<string>, 
/**
 * What has critical danger signs, and which.
 */
critical: Array<string>, };

export type GuideFile = { name: string, path: string, bytes: number, 
/**
 * The same for files that say the same. `null` if it cannot be opened.
 */
same: string | null, readers: Array<string>, 
/**
 * Agents that would read it, but another file comes first for them.
 */
passedOver: Array<string>, tooLongFor: Array<string>, 
/**
 * One of many in a folder. It may be only for certain files.
 */
rule: boolean, };

export type GuidedAgent = { agent: string, reads: Array<string>, 
/**
 * The file that belongs to it.
 */
main: string | null, note: string | null, };

export type GuideChange = { id: number, 
/**
 * Seconds since 1970.
 */
time: number, files: Array<string>, };

export type Guides = { files: Array<GuideFile>, agents: Array<GuidedAgent>, changes: Array<GuideChange>, };

export type GuideText = { name: string, text: string, 
/**
 * Says which text this is. `null` if there is no such file yet.
 */
seen: string | null, };

export type GuideShare = { agent: string, file: string, 
/**
 * `refer`, `add` or `copy`.
 */
kind: string, };

export type GuidePlan = { id: number, from: string, shares: Array<GuideShare>, fine: Array<string>, 
/**
 * The agent, and why nothing is done for it.
 */
left: Array<[string, string]>, };

export type Update = { name: string, 
/**
 * Whether updating would bring it.
 */
ready: boolean, message: string, };

export type Rules = { active: boolean, 
/**
 * Installed skills and servers that break them.
 */
broken: Array<string>, };

export type Change = { id: number, command: string, time: number, };

export type Health = { level: string, message: string, fix: string | null, 
/**
 * A link that leads nowhere and can be deleted.
 */
deadLink: string | null, };

export type AppInfo = { version: string, 
/**
 * Whether this copy can be updated from within.
 */
updates: boolean, 
/**
 * How to start the command line: its name, or where it is.
 */
command: string | null, };

export type NewVersion = { version: string, 
/**
 * Markdown.
 */
notes: string, };

export type Wish = { id: string, 
/**
 * `skill`, `server` or `plugin`.
 */
kind: string, 
/**
 * For a plugin, the agent it is for.
 */
agent: string | null, name: string, source: string, 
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

export type Request = { "kind": "install", source: string, skills: Array<string>, agents: Array<string>, } | { "kind": "update", names: Array<string>, } | { "kind": "adopt", names: Array<string>, } | { "kind": "extend", names: Array<string>, agents: Array<string>, } | { "kind": "migrate", from: string, to: string, } | { "kind": "sync", prune: boolean, } | { "kind": "remove", names: Array<string>, } | { "kind": "enable", names: Array<string>, } | { "kind": "disable", names: Array<string>, } | { "kind": "undo" };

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
critical: Array<string>, 
/**
 * Servers that belong to skills that are removed, or that come back when
 * that is undone.
 */
related: Array<Companion>, 
/**
 * Servers that the project file asks for.
 */
servers: Array<ServerPlanView>, };

export type Companion = { name: string, why: string, 
/**
 * What to suggest.
 */
chosen: boolean, 
/**
 * Agents that have it.
 */
agents: Array<string>, };

export type Query = { words: string, group: string | null, order: Order, 
/**
 * Only from the makers of the products.
 */
official: boolean, 
/**
 * None with serious danger signs.
 */
calm: boolean, 
/**
 * Names to leave out.
 */
without: Array<string>, 
/**
 * How many of them are shown already.
 */
from: number, };

export type Order = "installs" | "trending" | "fewest" | "name" | "source";

export type Shelf = { 
/**
 * The day the list was made.
 */
made: string, 
/**
 * How many skills are on the list.
 */
all: number, 
/**
 * How many of them fit.
 */
fitting: number, 
/**
 * How many would fit in each group, and in all groups together.
 */
groups: Array<[string, number]>, inAllGroups: number, 
/**
 * False until `whole_list` has fetched the newest list.
 */
whole: boolean, 
/**
 * It is known how much some have grown.
 */
trending: boolean, 
/**
 * The next of those that fit.
 */
skills: Array<ShelfSkill>, };

export type ShelfSkill = { name: string, description: string, source: string, path: string, 
/**
 * Unknown for those from the user's own sources.
 */
installs: number | null, 
/**
 * Those of the last week counted, if it has grown and that is known.
 */
week: number | null, official: boolean, 
/**
 * The worst danger sign when the list was made.
 */
danger: string | null, };

export type Relation = { skill: string, server: string, 
/**
 * `inside`, `same-name` or `calls`.
 */
why: string, 
/**
 * No agent has the server.
 */
missing: boolean, };

export type Adopted = { taken: Array<string>, 
/**
 * Those that stay as they are, and why.
 */
left: Array<[string, string]>, };

export type ItemView = { name: string, action: string, source: string | null, from: string | null, to: string | null, agents: Array<string>, folders: Array<string>, neededBy: Array<string>, added: Array<string>, changed: Array<string>, removed: Array<string>, findings: Array<FindingView>, };

export type FindingView = { 
/**
 * To mark it as safe. `None` where that is not possible.
 */
id: string | null, 
/**
 * The user has marked it as safe.
 */
accepted: boolean, severity: string, title: string, place: string, evidence: string, advice: string, };

export type ServerRow = { name: string, 
/**
 * Agents have different servers under this name.
 */
differs: boolean, copies: Array<ServerHolder>, };

export type ServerHolder = { agent: string, 
/**
 * The command or address, without keys.
 */
what: string, 
/**
 * Runs on this computer, as opposed to elsewhere.
 */
local: boolean, 
/**
 * Prowess can copy it to other agents.
 */
understood: boolean, 
/**
 * Names of its variables or headers, and whether each is set.
 */
values: Array<[string, string]>, enabled: boolean, path: string, 
/**
 * Only for the user, although it is in a project.
 */
private: boolean, 
/**
 * Names of keys that are in the file as plain text and can be moved.
 */
openKeys: Array<string>, 
/**
 * Names of keys that are in the system's safe.
 */
safeKeys: Array<string>, findings: Array<FindingView>, 
/**
 * Why nobody looks after it any more, if that was found.
 */
neglected: Neglected | null, };

export type ServerAgent = { id: string, 
/**
 * Its servers can be turned off without removing them.
 */
canSwitch: boolean, };

export type Servers = { servers: Array<ServerRow>, 
/**
 * Those that can have servers here.
 */
agents: Array<ServerAgent>, 
/**
 * Files that could not be read, and why.
 */
unreadable: Array<string>, 
/**
 * What undoing would undo.
 */
last: string | null, 
/**
 * The changes that can be undone, the newest first.
 */
history: Array<Change>, };

export type Neglected = { problem: string, advice: string, 
/**
 * It may do harm, and not only gets no more fixes.
 */
dangerous: boolean, 
/**
 * The words of its publisher, or of who has reported it.
 */
note: string | null, };

export type UpkeepView = { checked: number, neglected: number, 
/**
 * Those of them that may do harm.
 */
dangerous: Array<string>, 
/**
 * Those that could not be checked, and why.
 */
failed: Array<string>, 
/**
 * Those that are no packages.
 */
others: number, };

export type ServerOffer = { name: string, shortName: string, description: string, version: string, deprecated: boolean, 
/**
 * Its home page or source.
 */
address: string | null, ways: Array<ServerWay>, };

export type ServerWay = { what: string, local: boolean, fields: Array<ServerField>, };

export type ServerField = { key: string, description: string, required: boolean, secret: boolean, default: string | null, example: string | null, choices: Array<string>, 
/**
 * The environment variable that is used if a key is left empty.
 */
variable: string, };

export type ServerQuery = { words: string, group: string | null, order: ServerOrder, 
/**
 * Only from publishers that GitHub has checked.
 */
verified: boolean, 
/**
 * Only those that work without a key.
 */
keyless: boolean, 
/**
 * Only those that run elsewhere, so that nothing starts here.
 */
remote: boolean, 
/**
 * How many of them are shown already.
 */
from: number, };

export type ServerOrder = "stars" | "trending" | "newest" | "name" | "publisher";

export type ServerShelf = { 
/**
 * The day the list was made.
 */
made: string, all: number, fitting: number, 
/**
 * How many would fit in each group, and in all groups together.
 */
groups: Array<[string, number]>, inAllGroups: number, 
/**
 * False until `whole_server_list` has fetched the newest list.
 */
whole: boolean, 
/**
 * It is known how much some have grown.
 */
trending: boolean, servers: Array<ServerCard>, };

export type ServerCard = { 
/**
 * As the registry has it.
 */
name: string, 
/**
 * For people.
 */
title: string, shortName: string, publisher: string, description: string, 
/**
 * It can run on this computer, and somewhere else.
 */
local: boolean, remote: boolean, key: boolean, updated: string, stars: number | null, 
/**
 * New stars of the last week counted, if that is known.
 */
week: number | null, verified: boolean, 
/**
 * `owner/name` on GitHub.
 */
repository: string | null, };

export type ServerDraft = { name: string, what: string, values: Array<[string, string]>, };

export type ServerRequest = { "kind": "offer", offer: string, way: number, answers: { [key in string]: string }, name: string, agents: Array<string>, } | { "kind": "pasted", text: string, index: number, name: string, agents: Array<string>, } | { "kind": "share", name: string, from: string, agents: Array<string>, } | { "kind": "remove", name: string, agents: Array<string>, } | { "kind": "enable", name: string, agents: Array<string>, } | { "kind": "disable", name: string, agents: Array<string>, };

export type ServerPlanView = { id: number, name: string, 
/**
 * What the agents will run or connect to.
 */
what: string | null, local: boolean, values: Array<[string, string]>, steps: Array<ServerStepView>, skipped: Array<string>, notes: Array<string>, 
/**
 * Environment variables that it needs and that are not set.
 */
unset: Array<string>, findings: Array<FindingView>, 
/**
 * Rules that forbid it.
 */
refused: Array<string>, 
/**
 * Needs a second confirmation.
 */
critical: boolean, 
/**
 * Skills that belong to it, when it is removed everywhere.
 */
related: Array<Companion>, };

export type ServerStepView = { 
/**
 * `add`, `replace`, `remove`, `enable` or `disable`.
 */
kind: string, agents: Array<string>, path: string, };

export type CostView = { agent: string, 
/**
 * The largest first. Those of unknown size come last.
 */
parts: Array<PartView>, 
/**
 * Tokens at the start of every conversation.
 */
start: number, 
/**
 * It can be less than that.
 */
atMost: boolean, 
/**
 * Tokens of the list of skills, and how many it may have in a window of
 * 200,000. `null` if the agent names no limit.
 */
skillList: number, skillLimit: number | null, };

export type PartView = { 
/**
 * `skill`, `server` or `plugin`.
 */
kind: string, name: string, 
/**
 * What a plugin is known by.
 */
id: string | null, 
/**
 * It is on the pages that are open now, and not only in the account.
 */
here: boolean, 
/**
 * `null` if it is not known.
 */
start: number | null, 
/**
 * Tokens if the agent reads all of it.
 */
whole: number | null, tools: number | null, 
/**
 * Skills, commands and subagents of a plugin.
 */
inside: number, 
/**
 * Servers of a plugin, which are not counted.
 */
servers: number, };

export type HookView = { agent: string, 
/**
 * The file it stands in, as it is shown.
 */
path: string, 
/**
 * It belongs to the open project, and not to the account.
 */
ofProject: boolean, event: string, what: string, off: boolean, 
/**
 * Scripts that it starts.
 */
scripts: Array<string>, findings: Array<FindingView>, };

export type Hooks = { hooks: Array<HookView>, unreadable: Array<string>, };

export type TopicKind = "skill" | "server" | "plugin";

export type ModelView = { id: string, name: string, 
/**
 * What it reads does not leave this computer.
 */
local: boolean, };

export type QuestionView = { id: number, files: Array<string>, 
/**
 * No text, or too much of it.
 */
leftOut: Array<string>, 
/**
 * In bytes.
 */
size: number, };

export type VerdictView = "nothing" | "unsure" | "suspicious";

export type OpinionView = { verdict: VerdictView, summary: string, 
/**
 * A file, and what is suspicious there.
 */
points: Array<[string, string]>, };

export type OwnTextView = { path: string, text: string, 
/**
 * To notice that another program has changed it meanwhile.
 */
seen: string, 
/**
 * The agents have a copy, which has to be updated.
 */
copied: boolean, earlier: string | null, };

export type CheckedTextView = { 
/**
 * What is wrong, and whether agents may refuse it for that.
 */
issues: Array<[string, boolean]>, findings: Array<FindingView>, quality: Array<Trait>, 
/**
 * Tokens at the start of every conversation.
 */
start: number, 
/**
 * Tokens once an agent uses it.
 */
whole: number, };

export type CaseView = { request: string, should: boolean, };

export type TestPlanView = { id: number, questions: number, 
/**
 * Skills that Claude Code has the choice between.
 */
choice: number, };

export type TriedView = { request: string, should: boolean, right: boolean, started: boolean, others: Array<string>, failed: string | null, };

export type PluginRecipe = { name: string, description: string, skills: Array<string>, servers: Array<string>, author: string, license: string, };

export type MadePlugin = { 
/**
 * Environment variables that whoever installs it has to set.
 */
needs: Array<string>, notes: Array<string>, };

export type Trait = { good: boolean, text: string, };

export type Recommended = { technology: string, 
/**
 * The file that shows it.
 */
evidence: string, things: Array<RecommendedThing>, };

export type RecommendedThing = { 
/**
 * `skill`, `server` or `plugin`.
 */
kind: string, name: string, 
/**
 * Finds it in Discover.
 */
search: string, about: string, };

export type KeptView = { agent: string, 
/**
 * Something to do later, and not a memory.
 */
isTask: boolean, 
/**
 * As it is shown. It is asked for by this.
 */
path: string, name: string, 
/**
 * What the agent calls the project it is about.
 */
of: string | null, size: number, 
/**
 * In seconds since 1970.
 */
changed: number | null, findings: Array<FindingView>, };

export type SafeKeys = { place: string, server: string, names: Array<string>, };

export type TraceView = { 
/**
 * What it is, in words.
 */
what: string, place: string, lines: Array<FoundLineView>, more: number, findings: Array<FindingView>, };

export type TrialPlanView = { id: number, name: string, what: string, local: boolean, values: Array<[string, string]>, 
/**
 * Environment variables that it needs and that are not set.
 */
unset: Array<string>, findings: Array<FindingView>, 
/**
 * Rules that forbid it.
 */
refused: Array<string>, 
/**
 * Needs a second confirmation.
 */
critical: boolean, 
/**
 * The setting with which Claude Code ignores its skills.
 */
blockingRule: string | null, };

export type TrialView = { works: boolean, 
/**
 * It may be fine, and only waits for a key or a sign-in.
 */
waiting: boolean, trouble: string | null, advice: string | null, version: string | null, protocol: string | null, instructions: string | null, tools: Array<ToolView>, 
/**
 * Roughly what an agent reads if it loads everything.
 */
tokens: number, 
/**
 * `null` if it does not offer any.
 */
skills: Array<ServedSkillView> | null, 
/**
 * Names of skills that it had before.
 */
gone: Array<string>, 
/**
 * When it was tried before, in seconds since 1970.
 */
before: number | null, changedTools: Array<ToolChangeView>, 
/**
 * In what it says about itself and its tools.
 */
findings: Array<FindingView>, 
/**
 * The end of what a program wrote.
 */
said: string | null, notes: Array<string>, seconds: number, };

export type ToolChangeView = { 
/**
 * `null` for what the server says about itself.
 */
tool: string | null, 
/**
 * `new`, `gone` or `changed`.
 */
kind: string, lines: Array<DiffLine>, };

export type ToolView = { name: string, description: string, tokens: number, };

export type ServedSkillView = { uri: string, name: string, description: string, files: number, 
/**
 * `new`, `changed` or `unknown`, if there is something to say.
 */
change: string | null, problems: Array<string>, findings: Array<FindingView>, 
/**
 * `SKILL.md`, to read it.
 */
text: string, };

export type PluginRow = { agent: string, id: string, name: string, market: string | null, version: string | null, description: string | null, enabled: boolean, 
/**
 * `user`, `project` or `local`.
 */
reach: string, 
/**
 * Who decides about it: `user`, `account`, `agent` or `hand`.
 */
keeper: string, canSwitch: boolean, canRemove: boolean, folder: string | null, parts: PluginParts, };

export type PluginParts = { skills: Array<string>, commands: Array<string>, subagents: Array<string>, 
/**
 * When, and what the agent then runs.
 */
hooks: Array<[string, string]>, 
/**
 * The name, and the command or address without keys.
 */
servers: Array<[string, string]>, connectors: Array<string>, languages: Array<string>, programs: Array<string>, code: Array<string>, };

export type Plugins = { plugins: Array<PluginRow>, 
/**
 * Those on this computer whose plugins Prowess can read, and whether
 * their program is there to change them.
 */
agents: Array<[string, boolean]>, unreadable: Array<string>, };

export type PluginSigns = { agent: string, id: string, name: string, enabled: boolean, findings: Array<FindingView>, };

export type PluginQuery = { words: string, 
/**
 * Whose plugins are of any use here.
 */
agents: Array<string>, 
/**
 * The one of them that is chosen.
 */
agent: string | null, group: string | null, order: PluginOrder, 
/**
 * Those to leave out, as the agent and the id.
 */
without: Array<[string, string]>, 
/**
 * How many of them are shown already.
 */
from: number, };

export type PluginOrder = "popular" | "trending" | "name" | "publisher";

export type PluginShelf = { fitting: number, 
/**
 * How many would fit for each agent, and who is behind its list.
 */
agents: Array<PluginSource>, 
/**
 * How many would fit in each group, and in all groups together.
 */
groups: Array<[string, number]>, inAllGroups: number, 
/**
 * It is known how much some have grown.
 */
trending: boolean, cards: Array<PluginCard>, 
/**
 * Lists that could not be had.
 */
missing: Array<string>, };

export type PluginSource = { agent: string, fitting: number, about: string, };

export type PluginCard = { 
/**
 * Its place in the list, to name it by.
 */
number: number, agent: string, 
/**
 * As it will be called once it is installed, if that is known.
 */
id: string, name: string, description: string, author: string | null, category: string | null, stars: number | null, 
/**
 * Counted by the maker of the agent.
 */
installs: number | null, 
/**
 * Those of the last week counted, if it has grown and that is known.
 */
week: number | null, 
/**
 * Where its files are, for people to read.
 */
source: string, 
/**
 * Why Prowess cannot install it.
 */
closed: string | null, };

export type PluginRequest = { "kind": "install", number: number, id: string, reach: string, } | { "kind": "listed", agent: string, id: string, } | { "kind": "enable", agent: string, id: string, } | { "kind": "disable", agent: string, id: string, } | { "kind": "remove", agent: string, id: string, } | { "kind": "update", agent: string, id: string, };

export type PluginPlanView = { id: number, agent: string, plugin: string, name: string, 
/**
 * `install`, `enable`, `disable`, `remove` or `update`.
 */
kind: string, reach: string, source: string | null, revision: string | null, parts: PluginParts, findings: Array<FindingView>, 
/**
 * What Prowess will run, in words.
 */
commands: Array<string>, refused: Array<string>, critical: boolean, };

export type MemberView = { 
/**
 * `skill`, `server` or `plugin`.
 */
kind: string, name: string, 
/**
 * For a plugin, whose it is.
 */
agent: string | null, 
/**
 * `null` if it is not installed here any more.
 */
on: boolean | null, };

export type SetView = { name: string, 
/**
 * `null` if only a part is on, or nothing of it is installed.
 */
on: boolean | null, members: Array<MemberView>, };

export type Sets = { sets: Array<SetView>, 
/**
 * What can be put into one.
 */
choices: Array<MemberView>, };

export type SetSwitch = "on" | "off" | "only";

export type SetPlanView = { id: number, name: string, 
/**
 * First what goes off, then what goes on.
 */
changes: Array<MemberView>, 
/**
 * What stays as it is although it should not, and why.
 */
left: Array<string>, 
/**
 * Skills with critical findings that would be turned on.
 */
critical: Array<string>, 
/**
 * Rules that forbid it.
 */
refused: Array<string>, };

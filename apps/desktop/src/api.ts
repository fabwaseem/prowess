// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { invoke } from "@tauri-apps/api/core";
import type {
  Adopted,
  AgentRow,
  AppInfo,
  CostView,
  Details,
  DiffLine,
  FindingView,
  GuidePlan,
  GuideText,
  Guides,
  Health,
  MemberView,
  NewVersion,
  FoundView,
  LabelView,
  Linked,
  Offer,
  Overview,
  PlanView,
  PluginPlanView,
  PluginQuery,
  PluginRequest,
  PluginShelf,
  Hooks,
  KeptView,
  SafeKeys,
  Recommended,
  MadePlugin,
  PluginRecipe,
  ModelView,
  OpinionView,
  OwnTextView,
  CheckedTextView,
  CaseView,
  TestPlanView,
  TriedView,
  QuestionView,
  TopicKind,
  TraceView,
  PluginSigns,
  Plugins,
  ProjectView,
  Query,
  Relation,
  Request,
  Rules,
  Scanned,
  ServerDraft,
  ServerOffer,
  ServerPlanView,
  ServerQuery,
  ServerRequest,
  ServerShelf,
  Servers,
  SetPlanView,
  SetSwitch,
  Sets,
  SetupPlanView,
  SetupSaved,
  Shelf,
  Source,
  TrialPlanView,
  TrialView,
  Update,
  UpkeepView,
} from "./bindings";

/** A program that Prowess does not know, as the user describes it. */
export interface OwnAgent {
  name: string;
  skills?: string;
  projectSkills?: string;
  servers?: string;
  projectServers?: string;
  variables: boolean;
}

export const api = {
  /** Tells the system which look the window has. True if it draws a material behind the page. */
  dressWindow: (theme: string) => invoke<boolean>("dress_window", { theme }),
  appInfo: () => invoke<AppInfo>("app_info"),
  /** Downloads a newer version of Prowess, if there is one. */
  fetchUpdate: () => invoke<NewVersion | null>("fetch_update"),
  /** Does not come back unless it fails. */
  installUpdate: () => invoke<void>("install_update"),
  licences: () => invoke<string>("licences"),
  chooseProject: () => invoke<boolean>("choose_project"),
  closeProject: () => invoke<void>("close_project"),
  overview: () => invoke<Overview>("overview"),
  details: (name: string) => invoke<Details>("details", { name }),
  readFile: (name: string, path: string) => invoke<string>("read_file", { name, path }),
  reveal: (name: string) => invoke<void>("reveal", { name }),
  scan: () => invoke<Scanned[]>("scan"),
  inspect: (source: string, path: string) => invoke<Details>("inspect", { source, path }),
  glance: (source: string, path: string) => invoke<string | null>("glance", { source, path }),
  readInspected: (path: string) => invoke<string>("read_inspected", { path }),
  /** The titles of the changes in an update. Asks its source. */
  news: (id: number, name: string) => invoke<string[]>("news", { id, name }),
  compare: (id: number, name: string, path: string) => invoke<DiffLine[]>("compare", { id, name, path }),
  project: () => invoke<ProjectView | null>("project"),
  /** Asks the public lists. */
  recommend: () => invoke<Recommended[]>("recommend"),
  startProjectFile: (withOthers: boolean) => invoke<string[]>("start_project_file", { import: withOthers }),
  recent: () => invoke<string[]>("recent"),
  openRecent: (path: string) => invoke<void>("open_recent", { path }),
  updates: () => invoke<Update[]>("updates"),
  rules: () => invoke<Rules>("rules"),
  chooseAgents: (ids: string[]) => invoke<void>("choose_agents", { ids }),
  health: () => invoke<Health[]>("health"),
  /** Marks danger signs as harmless, or takes that back. */
  markSafe: (ids: string[], safe: boolean) => invoke<void>("mark_safe", { ids, safe }),
  deleteLink: (path: string) => invoke<void>("delete_link", { path }),
  /** Some of all the skills there are, and how many there would be. */
  discover: (query: Query) => invoke<Shelf>("discover", { query }),
  /** Fetches the list with every skill, which can take minutes. */
  wholeList: () => invoke<void>("whole_list"),
  relations: () => invoke<Relation[]>("relations"),
  adoptExact: () => invoke<Adopted>("adopt_exact"),
  sources: () => invoke<Source[]>("sources"),
  lookAt: (source: string) => invoke<Offer[]>("look_at", { source }),
  /** Nothing if the user chose no folder. */
  sets: () => invoke<Sets>("sets"),
  labels: () => invoke<LabelView[]>("labels"),
  setLabel: (label: LabelView) => invoke<LabelView>("set_label", { label }),
  /** Also inside the files of what is installed. */
  searchInstalled: (words: string) => invoke<FoundView[]>("search_installed", { words }),
  /** What a link named, once. */
  takeLink: () => invoke<Linked | null>("take_link"),
  addOwnAgent: (agent: OwnAgent) => invoke<void>("add_own_agent", { ...agent }),
  removeOwnAgent: (id: string) => invoke<void>("remove_own_agent", { id }),
  /** Nothing if the user chose no file. */
  shareSet: (name: string) => invoke<SetupSaved | null>("share_set", { name }),
  saveSetup: () => invoke<SetupSaved | null>("save_setup"),
  setupFile: () => invoke<SetupPlanView | null>("setup_file"),
  setupFolder: () => invoke<SetupPlanView | null>("setup_folder"),
  setupAt: (address: string) => invoke<SetupPlanView>("setup_at", { address }),
  loadSetup: (id: number, allowCritical: boolean) => invoke<void>("load_setup", { id, allowCritical }),
  guides: () => invoke<Guides>("guides"),
  guideText: (name: string) => invoke<GuideText>("guide_text", { name }),
  /** `seen` says which text was changed, and `also` are files that say the same. */
  saveGuide: (name: string, text: string, seen: string | null, also: string[]) => invoke<void>("save_guide", { name, text, seen, also }),
  compareGuides: (one: string, other: string) => invoke<DiffLine[]>("compare_guides", { one, other }),
  planGuide: (name: string) => invoke<GuidePlan>("plan_guide", { name }),
  shareGuide: (id: number) => invoke<void>("share_guide", { id }),
  undoGuide: (id: number) => invoke<void>("undo_guide", { id }),
  /** `before` is the name of the one to change. */
  saveSet: (before: string | null, name: string, members: MemberView[]) => invoke<void>("save_set", { before, name, members }),
  deleteSet: (name: string) => invoke<void>("delete_set", { name }),
  planSet: (name: string, how: SetSwitch) => invoke<SetPlanView>("plan_set", { name, switch: how }),
  applySet: (id: number, allowCritical: boolean) => invoke<void>("apply_set", { id, allowCritical }),
  /** What helps to understand a bug, without anything private. */
  report: () => invoke<string>("report"),
  openBugForm: () => invoke<void>("open_bug_form"),
  /** Ends what is being downloaded. */
  stop: () => invoke<boolean>("stop"),
  lookInFile: () => invoke<Offer[] | null>("look_in_file"),
  lookInFolder: () => invoke<Offer[] | null>("look_in_folder"),
  /** `null` if no folder was chosen. */
  makePlugin: (recipe: PluginRecipe) => invoke<MadePlugin | null>("make_plugin", { recipe }),
  createSkill: (name: string, description: string) => invoke<Offer[] | null>("create_skill", { name, description }),
  review: (id: string) => invoke<Offer>("review", { id }),
  dismiss: (id: string) => invoke<void>("dismiss", { id }),
  forgetSource: (source: string) => invoke<void>("forget_source", { source }),
  plan: (request: Request) => invoke<PlanView>("plan", { request }),
  /** `also` are servers to remove as well. */
  apply: (id: number, allowCritical: boolean, also: string[]) => invoke<void>("apply", { id, allowCritical, also }),
  discard: () => invoke<void>("discard"),
  servers: () => invoke<Servers>("servers"),
  /** Asks npm, PyPI and GitHub whether the servers are still looked after. */
  checkUpkeep: () => invoke<UpkeepView>("check_upkeep"),
  discoverServers: (query: ServerQuery) => invoke<ServerShelf>("discover_servers", { query }),
  /** Fetches the list with every server, which can take a minute. */
  wholeServerList: () => invoke<void>("whole_server_list"),
  /** Asks the registry what it takes to use a server. */
  lookAtServer: (name: string) => invoke<ServerOffer>("look_at_server", { name }),
  openServerPage: (name: string) => invoke<void>("open_server_page", { name }),
  understandServer: (text: string) => invoke<ServerDraft[]>("understand_server", { text }),
  planServer: (request: ServerRequest) => invoke<ServerPlanView>("plan_server", { request }),
  /** Also says what is not possible, and why. */
  planServers: (requests: ServerRequest[]) => invoke<[ServerPlanView[], string[]]>("plan_servers", { requests }),
  /** `also` are skills to remove as well. */
  applyServer: (id: number, allowCritical: boolean, also: string[]) =>
    invoke<void>("apply_server", { id, allowCritical, also }),
  /** What everything adds to the start of these agents. */
  kept: () => invoke<KeptView[]>("kept"),
  keptText: (path: string) => invoke<string>("kept_text", { path }),
  traces: (names: string) => invoke<TraceView[]>("traces", { names }),
  hooks: () => invoke<Hooks>("hooks"),
  costs: (agents: string[]) => invoke<CostView[]>("costs", { agents }),
  /** What testing this copy would start. Starts nothing. */
  planTrial: (name: string, agent: string, path: string) => invoke<TrialPlanView>("plan_trial", { name, agent, path }),
  /** Can take a minute, if a program has to be downloaded first. */
  tryServer: (id: number, allowCritical: boolean) => invoke<TrialView>("try_server", { id, allowCritical }),
  moveKeys: (name: string, back: boolean) => invoke<void>("move_keys", { name, back }),
  models: () => invoke<ModelView[]>("models"),
  /** What a model would read. Sends nothing. */
  question: (kind: TopicKind, name: string, agent: string | null, model: string) =>
    invoke<QuestionView>("question", { kind, name, agent, model }),
  /** Fails if the skill is somebody else's. */
  ownText: (name: string) => invoke<OwnTextView>("own_text", { name }),
  checkText: (name: string, text: string) => invoke<CheckedTextView>("check_text", { name, text }),
  saveText: (name: string, text: string, seen: string) => invoke<OwnTextView>("save_text", { name, text, seen }),
  /** Asks nobody yet. */
  planSkillTest: (name: string, text: string, cases: CaseView[]) => invoke<TestPlanView>("plan_skill_test", { name, text, cases }),
  testSkill: (id: number) => invoke<TriedView[]>("test_skill", { id }),
  opinion: (id: number) => invoke<OpinionView>("opinion", { id }),
  safeKeys: () => invoke<SafeKeys[]>("safe_keys"),
  forgetKeys: (place: string) => invoke<void>("forget_keys", { place }),
  undoServer: () => invoke<string>("undo_server"),
  plugins: () => invoke<Plugins>("plugins"),
  /** Reads every file of every plugin. */
  pluginSigns: () => invoke<PluginSigns[]>("plugin_signs"),
  discoverPlugins: (query: PluginQuery) => invoke<PluginShelf>("discover_plugins", { query }),
  planPlugin: (request: PluginRequest) => invoke<PluginPlanView>("plan_plugin", { request }),
  planPlugins: (requests: PluginRequest[]) => invoke<[PluginPlanView[], string[]]>("plan_plugins", { requests }),
  /** The agent does it, which can take minutes. Returns files that are not as they were shown. */
  applyPlugin: (id: number, allowCritical: boolean) => invoke<string[]>("apply_plugin", { id, allowCritical }),
  revealPlugin: (agent: string, id: string) => invoke<void>("reveal_plugin", { agent, id }),
  openConnectors: (agent: string) => invoke<void>("open_connectors", { agent }),
};

/** Runs one thing at a time and shows what went wrong, if anything. */
/** `stops` if the user may stop it, because it can take long. */
export type Run = (doing: string, work: () => Promise<string | void>, stops?: boolean) => Promise<void>;
export type Ask = (wanted: Request) => void;

export const count = (n: number, thing: string) => `${n.toLocaleString()} ${thing}${n === 1 ? "" : "s"}`;

/** `github:owner/repo` as people write it. */
export const plainSource = (source: string) => source.replace(/^(github|git|web|path):/, "").replace(/^https:\/\//, "");

const SEVERITIES = ["critical", "high", "medium", "low", "info"];
const rank = (severity: string) => SEVERITIES.indexOf(severity);

export const bySeverity = (a: FindingView, b: FindingView) => rank(a.severity) - rank(b.severity);

/** What the user has marked as safe does not count. */
export const isSerious = (finding: FindingView) =>
  !finding.accepted && (finding.severity === "critical" || finding.severity === "high");

export type Mark = (ids: string[], safe: boolean) => void;

/** Some keep their skills in the account, where Prowess cannot put any. */
export const takesSkills = (agent: AgentRow) => agent.folders.length > 0;

export const folderName = (path: string) => path.split(/[\\/]/).filter(Boolean).pop() ?? path;

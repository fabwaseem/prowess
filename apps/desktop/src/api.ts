import { invoke } from "@tauri-apps/api/core";
import type {
  Adopted,
  AppInfo,
  Details,
  DiffLine,
  FindingView,
  Health,
  NewVersion,
  Offer,
  Overview,
  PlanView,
  ProjectView,
  Query,
  Relation,
  Request,
  Rules,
  Scanned,
  ServerDraft,
  ServerOffer,
  ServerPlanView,
  ServerRequest,
  Servers,
  Shelf,
  Source,
  Update,
} from "./bindings";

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
  compare: (id: number, name: string, path: string) => invoke<DiffLine[]>("compare", { id, name, path }),
  project: () => invoke<ProjectView | null>("project"),
  startProjectFile: () => invoke<string[]>("start_project_file"),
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
  relations: () => invoke<Relation[]>("relations"),
  adoptExact: () => invoke<Adopted>("adopt_exact"),
  sources: () => invoke<Source[]>("sources"),
  lookAt: (source: string) => invoke<Offer[]>("look_at", { source }),
  /** Nothing if the user chose no folder. */
  lookInFolder: () => invoke<Offer[] | null>("look_in_folder"),
  createSkill: (name: string, description: string) => invoke<Offer[] | null>("create_skill", { name, description }),
  review: (id: string) => invoke<Offer>("review", { id }),
  dismiss: (id: string) => invoke<void>("dismiss", { id }),
  forgetSource: (source: string) => invoke<void>("forget_source", { source }),
  plan: (request: Request) => invoke<PlanView>("plan", { request }),
  /** `also` are servers to remove as well. */
  apply: (id: number, allowCritical: boolean, also: string[]) => invoke<void>("apply", { id, allowCritical, also }),
  discard: () => invoke<void>("discard"),
  servers: () => invoke<Servers>("servers"),
  searchServers: (words: string) => invoke<ServerOffer[]>("search_servers", { words }),
  understandServer: (text: string) => invoke<ServerDraft[]>("understand_server", { text }),
  planServer: (request: ServerRequest) => invoke<ServerPlanView>("plan_server", { request }),
  /** `also` are skills to remove as well. */
  applyServer: (id: number, allowCritical: boolean, also: string[]) =>
    invoke<void>("apply_server", { id, allowCritical, also }),
  undoServer: () => invoke<string>("undo_server"),
};

/** Runs one thing at a time and shows what went wrong, if anything. */
export type Run = (doing: string, work: () => Promise<string | void>) => Promise<void>;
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

export const folderName = (path: string) => path.split(/[\\/]/).filter(Boolean).pop() ?? path;

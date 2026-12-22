import { invoke } from "@tauri-apps/api/core";
import type {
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
  Request,
  Rules,
  Scanned,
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
  readInspected: (path: string) => invoke<string>("read_inspected", { path }),
  compare: (id: number, name: string, path: string) => invoke<DiffLine[]>("compare", { id, name, path }),
  project: () => invoke<ProjectView | null>("project"),
  startProjectFile: () => invoke<void>("start_project_file"),
  recent: () => invoke<string[]>("recent"),
  openRecent: (path: string) => invoke<void>("open_recent", { path }),
  updates: () => invoke<Update[]>("updates"),
  rules: () => invoke<Rules>("rules"),
  chooseAgents: (ids: string[]) => invoke<void>("choose_agents", { ids }),
  health: () => invoke<Health[]>("health"),
  sources: () => invoke<Source[]>("sources"),
  search: (text: string) => invoke<Offer[]>("search", { text }),
  lookAt: (source: string) => invoke<Offer[]>("look_at", { source }),
  /** Nothing if the user chose no folder. */
  lookInFolder: () => invoke<Offer[] | null>("look_in_folder"),
  createSkill: (name: string, description: string) => invoke<Offer[] | null>("create_skill", { name, description }),
  review: (id: string) => invoke<Offer>("review", { id }),
  dismiss: (id: string) => invoke<void>("dismiss", { id }),
  forgetSource: (source: string) => invoke<void>("forget_source", { source }),
  plan: (request: Request) => invoke<PlanView>("plan", { request }),
  apply: (id: number, allowCritical: boolean) => invoke<void>("apply", { id, allowCritical }),
  discard: () => invoke<void>("discard"),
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

export const isSerious = (finding: FindingView) => finding.severity === "critical" || finding.severity === "high";

export const folderName = (path: string) => path.split(/[\\/]/).filter(Boolean).pop() ?? path;

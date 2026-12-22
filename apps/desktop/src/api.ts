import { invoke } from "@tauri-apps/api/core";
import type { Health, Offer, Overview, PlanView, Request, Source } from "./bindings";

export const api = {
  chooseProject: () => invoke<boolean>("choose_project"),
  closeProject: () => invoke<void>("close_project"),
  overview: () => invoke<Overview>("overview"),
  health: () => invoke<Health[]>("health"),
  sources: () => invoke<Source[]>("sources"),
  search: (text: string) => invoke<Offer[]>("search", { text }),
  lookAt: (source: string) => invoke<Offer[]>("look_at", { source }),
  forgetSource: (source: string) => invoke<void>("forget_source", { source }),
  plan: (request: Request) => invoke<PlanView>("plan", { request }),
  apply: (id: number, allowCritical: boolean) => invoke<void>("apply", { id, allowCritical }),
  discard: () => invoke<void>("discard"),
};

export const count = (n: number, thing: string) => `${n} ${thing}${n === 1 ? "" : "s"}`;

/** `github:owner/repo` as people write it. */
export const plainSource = (source: string) => source.replace(/^github:/, "").replace(/^git:/, "");

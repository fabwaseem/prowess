// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { api } from "./api";

export type Theme = "system" | "light" | "dark";
const KEY = "theme";

export function savedTheme(): Theme {
  const saved = localStorage.getItem(KEY);
  return saved === "light" || saved === "dark" ? saved : "system";
}

export function applyTheme(theme: Theme) {
  const { dataset } = document.documentElement;
  if (theme === "system") delete dataset.theme;
  else dataset.theme = theme;
  localStorage.setItem(KEY, theme);
  // The page is only see-through where the system draws something behind it.
  api.dressWindow(theme).then(
    (material) => (dataset.material = String(material)),
    (error: unknown) => console.warn("the window keeps its plain background:", error),
  );
}

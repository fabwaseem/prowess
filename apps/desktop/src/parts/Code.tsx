// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { toJsxRuntime } from "hast-util-to-jsx-runtime";
import dockerfile from "highlight.js/lib/languages/dockerfile";
import powershell from "highlight.js/lib/languages/powershell";
import { common, createLowlight } from "lowlight";
import { memo } from "react";
import { Fragment, jsx, jsxs } from "react/jsx-runtime";

const highlighter = createLowlight({ ...common, dockerfile, powershell });
highlighter.registerAlias({
  bash: ["shell-session", "terminal", "env"],
  javascript: ["mjs", "cjs"],
  typescript: ["mts", "cts"],
  json: ["jsonl", "json5"],
  xml: ["vue", "svelte", "astro"],
});
/** Colouring more than this would hold up the window. */
const LONGEST = 150_000;

/** What a file is written in, by its name. Undefined for plain text. */
export function languageOf(path: string) {
  const name = path.split(/[\\/]/).pop()!.toLowerCase();
  if (name === "dockerfile" || name === "makefile") return name;
  const ending = name.includes(".") ? name.split(".").pop()! : "";
  return highlighter.registered(ending) ? ending : undefined;
}

/** Text in colour. It goes inside a `pre` or `code`. */
export const Code = memo(function Code({ text, language }: { text: string; language?: string }) {
  if (!language || text.length > LONGEST || !highlighter.registered(language)) return text;
  return toJsxRuntime(highlighter.highlight(language, text), { Fragment, jsx, jsxs });
});

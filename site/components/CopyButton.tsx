// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

"use client";

import { Copy01Icon, Tick02Icon } from "@hugeicons/core-free-icons";
import { useEffect, useState } from "react";
import { Icon } from "./Icon";

export function CopyButton({ text, className }: { text: string; className?: string }) {
  const [said, setSaid] = useState<"Copied" | "Select the text to copy it">();
  useEffect(() => {
    if (!said) return;
    const timer = setTimeout(() => setSaid(undefined), 2000);
    return () => clearTimeout(timer);
  }, [said]);
  return (
    <button
      type="button"
      className={className}
      onClick={() => navigator.clipboard.writeText(text).then(() => setSaid("Copied"), () => setSaid("Select the text to copy it"))}
    >
      <Icon icon={said === "Copied" ? Tick02Icon : Copy01Icon} size={16} />
      <span aria-live="polite">{said ?? "Copy"}</span>
    </button>
  );
}

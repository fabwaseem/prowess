// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Robot01Icon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon, type IconSvgElement } from "@hugeicons/react";
import { LOGOS } from "../logos";

/** Decoration only: what it means is always said in words next to it. */
export function Icon({ of, size = 18 }: { of: IconSvgElement; size?: number }) {
  return <HugeiconsIcon icon={of} size={size} strokeWidth={1.7} aria-hidden="true" focusable="false" />;
}

/** Decoration only, as well. */
export function AgentIcon({ id, size = 18 }: { id: string; size?: number }) {
  // A title inside would show up instead of what the button around it says.
  const logo = LOGOS[id]?.replace(/<title>.*?<\/title>/, "");
  if (!logo) return <Icon of={Robot01Icon} size={size} />;
  // These are files of this app and of a package in it, never of a user.
  return <span className="logo" style={{ fontSize: size }} aria-hidden="true" dangerouslySetInnerHTML={{ __html: logo }} />;
}

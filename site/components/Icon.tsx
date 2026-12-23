// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { HugeiconsIcon, type IconSvgElement } from "@hugeicons/react";

export function Icon({ icon, size = 18, className }: { icon: IconSvgElement; size?: number; className?: string }) {
  return <HugeiconsIcon icon={icon} size={size} strokeWidth={1.8} className={className} aria-hidden="true" />;
}

export function Logo({ id, size = 20 }: { id: string; size?: number }) {
  // Small SVG files of our own: there is nothing for next/image to shrink.
  return <img src={`/logos/${id}.svg`} alt="" width={size} height={size} loading="lazy" />;
}

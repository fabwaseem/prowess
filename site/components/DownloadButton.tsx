// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

"use client";

import { Download04Icon } from "@hugeicons/core-free-icons";
import { SYSTEM_NAMES, useDevice } from "../lib/device";
import { Icon } from "./Icon";

/** Starts the download for this device, or leads to the list for all others. */
export function DownloadButton({ short }: { short?: boolean }) {
  const { system, intelMac } = useDevice();
  const direct = system && !intelMac;
  return (
    <a className="button gold" href={direct ? `/download/${system}` : "/#download"}>
      <Icon icon={Download04Icon} />
      {direct && !short ? `Download for ${SYSTEM_NAMES[system]}` : "Download"}
    </a>
  );
}

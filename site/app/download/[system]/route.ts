// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { LATEST_PAGE, isSystem, latestRelease } from "../../../lib/release.ts";

/** /download/windows and the others always lead to the file of the newest release. */
export async function GET(_request: Request, { params }: { params: Promise<{ system: string }> }) {
  const { system } = await params;
  if (!isSystem(system)) return new Response("There is no download for this system.", { status: 404 });
  const release = await latestRelease();
  return new Response(null, {
    status: 302,
    headers: { Location: release?.files[system] ?? LATEST_PAGE, "Cache-Control": "no-store" },
  });
}

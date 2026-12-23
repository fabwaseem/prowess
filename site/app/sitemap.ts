// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import type { MetadataRoute } from "next";
import { ADDRESS } from "../lib/address";
import { DOCS } from "../lib/docs";

export default function sitemap(): MetadataRoute.Sitemap {
  const pages = ["/docs", ...DOCS.map(({ slug }) => `/docs/${slug}`)];
  return [{ url: ADDRESS, changeFrequency: "weekly" }, ...pages.map((page) => ({ url: ADDRESS + page, changeFrequency: "weekly" as const }))];
}

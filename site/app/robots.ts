// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import type { MetadataRoute } from "next";
import { ADDRESS } from "../lib/address";

export default function robots(): MetadataRoute.Robots {
  return { rules: { userAgent: "*", allow: "/", disallow: "/download/" }, sitemap: `${ADDRESS}/sitemap.xml` };
}

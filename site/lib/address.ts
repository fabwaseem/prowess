// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

/** Vercel tells the build which domain the site has. */
const domain = process.env.VERCEL_PROJECT_PRODUCTION_URL;
export const ADDRESS = domain ? `https://${domain}` : "http://localhost:3000";

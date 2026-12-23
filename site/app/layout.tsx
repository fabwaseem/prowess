// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import type { Metadata, Viewport } from "next";
import localFont from "next/font/local";
import type { ReactNode } from "react";
import { Shell } from "../components/Shell";
import { ADDRESS } from "../lib/address";
import { FOUNDER } from "../lib/founder";
import "./globals.css";

const sans = localFont({ src: "./fonts/mona-sans.woff2", variable: "--sans", weight: "200 900", declarations: [{ prop: "font-stretch", value: "75% 125%" }] });
const mono = localFont({ src: "./fonts/jetbrains-mono.woff2", variable: "--mono", weight: "100 800", preload: false });

const title = "Prowess: package manager for AI coding agents";
const description = "Find, install, update and check skills, MCP servers and plugins for Claude Code, Codex, Copilot, Cursor and 33 more agents. A free desktop app and command line for Windows, macOS and Linux.";

export const metadata: Metadata = {
  metadataBase: new URL(ADDRESS),
  title,
  description,
  authors: [{ name: FOUNDER.name, url: FOUNDER.site }],
  creator: FOUNDER.name,
  alternates: { canonical: "/" },
  openGraph: { type: "website", siteName: "Prowess", url: "/", title, description },
  twitter: { card: "summary_large_image", title, description },
};
export const viewport: Viewport = { themeColor: "#d5e8f7", colorScheme: "light" };

export default function Layout({ children }: { children: ReactNode }) {
  return (
    <html lang="en" className={`${sans.variable} ${mono.variable}`} data-scroll-behavior="smooth">
      <body>
        <Shell>{children}</Shell>
      </body>
    </html>
  );
}

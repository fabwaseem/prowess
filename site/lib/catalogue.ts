// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

/** What the app showed on 23 December 2026, for the demo on the page. */
export type Kind = "skills" | "servers" | "plugins";
export type Item = { name: string; by: string; about: string; count: string; colour: string; mark: string; official?: true };

const TEAL = "#1f8a7e";
const BLUE = "#3478dc";
const SLATE = "#667080";
const ORANGE = "#d3671f";
const PINK = "#cf4485";
const RED = "#d2453d";
const GREEN = "#358d4c";

export const TOTALS: Record<Kind, number> = { skills: 120_437, servers: 101_642, plugins: 677 };

export const CATALOGUE: Record<Kind, Item[]> = {
  skills: [
    { name: "find-skills", by: "vercel-labs/skills", about: "Helps users discover and install agent skills.", count: "4.9M", colour: TEAL, mark: "Fs", official: true },
    { name: "agent-browser", by: "vercel-labs/agent-browser", about: "Browser automation CLI for AI agents.", count: "2.2M", colour: BLUE, mark: "Ab", official: true },
    { name: "grill-me", by: "mattpocock/skills", about: "A relentless interview to sharpen a plan or design.", count: "1.8M", colour: RED, mark: "Gm" },
    { name: "tdd", by: "mattpocock/skills", about: "Test-driven development.", count: "1.4M", colour: GREEN, mark: "Td" },
    { name: "frontend-design", by: "anthropics/skills", about: "Guidance for distinctive, intentional visual design.", count: "1.3M", colour: PINK, mark: "Fd", official: true },
    { name: "hyperframes-cli", by: "heygen-com/hyperframes", about: "Scaffold, check frames, edit timelines and render.", count: "2M", colour: SLATE, mark: "Hc" },
  ],
  servers: [
    { name: "browser-use", by: "com.browser-use", about: "Run web tasks, fill forms, extract data.", count: "124.2K", colour: BLUE, mark: "Bu", official: true },
    { name: "Fetch", by: "io.github.modelcontextprotocol", about: "Fetches web content and converts it to Markdown.", count: "93.1K", colour: ORANGE, mark: "Fe", official: true },
    { name: "Filesystem", by: "io.github.modelcontextprotocol", about: "Read, write, search and edit files in allowed folders.", count: "93.1K", colour: GREEN, mark: "Fi", official: true },
    { name: "Git", by: "io.github.modelcontextprotocol", about: "Status, diff, log, commit, branch and more.", count: "93.1K", colour: ORANGE, mark: "Gi", official: true },
    { name: "HyperFrames", by: "com.heygen", about: "Edit your videos in chat, rendered to MP4.", count: "112.4K", colour: TEAL, mark: "Hy", official: true },
    { name: "Time", by: "io.github.modelcontextprotocol", about: "Current time lookup and conversion.", count: "93.1K", colour: RED, mark: "Ti", official: true },
  ],
  plugins: [
    { name: "frontend-design", by: "Anthropic", about: "Create distinctive, production-grade frontend interfaces.", count: "1.3M", colour: PINK, mark: "Fd" },
    { name: "superpowers", by: "obra/superpowers", about: "Teaches Claude brainstorming and subagent driven development.", count: "1.2M", colour: GREEN, mark: "Su" },
    { name: "code-review", by: "Anthropic", about: "Automated code review for pull requests.", count: "483.2K", colour: TEAL, mark: "Cr" },
    { name: "context7", by: "Upstash", about: "MCP server for up-to-date documentation lookup.", count: "445.8K", colour: TEAL, mark: "Co" },
    { name: "code-simplifier", by: "Anthropic", about: "Simplifies and refines code for clarity.", count: "374.2K", colour: SLATE, mark: "Cs" },
    { name: "github", by: "anthropics/claude-plugins-official", about: "Official GitHub MCP server for repository management.", count: "347.7K", colour: ORANGE, mark: "Gh" },
  ],
};

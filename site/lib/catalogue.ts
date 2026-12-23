// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import {
  AiBrain01Icon, CloudIcon, ComputerTerminal01Icon, EyeIcon, File01Icon, GitBranchIcon, GlobalIcon, Layers01Icon,
  PaintBoardIcon, Robot01Icon, Search01Icon, Shield01Icon, SourceCodeIcon, TestTube01Icon,
} from "@hugeicons/core-free-icons";
import facts from "./facts.json" with { type: "json" };

/** What the app showed on 23 December 2026, for the demo on the page. */
export type Kind = "skills" | "servers" | "plugins";
export type Hue = "blue" | "teal" | "green" | "orange" | "red" | "pink" | "violet" | "slate";
export type Sign = { severity: string; title: string; advice: string; place: string; evidence?: string };
export type Item = {
  name: string;
  by: string;
  about: string;
  count: string;
  hue: Hue;
  /** Its topic's icon, or else two letters. */
  glyph: typeof GlobalIcon | string;
  topic: string;
  official?: true;
  /** The commit that would be installed. */
  version?: string;
  /** Only MCP servers: the name agents get, and what they start or connect to. */
  id?: string;
  runs?: string;
  /** The variable that has to hold a key. */
  key?: string;
  /** Only plugins: where it comes from. */
  source?: string;
};

export const TOTALS: Record<Kind, number> = { skills: 120_437, servers: 101_642, plugins: 326 };

const SKILLS = "688f28b";
const FRAMES = "fe3465b";
const MCP = "io.github.modelcontextprotocol";
const OFFICIAL = "anthropics/claude-plugins-official";

export const CATALOGUE: Record<Kind, Item[]> = {
  skills: [
    { name: "find-skills", by: "vercel-labs/skills", about: "Helps users discover and install agent skills. Use when the user asks to find or install a skill, or asks whether one exists for a task. Skip ordinary how-to questions that need no new…", count: "4.9M", hue: "teal", glyph: Search01Icon, topic: "Research", official: true, version: "cf40f6e" },
    { name: "agent-browser", by: "vercel-labs/agent-browser", about: "Browser automation CLI for AI agents. Use when the user needs to interact with websites, including navigating pages, filling forms, clicking buttons, taking screenshots, extracting…", count: "2.2M", hue: "blue", glyph: GlobalIcon, topic: "Web and mobile", official: true, version: "4afc37c" },
    { name: "hyperframes-cli", by: "heygen-com/hyperframes", about: "HyperFrames CLI - scaffold, check frames, edit timelines, preview, render, share and project history; read JSON and recover from failures.", count: "2M", hue: "slate", glyph: ComputerTerminal01Icon, topic: "Development", version: FRAMES },
    { name: "hyperframes", by: "heygen-com/hyperframes", about: "Read first to make, edit, animate or render any video with HyperFrames (HTML rendered to video), including launch films, explainers, music videos, charts, maps, vertical clips, title…", count: "2M", hue: "orange", glyph: "Hy", topic: "Other", version: FRAMES },
    { name: "media-use", by: "heygen-com/hyperframes", about: "Get or make any media for a HyperFrames video - music, sound effects, images, icons, logos, voiceover, avatar and generated video, transcripts, cutouts, colour grades and looks - with…", count: "1.9M", hue: "pink", glyph: "MU", topic: "Other", version: FRAMES },
    { name: "grill-me", by: "mattpocock/skills", about: "A relentless interview to sharpen a plan or design.", count: "1.8M", hue: "red", glyph: "GM", topic: "Other", version: SKILLS },
    { name: "hyperframes-registry", by: "heygen-com/hyperframes", about: "About 450 ready-made HyperFrames blocks and components installed as editable source - transitions, overlays, titles, kinetic type, captions, charts, map overlays, 3D, camera moves. Use…", count: "1.8M", hue: "teal", glyph: "HR", topic: "Other", version: FRAMES },
    { name: "grill-with-docs", by: "mattpocock/skills", about: "A relentless interview to sharpen a plan or design, which also creates docs (ADR's and glossary) as we go.", count: "1.5M", hue: "blue", glyph: File01Icon, topic: "Writing", version: SKILLS },
    { name: "improve-codebase-architecture", by: "mattpocock/skills", about: "Scan a codebase for deepening opportunities, present them as a visual HTML report, then grill through whichever one you pick.", count: "1.4M", hue: "slate", glyph: Layers01Icon, topic: "Development", version: SKILLS },
    { name: "tdd", by: "mattpocock/skills", about: "Test-driven development. Use when the user wants to build features or fix bugs test-first, mentions \"red-green-refactor\", or wants integration tests.", count: "1.4M", hue: "green", glyph: TestTube01Icon, topic: "Quality", version: SKILLS },
    { name: "grilling", by: "mattpocock/skills", about: "Grill the user relentlessly about a plan, decision, or idea. Use when the user wants to stress-test their thinking, or uses any 'grill' trigger phrases.", count: "1.3M", hue: "teal", glyph: "Gr", topic: "Other", version: SKILLS },
    { name: "frontend-design", by: "anthropics/skills", about: "Guidance for distinctive, intentional visual design when building new UI or reshaping an existing one. Helps with aesthetic direction, typography, and making choices that don't read as…", count: "1.3M", hue: "pink", glyph: PaintBoardIcon, topic: "Design", official: true, version: "719bc4d" },
  ],
  servers: [
    { name: "browser-use", by: "com.browser-use", about: "Stealth browser infrastructure for AI agents: run web tasks, fill forms, extract data.", count: "124.2K", hue: "blue", glyph: GlobalIcon, topic: "Web and mobile", official: true, id: "browser-use", version: "1.0.12", runs: "https://api.browser-use.com/v3/mcp", key: "BROWSER_USE_X_BROWSER_USE_API_KEY" },
    { name: "HyperFrames", by: "com.heygen", about: "Edit your videos in chat: cuts, captions, hooks and motion effects, rendered to MP4.", count: "112.4K", hue: "orange", glyph: "Hy", topic: "Other", official: true, id: "hyperframes", version: "1.0.2", runs: "https://mcp.heygen.com/mcp/hyperframes/" },
    { name: "Scrapling MCP Server", by: "io.github.D4Vinci", about: "Web scraping with stealth HTTP, real browsers, and Cloudflare bypass. CSS selectors supported.", count: "110.3K", hue: "violet", glyph: "Sc", topic: "Other", id: "Scrapling", version: "0.5.4", runs: "uvx scrapling==0.5.4" },
    { name: "Everything", by: MCP, about: "Reference server that exercises every MCP feature: tools, resources, prompts, sampling and more", count: "93.1K", hue: "blue", glyph: "Ev", topic: "Other", official: true, id: "server-everything", version: "2.5.0", runs: "npx -y @modelcontextprotocol/server-everything@2.5.0" },
    { name: "Fetch", by: MCP, about: "Fetches web content and converts it to Markdown for an LLM to read", count: "93.1K", hue: "orange", glyph: "Fe", topic: "Other", official: true, id: "server-fetch", version: "2026.12.18", runs: "uvx mcp-server-fetch==2026.12.18" },
    { name: "Git", by: MCP, about: "Read, search and manipulate Git repositories: status, diff, log, commit, branch and more", count: "93.1K", hue: "orange", glyph: GitBranchIcon, topic: "Development", official: true, id: "server-git", version: "2026.12.18", runs: "uvx mcp-server-git==2026.12.18" },
    { name: "Memory", by: MCP, about: "Persistent memory for an assistant, stored as a knowledge graph of entities and relations", count: "93.1K", hue: "violet", glyph: "Me", topic: "Other", official: true, id: "server-memory", version: "2.2.4", runs: "npx -y @modelcontextprotocol/server-memory@2.2.4" },
    { name: "Sequential Thinking", by: MCP, about: "Step-by-step problem solving through a sequence of thoughts that can be revised and branched", count: "93.1K", hue: "green", glyph: "ST", topic: "Other", official: true, id: "server-sequential-thinking", version: "2.2.2", runs: "npx -y @modelcontextprotocol/server-sequential-thinking@2.2.2" },
    { name: "Time", by: MCP, about: "Current time lookup and conversion between IANA timezones", count: "93.1K", hue: "red", glyph: "Ti", topic: "Other", official: true, id: "server-time", version: "2026.12.18", runs: "uvx mcp-server-time==2026.12.18" },
  ],
  plugins: [
    { name: "frontend-design", by: "Anthropic", source: OFFICIAL, about: "Create distinctive, production-grade frontend interfaces with high design quality. Generates creative, polished code that avoids generic AI aesthetics.", count: "1.3M", hue: "pink", glyph: PaintBoardIcon, topic: "Design" },
    { name: "superpowers", by: "obra/superpowers", source: "obra/superpowers", about: "Superpowers teaches Claude brainstorming, subagent driven development with built in code review, systematic debugging, and red/green TDD. Additionally, it teaches Claude how to author…", count: "1.2M", hue: "green", glyph: "Su", topic: "Other" },
    { name: "code-review", by: "Anthropic", source: OFFICIAL, about: "Automated code review for pull requests using multiple specialized agents with confidence-based scoring to filter false positives", count: "483.2K", hue: "teal", glyph: EyeIcon, topic: "Quality" },
    { name: "context7", by: "Upstash", source: OFFICIAL, about: "Upstash Context7 MCP server for up-to-date documentation lookup. Connects to Context7's hosted remote MCP server (https://mcp.context7.com/mcp) — no local Node.js or npx required — to…", count: "445.8K", hue: "teal", glyph: "Co", topic: "Other" },
    { name: "skill-creator", by: "Anthropic", source: OFFICIAL, about: "Create new skills, improve existing skills, and measure skill performance. Use when users want to create a skill from scratch, update or optimize an existing skill, run evals to test a…", count: "433.8K", hue: "violet", glyph: Robot01Icon, topic: "Agents" },
    { name: "code-simplifier", by: "Anthropic", source: OFFICIAL, about: "Agent that simplifies and refines code for clarity, consistency, and maintainability while preserving functionality. Focuses on recently modified code.", count: "374.2K", hue: "slate", glyph: SourceCodeIcon, topic: "Development" },
    { name: "playwright", by: OFFICIAL, source: OFFICIAL, about: "Browser automation and end-to-end testing MCP server by Microsoft. Enables Claude to interact with web pages, take screenshots, fill forms, click elements, and perform automated browser…", count: "368.9K", hue: "green", glyph: TestTube01Icon, topic: "Quality" },
    { name: "github", by: OFFICIAL, source: OFFICIAL, about: "Official GitHub MCP server for repository management. Create issues, manage pull requests, review code, search repositories, and interact with GitHub's full API directly from Claude Code.", count: "347.7K", hue: "orange", glyph: GitBranchIcon, topic: "Development" },
    { name: "vercel", by: "vercel/vercel-plugin", source: "vercel/vercel-plugin", about: "Vercel deployment platform integration. Manage deployments, check build status, access logs, configure domains, and control your frontend infrastructure directly from Claude Code.", count: "339.3K", hue: "blue", glyph: CloudIcon, topic: "Deployment" },
    { name: "claude-md-management", by: "Anthropic", source: OFFICIAL, about: "Tools to maintain and improve CLAUDE.md files - audit quality, capture session learnings, and keep project memory current.", count: "316.9K", hue: "violet", glyph: AiBrain01Icon, topic: "Agents" },
    { name: "security-guidance", by: "Anthropic", source: OFFICIAL, about: "Security review for Claude-generated code. Pattern-based warnings on edits, LLM-powered diff review on Stop, and an agentic commit reviewer that catches injection, XSS, SSRF, hardcoded…", count: "276.4K", hue: "red", glyph: Shield01Icon, topic: "Quality" },
    { name: "feature-dev", by: "Anthropic", source: OFFICIAL, about: "Comprehensive feature development workflow with specialized agents for codebase exploration, architecture design, and quality review", count: "271.5K", hue: "slate", glyph: "FD", topic: "Other" },
  ],
};

export type Facts = { version?: string; signs: Sign[]; parts?: { [what: string]: string[] | [string, string][] } };

/** What Prowess 0.7.0 found in it: from its own output, never made up. */
export const factsOf = (kind: Kind, name: string): Facts => (facts as unknown as Record<string, Facts>)[`${kind}/${name}`] ?? { signs: [] };
export const isSerious = ({ severity }: Sign) => severity === "high" || severity === "critical";

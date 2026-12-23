// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

export type Agent = { id: string; name: string; tested?: true; plugins?: true };

/** As in COMPATIBILITY.md and the README. */
export const AGENTS: Agent[] = [
  { id: "claude-code", name: "Claude Code", tested: true, plugins: true },
  { id: "codex", name: "OpenAI Codex", tested: true, plugins: true },
  { id: "github-copilot", name: "GitHub Copilot", tested: true, plugins: true },
  { id: "cursor", name: "Cursor" },
  { id: "gemini-cli", name: "Gemini CLI", tested: true, plugins: true },
  { id: "opencode", name: "OpenCode", tested: true },
  { id: "windsurf", name: "Windsurf" },
  { id: "cline", name: "Cline", tested: true },
  { id: "antigravity", name: "Antigravity" },
  { id: "kilo", name: "Kilo Code", tested: true },
  { id: "kiro", name: "Kiro" },
  { id: "amp", name: "Amp" },
  { id: "goose", name: "Goose", tested: true },
  { id: "junie", name: "JetBrains Junie" },
  { id: "droid", name: "Factory Droid", plugins: true },
  { id: "qwen-code", name: "Qwen Code", plugins: true },
  { id: "openclaw", name: "OpenClaw", tested: true },
  { id: "hermes", name: "Hermes Agent" },
  { id: "pi", name: "Pi" },
  { id: "augment", name: "Augment" },
  { id: "openhands", name: "OpenHands" },
  { id: "kimi", name: "Kimi Code" },
  { id: "grok", name: "Grok Build", tested: true, plugins: true },
  { id: "mistral-vibe", name: "Mistral Vibe" },
  { id: "qoder", name: "Qoder", tested: true, plugins: true },
  { id: "crush", name: "Crush" },
  { id: "zed", name: "Zed" },
  { id: "warp", name: "Warp" },
  { id: "trae", name: "Trae" },
  { id: "roo", name: "Roo Code" },
  { id: "codebuddy", name: "CodeBuddy" },
  { id: "minimax", name: "MiniMax Code" },
  { id: "oh-my-pi", name: "Oh My Pi" },
  { id: "mimo", name: "MiMo Code" },
  { id: "deepseek", name: "DeepSeek Harness" },
  { id: "zcode", name: "ZCode" },
  { id: "claude-desktop", name: "Claude Desktop" },
];

export const nameOf = (id: string) => AGENTS.find((agent) => agent.id === id)?.name ?? id;

/** The agents of the demos on this page, with their settings for MCP servers. */
const SETTINGS: Record<string, string> = {
  "claude-code": "~/.claude.json",
  codex: "~/.codex/config.toml",
  "github-copilot": "~/.copilot/mcp-config.json",
  cursor: "~/.cursor/mcp.json",
  "gemini-cli": "~/.gemini/settings.json",
  opencode: "~/.config/opencode/opencode.json",
  kiro: "~/.kiro/settings/mcp.json",
};
export const SHOWN = Object.keys(SETTINGS);

const OWN_FOLDER: Record<string, string> = { "claude-code": "~/.claude/skills", kiro: "~/.kiro/skills" };
const READS_CLAUDE = ["cursor", "opencode"];

/** Where Prowess writes a skill: into as few folders as these agents need. The
    same rule as in crates/prowess-agents/src/placement.rs. */
export function skillFolders(agents: string[]): string[] {
  const folders = agents.flatMap((id) => OWN_FOLDER[id] ?? []);
  const others = agents.filter((id) => !OWN_FOLDER[id]);
  const covered = agents.includes("claude-code") && others.every((id) => READS_CLAUDE.includes(id));
  return others.length > 0 && !covered ? [...folders, "~/.agents/skills"] : folders;
}

export const filesFor = (kind: "skill" | "server", name: string, agents: string[]): string[] =>
  kind === "skill" ? skillFolders(agents).map((folder) => `${folder}/${name}`) : agents.flatMap((id) => SETTINGS[id] ?? []);

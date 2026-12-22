import {
  ChatGptIcon,
  ClaudeIcon,
  CommandLineIcon,
  CopilotIcon,
  Cursor01Icon,
  GoogleGeminiIcon,
  Robot01Icon,
  SourceCodeIcon,
  WindSurfIcon,
} from "@hugeicons/core-free-icons";
import { HugeiconsIcon, type IconSvgElement } from "@hugeicons/react";

/** Decoration only: what it means is always said in words next to it. */
export function Icon({ of, size = 18 }: { of: IconSvgElement; size?: number }) {
  return <HugeiconsIcon icon={of} size={size} strokeWidth={1.7} aria-hidden="true" focusable="false" />;
}

const AGENTS: Record<string, IconSvgElement> = {
  "claude-code": ClaudeIcon,
  codex: ChatGptIcon,
  cursor: Cursor01Icon,
  "github-copilot": CopilotIcon,
  "gemini-cli": GoogleGeminiIcon,
  opencode: CommandLineIcon,
  windsurf: WindSurfIcon,
  cline: SourceCodeIcon,
};

export function AgentIcon({ id, size }: { id: string; size?: number }) {
  return <Icon of={AGENTS[id] ?? Robot01Icon} size={size} />;
}

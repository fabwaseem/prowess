// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import amp from "@lobehub/icons-static-svg/icons/amp.svg?raw";
import antigravity from "@lobehub/icons-static-svg/icons/antigravity.svg?raw";
import claude from "@lobehub/icons-static-svg/icons/claude.svg?raw";
import claudecode from "@lobehub/icons-static-svg/icons/claudecode.svg?raw";
import cline from "@lobehub/icons-static-svg/icons/cline.svg?raw";
import codebuddy from "@lobehub/icons-static-svg/icons/codebuddy.svg?raw";
import codex from "@lobehub/icons-static-svg/icons/codex.svg?raw";
import cursor from "@lobehub/icons-static-svg/icons/cursor.svg?raw";
import deepseek from "@lobehub/icons-static-svg/icons/deepseek.svg?raw";
import geminicli from "@lobehub/icons-static-svg/icons/geminicli.svg?raw";
import githubcopilot from "@lobehub/icons-static-svg/icons/githubcopilot.svg?raw";
import goose from "@lobehub/icons-static-svg/icons/goose.svg?raw";
import grok from "@lobehub/icons-static-svg/icons/grok.svg?raw";
import hermesagent from "@lobehub/icons-static-svg/icons/hermesagent.svg?raw";
import junie from "@lobehub/icons-static-svg/icons/junie.svg?raw";
import kilocode from "@lobehub/icons-static-svg/icons/kilocode.svg?raw";
import kimi from "@lobehub/icons-static-svg/icons/kimi.svg?raw";
import kiro from "@lobehub/icons-static-svg/icons/kiro.svg?raw";
import minimax from "@lobehub/icons-static-svg/icons/minimax.svg?raw";
import mistral from "@lobehub/icons-static-svg/icons/mistral.svg?raw";
import openclaw from "@lobehub/icons-static-svg/icons/openclaw.svg?raw";
import opencode from "@lobehub/icons-static-svg/icons/opencode.svg?raw";
import openhands from "@lobehub/icons-static-svg/icons/openhands.svg?raw";
import qoder from "@lobehub/icons-static-svg/icons/qoder.svg?raw";
import qwen from "@lobehub/icons-static-svg/icons/qwen.svg?raw";
import roocode from "@lobehub/icons-static-svg/icons/roocode.svg?raw";
import trae from "@lobehub/icons-static-svg/icons/trae.svg?raw";
import windsurf from "@lobehub/icons-static-svg/icons/windsurf.svg?raw";
import augment from "./augment.svg?raw";
import xiaomimimo from "@lobehub/icons-static-svg/icons/xiaomimimo.svg?raw";
import zai from "@lobehub/icons-static-svg/icons/zai.svg?raw";
import crush from "./crush.svg?raw";
import droid from "./droid.svg?raw";
import ohMyPi from "./oh-my-pi.svg?raw";
import pi from "./pi.svg?raw";
import warp from "./warp.svg?raw";
import zed from "./zed.svg?raw";

/** The logo of each agent, by its id, in the colour of the text around it. They
    belong to their owners, and stand for their products here. */
export const LOGOS: Record<string, string> = {
  amp,
  antigravity,
  "claude-code": claudecode,
  "claude-desktop": claude,
  cline,
  codebuddy,
  codex,
  cursor,
  deepseek,
  "gemini-cli": geminicli,
  "github-copilot": githubcopilot,
  goose,
  grok,
  hermes: hermesagent,
  junie,
  kilo: kilocode,
  kimi,
  kiro,
  mimo: xiaomimimo,
  minimax,
  "mistral-vibe": mistral,
  "oh-my-pi": ohMyPi,
  openclaw,
  opencode,
  openhands,
  qoder,
  "qwen-code": qwen,
  roo: roocode,
  trae,
  windsurf,
  augment,
  crush,
  droid,
  pi,
  warp,
  zcode: zai,
  zed,
};

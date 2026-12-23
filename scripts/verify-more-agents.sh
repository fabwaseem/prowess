#!/usr/bin/env bash
# Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
# SPDX-License-Identifier: AGPL-3.0-only

# Checks that Droid, Qwen, Kilo, OpenClaw, Pi, Qoder, Auggie, Grok, CodeBuddy
# and Oh My Pi see the
# skill and the MCP servers that Prowess gave them. It writes into the home
# folder, so it runs only in a throwaway container, with a Linux build of
# `prowess` beside it, like verify-servers.sh:
#
#   docker run --rm -e PROBE=1 -v "$PWD/target/release:/bin/prowess-build:ro" \
#     -v "$PWD/scripts:/scripts:ro" node:24-bookworm-slim bash /scripts/verify-more-agents.sh
#
# None of these commands needs an account or calls a model. With READY=1 the
# programs are expected on the search path instead of being installed.
set -euo pipefail
if [ "${PROBE:-}" != 1 ] || [ ! -f /.dockerenv ]; then
  echo "Run this in a container, as the first lines explain." >&2
  exit 1
fi

export PATH=/bin/prowess-build:$PATH NO_COLOR=1 STUB_KEY=right-key
if [ "${READY:-}" != 1 ]; then
  # Each on its own: they want different versions of the same libraries.
  for package in droid @qwen-code/qwen-code @kilocode/cli openclaw \
    @earendil-works/pi-coding-agent @qoder-ai/qodercli @augmentcode/auggie @xai-official/grok \
    @tencent-ai/codebuddy-code @oh-my-pi/pi-coding-agent bun; do
    folder=/opt/agents/$(basename "$package")
    mkdir -p "$folder"
    (cd "$folder" && npm init -y > /dev/null && npm install --silent --no-audit --no-fund "$package")
    PATH=$folder/node_modules/.bin:$PATH
  done
fi
mkdir -p /work/.git /tmp/repo/shared-skill
cd /work
printf -- '---\nname: shared-skill\ndescription: A skill to find\n---\nNothing.\n' > /tmp/repo/shared-skill/SKILL.md

# The smallest server there is. It notes which key it was started with.
cat > /tmp/stub.mjs <<'JS'
import { appendFileSync } from "node:fs";
import { createInterface } from "node:readline";
for await (const line of createInterface({ input: process.stdin })) {
  const { id, method, params } = JSON.parse(line);
  if (id === undefined) continue;
  const answers = {
    initialize: { protocolVersion: params?.protocolVersion, capabilities: { tools: {} }, serverInfo: { name: "stub", version: "1" } },
    "tools/list": { tools: [{ name: "hello", description: "Says hello", inputSchema: { type: "object" } }] },
  };
  if (method === "initialize") appendFileSync(process.env.STUB_LOG, `${process.env.STUB_KEY}\n`);
  console.log(JSON.stringify({ jsonrpc: "2.0", id, result: answers[method] ?? {} }));
}
JS
all=droid,kilo,openclaw,pi,qoder,augment,grok,oh-my-pi
# These two have no switch, so Prowess offers none.
more=qwen-code,codebuddy
prowess install /tmp/repo -g --yes -a "$all,$more" > /dev/null
prowess server add mine -g --yes -a "$all,$more" -e STUB_KEY -- node /tmp/stub.mjs > /dev/null
prowess server add web https://example.invalid/mcp -g --yes -a "$all,$more" > /dev/null
prowess server add off -g --yes -a "$all" -- node /tmp/stub.mjs > /dev/null
prowess server disable off -g --yes > /dev/null

failed=0
expect() { # agent, what has to be in its answer
  if grep -qE "$2" "/tmp/answer-$1"; then echo "ok   $1: $2"; else echo "FAIL $1: $2"; failed=1; fi
}
ask() { # agent, command
  local agent=$1
  shift
  STUB_LOG=/tmp/key-$agent timeout 90 "$@" < /dev/null 2>&1 | tr -d '\n' | tr -s ' ' > "/tmp/answer-$agent" || true
}
ask droid droid mcp list & ask qwen qwen mcp list & ask kilo kilo mcp list & ask pi pi mcp list & wait
ask qoder qoder mcp list & ask auggie auggie mcp list & ask grok grok mcp list --json & ask openclaw openclaw mcp list --json & wait
ask kilo-skill kilo debug skill & ask qoder-skill qoder skills list & ask grok-skill grok inspect --json &
ask openclaw-skill openclaw skills list --json & wait

# It has no command for this, but starts its servers before it asks for a model.
ask omp omp -p hi & ask codebuddy codebuddy mcp list & wait

expect droid 'mine connected.*off disabled.*web failed user http'
expect qwen 'mine: node.*Connected.*web: https://example.invalid/mcp \(http\)'
expect kilo 'mine.*connected.*off.*disabled'
expect pi 'mine: connected.*off: disabled'
expect qoder 'mine: node.*Connected.*\(http\).*off: node.*Disabled'
expect auggie '✓ mine.*✓ web http.*✗ off'
expect grok '"STUB_KEY": "right-key".*"enabled": false, "name": "off"'
expect openclaw '"mine": \{.*"transport": "streamable-http".*"enabled": false'
expect codebuddy 'mine: node.*Connected.*web: https://example.invalid/mcp \(HTTP\)'
for agent in droid qwen kilo pi qoder codebuddy omp; do
  cp "/tmp/key-$agent" "/tmp/answer-$agent-key" 2> /dev/null || : > "/tmp/answer-$agent-key"
  expect "$agent-key" '^right-key$'
done
for agent in kilo qoder grok openclaw; do expect "$agent-skill" 'shared-skill'; done
for agent in droid qwen kilo openclaw pi qoder auggie grok codebuddy omp; do
  echo "$agent $(timeout 40 "$agent" --version 2> /dev/null < /dev/null | tail -1)"
done
exit "$failed"

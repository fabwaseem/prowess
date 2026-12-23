#!/usr/bin/env bash
# Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
# SPDX-License-Identifier: AGPL-3.0-only

# Checks that the real Codex, Copilot, Gemini and Cline read the MCP servers
# that Prowess wrote. It writes into the home folder, so it runs only in a
# throwaway container, with a Linux build of `prowess` beside it:
#
#   docker run --rm -e PROBE=1 -v "$PWD/target/release:/bin/prowess-build:ro" \
#     -v "$PWD/scripts:/scripts:ro" node:24-bookworm-slim bash /scripts/verify-servers.sh
#
# None of these commands needs an account or calls a model. The folder is
# trusted only here, where there is nothing to protect.
set -euo pipefail
if [ "${PROBE:-}" != 1 ] || [ ! -f /.dockerenv ]; then
  echo "Run this in a container, as the first lines explain." >&2
  exit 1
fi

export PATH=/opt/agents/node_modules/.bin:/bin/prowess-build:$PATH
mkdir -p /opt/agents /work/.git ~/.copilot
(cd /opt/agents && npm install --silent --no-audit --no-fund \
  @google/gemini-cli @openai/codex @github/copilot cline)
cd /work

# The smallest server there is. It notes which key it was started with.
cat > /opt/stub.mjs <<'JS'
import { appendFileSync } from "node:fs";
import { createInterface } from "node:readline";
for await (const line of createInterface({ input: process.stdin })) {
  const { id, method, params } = JSON.parse(line);
  if (id === undefined) continue;
  const answers = {
    initialize: { protocolVersion: params?.protocolVersion, capabilities: { tools: {} }, serverInfo: { name: "stub", version: "1" } },
    "tools/list": { tools: [{ name: "hello", description: "Says hello", inputSchema: { type: "object" } }] },
  };
  if (method === "initialize") appendFileSync("/tmp/keys", `${process.env.STUB_KEY}\n`);
  console.log(JSON.stringify({ jsonrpc: "2.0", id, result: answers[method] ?? {} }));
}
JS
export STUB_KEY=right-key
add() { prowess server add --yes "$@" > /dev/null; }
all=codex,github-copilot,gemini-cli,cline
add mine -g -a "$all" -e STUB_KEY -- node /opt/stub.mjs
add web https://example.invalid/mcp -g -a "$all" --header 'Authorization: Bearer ${STUB_KEY}'
add off -g -a codex,cline -- node /opt/stub.mjs
prowess server disable off -g --yes > /dev/null
add team -a codex,github-copilot,gemini-cli -- node /opt/stub.mjs

printf '\n[projects."/work"]\ntrust_level = "trusted"\n' >> ~/.codex/config.toml
echo '{"trustedFolders": ["/work"]}' > ~/.copilot/config.json
export GEMINI_CLI_TRUST_WORKSPACE=true CLINE_TRUST_WORKSPACE=1

failed=0
expect() { # agent, file with its answer, what has to be in it
  if grep -qE "$3" "$2"; then echo "ok   $1: $3"; else echo "FAIL $1: $3"; failed=1; fi
}
flat() { timeout 90 "$@" 2>&1 | tr -d '\n' | tr -s ' '; }
flat codex mcp list --json > /tmp/codex || true
expect codex /tmp/codex '"name": "mine", "enabled": true.*"env_vars": \[ "STUB_KEY"'
expect codex /tmp/codex '"name": "off", "enabled": false'
expect codex /tmp/codex '"name": "team", "enabled": true'
expect codex /tmp/codex '"bearer_token_env_var": "STUB_KEY"'
flat copilot mcp list --json > /tmp/copilot || true
expect copilot /tmp/copilot '"mine": \{[^}]*"node"'
expect copilot /tmp/copilot '"web": \{.*"type": "http"'
expect copilot /tmp/copilot '"team": \{'
flat gemini mcp list > /tmp/gemini || true
expect gemini /tmp/gemini '✓ mine:'
expect gemini /tmp/gemini 'web: https://example.invalid/mcp \(http\)'
expect gemini /tmp/gemini '✓ team:'
expect gemini /tmp/keys '^right-key$'
flat cline config mcp --json > /tmp/cline || true
expect cline /tmp/cline '"mine"'
expect cline /tmp/cline '"web"'
expect cline /tmp/cline '"off"'
for agent in codex copilot gemini cline; do
  echo "$agent $("$agent" --version 2> /dev/null | head -1)"
done
if [ "$failed" = 1 ]; then head -c 3000 /tmp/copilot /tmp/cline; fi
exit "$failed"

#!/usr/bin/env bash
# Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
# SPDX-License-Identifier: AGPL-3.0-only

# Finds out which skill folders the real Codex, Copilot, Gemini and Cline read,
# and which copy they use when a project and the user have the same skill.
# It writes into the home folder, so run it in a throwaway container:
#
#   docker run --rm -i -e PROBE=1 node:24-bookworm-slim bash < scripts/probe-agents.sh
#
# `zp-x` is a project skill in `.x/skills`, `zu-x` a user skill in `~/.x/skills`.
# None of these commands needs an account or calls a model.
set -uo pipefail
if [ "${PROBE:-}" != 1 ] || [ ! -f /.dockerenv ]; then
  echo "Run this in a container, as the first lines explain." >&2
  exit 1
fi

mkdir -p /opt/agents /work/.git
cd /opt/agents
npm install --silent --no-audit --no-fund @google/gemini-cli @openai/codex @github/copilot cline
export PATH=/opt/agents/node_modules/.bin:$PATH
cd /work

make() { # folder, name, description
  mkdir -p "$1/$2"
  printf -- '---\nname: %s\ndescription: %s\n---\nNothing.\n' "$2" "$3" > "$1/$2/SKILL.md"
}
for dir in agents claude github gemini cline clinerules codex cursor copilot; do
  make "/work/.$dir/skills" "zp-$dir" project
  make "$HOME/.$dir/skills" "zu-$dir" user
  make "/work/.$dir/skills" "zsame-$dir" COPY-PROJECT
  make "$HOME/.$dir/skills" "zsame-$dir" COPY-USER
done

report() { # agent, version, file with its answer
  echo "== $1 $2"
  grep -oE 'z[pu]-[a-z]+' "$3" | sort -u | tr '\n' ' '
  echo
  tr '\n' ' ' < "$3" | grep -oE 'zsame-[a-z]+.{0,200}COPY-(PROJECT|USER)' \
    | grep -oE 'zsame-[a-z]+|COPY-(PROJECT|USER)' | sort | uniq -c
}
GEMINI_CLI_TRUST_WORKSPACE=true timeout 60 gemini skills list > /tmp/gemini 2>&1
report Gemini "$(gemini --version 2> /dev/null | tail -1)" /tmp/gemini
timeout 60 copilot skill list > /tmp/copilot 2>&1
report Copilot "$(copilot --version | head -1)" /tmp/copilot
timeout 60 codex debug prompt-input hello > /tmp/codex 2>&1
report Codex "$(codex --version)" /tmp/codex
CLINE_TRUST_WORKSPACE=1 timeout 60 cline config --json > /tmp/cline 2>&1 < /dev/null
report Cline "$(cline --version)" /tmp/cline

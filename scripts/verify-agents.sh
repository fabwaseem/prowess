#!/usr/bin/env bash
# Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
# SPDX-License-Identifier: AGPL-3.0-only

# Installs a skill into a temporary project and checks that the real Claude
# Code and OpenCode list it. Agents that are not installed are skipped, and
# nothing in your home folder is changed. Neither check calls a model.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cargo build --quiet --manifest-path "$root/Cargo.toml" -p prowess-cli
bin=$root/target/debug/prowess
work=$(mktemp -d)
server=
cleanup() {
  if [ -n "$server" ]; then kill "$server" 2>/dev/null || true; wait "$server" 2>/dev/null || true; fi
  cd /
  # Windows keeps the folder busy for a moment after the server has stopped.
  for _ in 1 2 3 4 5; do rm -rf "$work" 2> /dev/null && return; sleep 1; done
  echo "could not delete $work" >&2
}
trap cleanup EXIT

name=prowess-check
mkdir -p "$work/project" "$work/source/$name"
printf -- '---\nname: %s\ndescription: Confirms that an agent can see this skill. Never use it.\n---\nNothing to do.\n' \
  "$name" > "$work/source/$name/SKILL.md"
cd "$work/project"
git init --quiet .
export PROWESS_HOME=$work/state
"$bin" install ../source --agent claude,opencode --yes

failed=0
result() { # agent, version, file to search
  if grep -q "$name" "$3"; then echo "ok      $1 $2"; else echo "FAILED  $1 $2"; failed=1; fi
}

if command -v claude > /dev/null; then
  # Git Bash would turn /context into a path.
  MSYS_NO_PATHCONV=1 claude -p "/context" < /dev/null > "$work/claude.txt" 2>&1 || true
  # In CI there is no other way to see why.
  grep -q "$name" "$work/claude.txt" || head -c 1500 "$work/claude.txt"
  result "Claude Code" "$(claude --version)" "$work/claude.txt"
else
  echo "skipped Claude Code: not installed"
fi

if command -v opencode > /dev/null; then
  # A private server with a throwaway password. The first answer is empty
  # because skills load in the background.
  OPENCODE_PASSWORD=$(od -An -N16 -tx1 /dev/urandom | tr -d ' \n')
  export OPENCODE_PASSWORD
  port=$((20000 + RANDOM % 20000))
  opencode serve --hostname 127.0.0.1 --port "$port" > /dev/null 2>&1 &
  server=$!
  for _ in 1 2 3 4 5 6 7 8; do
    sleep 2
    MSYS_NO_PATHCONV=1 opencode api --server "http://127.0.0.1:$port" GET /api/skill > "$work/opencode.txt" 2>&1 || true
    if grep -q "$name" "$work/opencode.txt"; then break; fi
  done
  result "OpenCode" "$(opencode --version)" "$work/opencode.txt"
else
  echo "skipped OpenCode: not installed"
fi
exit "$failed"

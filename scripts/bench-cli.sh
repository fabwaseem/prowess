#!/usr/bin/env bash
# Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
# SPDX-License-Identifier: AGPL-3.0-only

# Times whole commands, process start included. Prints the median of 21 runs.
# The engine benchmarks (`cargo bench`) measure the same work without it.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cargo build --quiet --release --manifest-path "$root/Cargo.toml" -p prowess-cli
bin=$root/target/release/prowess
work=$(mktemp -d)
trap 'cd / && rm -rf "$work"' EXIT
export PROWESS_HOME=$work/state

mkdir -p "$work/project/.git"
cd "$work/project"
mkdir -p "$work"/source/skill-{1..1000}
for i in {1..1000}; do
  printf -- '---\nname: skill-%s\ndescription: Handles topic %s. Use for topic %s.\n---\nRead, then act.\n' \
    "$i" "$i" "$i" > "$work/source/skill-$i/SKILL.md"
done

# Bash's own clock: starting `date` would cost more than what is measured.
elapsed() { # command; sets $ms
  local start=${EPOCHREALTIME/[.,]/}
  "$@" > /dev/null
  ms=$(((${EPOCHREALTIME/[.,]/} - start) / 1000))
}
elapsed "$bin" install ../source --all --agent claude --yes --quiet
echo "install 1,000 skills, once: $ms ms"

median() { # label, command
  local label=$1 times=()
  shift
  for _ in {1..21}; do
    elapsed "$@"
    times+=("$ms")
  done
  echo "$label: $(printf '%s\n' "${times[@]}" | sort -n | sed -n 11p) ms"
}
median "starting any program (/usr/bin/true)" "$(type -P true)"
median "--version" "$bin" --version
median "list, 1,000 skills" "$bin" list
median "status, 1,000 skills" "$bin" status
median "info" "$bin" info skill-500
median "validate" "$bin" validate .claude/skills/skill-500

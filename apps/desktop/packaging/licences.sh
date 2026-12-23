#!/usr/bin/env bash
# Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
# SPDX-License-Identifier: AGPL-3.0-only

# Writes THIRD-PARTY.txt: the licences of everything inside the desktop app.
# Needs cargo-about. Fails on a licence that nobody has looked at yet.
set -euo pipefail
cd "$(dirname "$0")/.."

web=$(mktemp -d)
trap 'rm -rf "$web"' EXIT
npx vite build --mode licences --outDir "$web/dist" --logLevel warn
list="$web/dist/licences.md"

# Each package is a line such as `## react - 19.3.1 (MIT)`.
allowed='\((MIT|ISC|BSD-3-Clause|OFL-1\.1|Apache-2\.0 OR MIT)\)$'
grep -q '^## react - ' "$list"
if grep -E '^## .+ - [0-9]' "$list" | grep -vE "$allowed"; then
  echo "error: these licences have to be checked first" >&2
  exit 1
fi

cargo about generate --locked --fail -c packaging/about.toml -m src-tauri/Cargo.toml -o "$web/rust.txt" ../../about.hbs
# The command line comes with the app, and it has a few libraries of its own.
cargo about generate --locked --fail -c packaging/about.toml -m ../../crates/prowess-cli/Cargo.toml -o "$web/command.txt" ../../about.hbs
{
  cat "$web/rust.txt"
  echo "================================================================================"
  echo "The command line"
  echo
  cat "$web/command.txt"
  echo "================================================================================"
  echo "Fonts, icons and web libraries"
  echo
  tail -n +5 "$list"
  echo
  # The package of the logos does not bring its own.
  echo "## @lobehub/icons-static-svg"
  echo
  cat src/logos/LICENSE.txt
} > THIRD-PARTY.txt

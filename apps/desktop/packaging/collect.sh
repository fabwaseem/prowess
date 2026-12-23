#!/usr/bin/env bash
# Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
# SPDX-License-Identifier: AGPL-3.0-only

# Moves finished packages and their signatures into one folder, each with its
# version and kind of computer in the name.
set -euo pipefail
from=$1 to=$2
mkdir -p "$to"
shopt -s nullglob
mv "$from"/nsis/*-setup.exe* "$from"/deb/*.deb* "$from"/rpm/*.rpm* "$from"/dmg/*.dmg "$to"/ 2>/dev/null || true
for file in "$from"/macos/*.app.tar.gz*; do
  image=("$to"/*.dmg)
  name=$(basename "${image[0]}" .dmg)
  mv "$file" "$to/$name.app.tar.gz${file##*.app.tar.gz}"
done
signed=("$to"/*.sig)
test "${#signed[@]}" -gt 0 || { echo "error: nothing was signed" >&2; exit 1; }
ls -l "$to"

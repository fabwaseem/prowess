#!/usr/bin/env bash
# Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
# SPDX-License-Identifier: AGPL-3.0-only

# Installs from a .dmg on a clean computer and starts it. For CI only.
set -euo pipefail
package=$1 shots=$2
mkdir -p "$shots" "$HOME/.vscode/extensions/anthropic.claude-code-2.1.0"

disk=$(mktemp -d)
hdiutil attach -nobrowse -quiet -mountpoint "$disk" "$package"
cp -R "$disk/Prowess.app" /Applications/
hdiutil detach -quiet "$disk"
app=/Applications/Prowess.app
# Apple silicon refuses programs whose signature is broken.
codesign --verify --deep --strict "$app"
test -s "$app/Contents/Resources/THIRD-PARTY.txt"
"$app/Contents/MacOS/prowess" --version
open "$app"
sleep 20
pgrep -f "$app" >/dev/null
screencapture -x "$shots/macos.png"
echo "It starts."
pkill -f "$app"
rm -rf "$app"

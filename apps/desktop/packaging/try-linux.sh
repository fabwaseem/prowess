#!/usr/bin/env bash
# Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
# SPDX-License-Identifier: AGPL-3.0-only

# Installs a .deb on a clean computer, starts it on a virtual screen, and
# removes it again. For CI only.
set -euo pipefail
package=$(realpath "$1") shots=$(mkdir -p "$2" && realpath "$2")

sudo apt-get install -y "$package" xvfb xdotool imagemagick dbus-x11 >/dev/null
test -s "$(dpkg -L prowess | grep THIRD-PARTY.txt)"
prowess --version
mkdir -p "$HOME/.vscode/extensions/anthropic.claude-code-2.1.0"

export shots
xvfb-run -a -s "-screen 0 1280x860x24" dbus-run-session bash -euo pipefail -c '
  prowess-desktop & app=$!
  # xdotool fails if some other window closes while it looks, so one good
  # answer is enough.
  seen=
  for _ in $(seq 60); do xdotool search --onlyvisible --name "^Prowess$" >/dev/null 2>&1 && seen=1 && break; sleep 1; done
  test -n "$seen"
  sleep 12
  kill -0 "$app"
  import -window root "$shots/linux.png"
  kill "$app"'
colours=$(identify -format %k "$shots/linux.png")
echo "The picture has $colours colours."
# An empty window has only a few.
test "$colours" -gt 200
echo "It starts."
sudo apt-get remove -y prowess >/dev/null
! command -v prowess-desktop
! command -v prowess
echo "It can be removed."

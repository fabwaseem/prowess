#!/usr/bin/env bash
# Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
# SPDX-License-Identifier: AGPL-3.0-only

# Installs a .rpm in a container with a clean Fedora, starts it on a virtual
# screen, and removes it again. For CI only.
set -euo pipefail
package=$(realpath "$1") shots=$(mkdir -p "$2" && realpath "$2")

docker run --rm -v "$package:/prowess.rpm:ro" -v "$shots:/shots" fedora:43 bash -euo pipefail -c '
  dnf install -y -q /prowess.rpm xorg-x11-server-Xvfb xdotool ImageMagick dbus-daemon >/dev/null
  test -s "$(rpm -ql prowess | grep THIRD-PARTY.txt)"
  prowess --version
  mkdir -p "$HOME/.vscode/extensions/anthropic.claude-code-2.1.0"
  Xvfb :9 -screen 0 1280x860x24 & export DISPLAY=:9
  sleep 2
  dbus-run-session bash -euo pipefail -c "
    prowess-desktop & app=\$!
    seen=
    for _ in \$(seq 60); do xdotool search --onlyvisible --name ^Prowess\$ >/dev/null 2>&1 && seen=1 && break; sleep 1; done
    test -n \"\$seen\"
    sleep 12
    kill -0 \$app
    import -window root /shots/fedora.png
    kill \$app"
  colours=$(identify -format %k /shots/fedora.png)
  echo "The picture has $colours colours."
  test "$colours" -gt 200
  echo "It starts."
  dnf remove -y -q prowess >/dev/null
  ! command -v prowess-desktop
  ! command -v prowess
  echo "It can be removed."'

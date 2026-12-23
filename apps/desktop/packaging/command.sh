#!/usr/bin/env bash
# Builds the command line, which comes with the app, and puts it where Tauri
# looks for it.
set -euo pipefail
cd "$(dirname "$0")/../../.."
target=$(rustc --print host-tuple)
end=; case "$target" in *windows*) end=.exe ;; esac
cargo build --release --locked -p prowess-cli
mkdir -p apps/desktop/src-tauri/binaries
cp "target/release/prowess$end" "apps/desktop/src-tauri/binaries/prowess-$target$end"

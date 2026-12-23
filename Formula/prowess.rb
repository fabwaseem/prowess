# Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
# SPDX-License-Identifier: AGPL-3.0-only

# Written by scripts/lists/lists.mjs for each release.
class Prowess < Formula
  desc "Skills, MCP servers and plugins for all your AI agents"
  homepage "https://prowess.fabwaseem.com"
  license "AGPL-3.0-only"

  on_macos do
    depends_on arch: :arm64
    on_arm do
      url "https://github.com/fabwaseem/prowess/releases/download/v0.7.0/prowess-v0.7.0-aarch64-apple-darwin.tar.gz"
      sha256 "4d11a838d12826eb983ba07474f5fbca09e7fe78017f51b409ec046da26c366c"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/fabwaseem/prowess/releases/download/v0.7.0/prowess-v0.7.0-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "a105fb8d8bdda88097758a303fb0f253f0b663ae9641a86df6baebce50f22408"
    end
    on_intel do
      url "https://github.com/fabwaseem/prowess/releases/download/v0.7.0/prowess-v0.7.0-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "e9aa7fdc2fba23c2f1ff8fd567f412ecae828dd48c5f90f15e983a2d78135a88"
    end
  end

  def install
    bin.install "prowess"
    doc.install "README.md", "THIRD-PARTY.txt"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/prowess --version")
  end
end

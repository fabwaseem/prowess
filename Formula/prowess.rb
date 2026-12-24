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
      url "https://github.com/fabwaseem/prowess/releases/download/v0.10.0/prowess-v0.10.0-aarch64-apple-darwin.tar.gz"
      sha256 "7961a235fc304aa5edfe21d35cc57ff634d58467f4e0c02b579304c40e81a63b"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/fabwaseem/prowess/releases/download/v0.10.0/prowess-v0.10.0-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "1dea0d72f9a67ccf2d2a520f2d8039091890d3c16ee55dc84d83b288c3bfc95a"
    end
    on_intel do
      url "https://github.com/fabwaseem/prowess/releases/download/v0.10.0/prowess-v0.10.0-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "7c6902785818416f6fcc0998c72b90e8bc3f08cfb6924d4e393bcbc65006fac4"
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

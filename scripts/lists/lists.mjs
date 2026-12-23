// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

// Writes what Homebrew and Scoop read to install the command line. Both take
// this repository as their source: Homebrew reads Formula/, Scoop bucket/.
//
//   node scripts/lists/lists.mjs <version> <SHA256SUMS of that release>
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const HOME = "https://prowess.fabwaseem.com";
const REPOSITORY = "https://github.com/fabwaseem/prowess";
const ABOUT = "Skills, MCP servers and plugins for all your AI agents";

/** The file for a kind of computer, or nothing if the release has none. */
function finder(version, sums) {
  const known = new Map(sums.split("\n").flatMap((line) => {
    const [, sum, name] = /^([0-9a-f]{64}) [ *](\S+)\s*$/.exec(line) ?? [];
    return sum ? [[name, sum]] : [];
  }));
  return (target, end) => {
    const folder = `prowess-v${version}-${target}`;
    const sum = known.get(`${folder}.${end}`);
    return sum && { url: `${REPOSITORY}/releases/download/v${version}/${folder}.${end}`, sum, folder };
  };
}

export function lists(version, sums) {
  // It ends up in addresses and in Ruby.
  if (!/^\d+\.\d+\.\d+$/.test(version)) throw new Error(`${version} is not a version`);
  const find = finder(version, sums);
  const need = (target, end) => {
    const file = find(target, end);
    if (!file) throw new Error(`${version} has no file for ${target}`);
    return file;
  };
  const scoop = (file) => ({ url: file.url, hash: file.sum, extract_dir: file.folder });
  const arm = find("aarch64-pc-windows-msvc", "zip");
  const bucket = {
    version,
    description: ABOUT,
    homepage: HOME,
    license: "AGPL-3.0-only",
    architecture: { "64bit": scoop(need("x86_64-pc-windows-msvc", "zip")), ...(arm && { arm64: scoop(arm) }) },
    bin: "prowess.exe",
  };
  const place = (file, by) => `${by}url "${file.url}"\n${by}sha256 "${file.sum}"`;
  const formula = `# Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
# SPDX-License-Identifier: AGPL-3.0-only

# Written by scripts/lists/lists.mjs for each release.
class Prowess < Formula
  desc "${ABOUT}"
  homepage "${HOME}"
  license "AGPL-3.0-only"

  on_macos do
    depends_on arch: :arm64
    on_arm do
${place(need("aarch64-apple-darwin", "tar.gz"), "      ")}
    end
  end

  on_linux do
    on_arm do
${place(need("aarch64-unknown-linux-gnu", "tar.gz"), "      ")}
    end
    on_intel do
${place(need("x86_64-unknown-linux-gnu", "tar.gz"), "      ")}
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
`;
  return { "bucket/prowess.json": `${JSON.stringify(bucket, null, 4)}\n`, "Formula/prowess.rb": formula };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [version, sums] = process.argv.slice(2);
  for (const [path, text] of Object.entries(lists(version, readFileSync(sums, "utf8")))) {
    const file = new URL(`../../${path}`, import.meta.url);
    mkdirSync(new URL(".", file), { recursive: true });
    writeFileSync(file, text);
  }
}

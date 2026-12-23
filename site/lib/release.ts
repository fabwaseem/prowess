// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

/** The newest release, read from the file that the app's own updater reads.
    GitHub's API would allow 60 questions an hour for everyone on a server. */
export const REPOSITORY = "https://github.com/fabwaseem/prowess";
export const LATEST_PAGE = `${REPOSITORY}/releases/latest`;
const UPDATES = `${LATEST_PAGE}/download/latest.json`;
const CHANGES = "https://raw.githubusercontent.com/fabwaseem/prowess/main/CHANGELOG.md";

export const SYSTEMS = ["windows", "macos", "linux", "linux-arm", "windows-arm", "fedora", "fedora-arm"] as const;
export type System = (typeof SYSTEMS)[number];
export const isSystem = (text: string): text is System => (SYSTEMS as readonly string[]).includes(text);

export type Release = {
  version: string;
  date?: string;
  /** Older releases have fewer. */
  files: Partial<Record<System, string>>;
};

/** What a release may lack, and what `latest.json` calls it. */
const ADDED: [System, platform: string, (version: string) => string][] = [
  ["windows-arm", "windows-aarch64", (version) => `Prowess_${version}_arm64-setup.exe`],
  ["fedora", "linux-x86_64-rpm", (version) => `Prowess-${version}-1.x86_64.rpm`],
  ["fedora-arm", "linux-aarch64-rpm", (version) => `Prowess-${version}-1.aarch64.rpm`],
];

/** Nothing but a plain version gets into an address. */
export function releaseFrom(answer: unknown): Release {
  const { version, pub_date, platforms } = (answer ?? {}) as { version?: unknown; pub_date?: unknown; platforms?: object };
  if (typeof version !== "string" || !/^\d+\.\d+\.\d+$/.test(version)) {
    throw new Error("latest.json has no usable version");
  }
  const folder = `${REPOSITORY}/releases/download/v${version}`;
  const file = (end: string) => `${folder}/Prowess_${version}_${end}`;
  const added = ADDED.filter(([, platform]) => Object.hasOwn(platforms ?? {}, platform));
  return {
    version,
    date: typeof pub_date === "string" && !Number.isNaN(Date.parse(pub_date)) ? pub_date : undefined,
    files: {
      windows: file("x64-setup.exe"),
      macos: file("aarch64.dmg"),
      linux: file("amd64.deb"),
      "linux-arm": file("arm64.deb"),
      ...Object.fromEntries(added.map(([system, , name]) => [system, `${folder}/${name(version)}`])),
    },
  };
}

/** Asks again after a minute, so that a new release is offered at once. */
export async function latestRelease(): Promise<Release | undefined> {
  try {
    const answer = await fetch(UPDATES, { next: { revalidate: 60 }, signal: AbortSignal.timeout(8000) });
    if (!answer.ok) throw new Error(`latest.json: ${answer.status}`);
    return releaseFrom(await answer.json());
  } catch (error) {
    console.error("The newest release is unknown; linking to GitHub instead.", error);
    return undefined;
  }
}

export async function fileSizes(release: Release): Promise<Partial<Record<System, number>>> {
  const sizes = await Promise.all(
    SYSTEMS.map(async (system) => {
      const file = release.files[system];
      if (!file) return undefined;
      try {
        const answer = await fetch(file, { method: "HEAD", signal: AbortSignal.timeout(8000) });
        const size = Number(answer.headers.get("content-length"));
        return answer.ok && size > 0 ? ([system, size] as const) : undefined;
      } catch (error) {
        console.error(`The size of the ${system} file is unknown.`, error);
        return undefined;
      }
    }),
  );
  return Object.fromEntries(sizes.filter((entry) => entry !== undefined));
}

export type Changes = { title: string; items: string[] }[];

/** The part of the changelog about one version, as plain text. */
export function changesIn(changelog: string, version: string): Changes {
  const start = changelog.indexOf(`## [${version}]`);
  if (start < 0) return [];
  const end = changelog.indexOf("\n## [", start + 4);
  return changelog
    .slice(start, end < 0 ? undefined : end)
    .split("\n### ")
    .slice(1)
    .map((part) => {
      const [title = "", ...lines] = part.split("\n");
      const items = lines
        .filter((line) => line.startsWith("- "))
        .map((line) =>
          line
            .slice(2)
            .replace(/\[([^\]]+)\]\([^)]+\)/g, "$1")
            .replace(/\*\*|`/g, ""),
        );
      return { title: title.trim(), items };
    })
    .filter(({ items }) => items.length > 0);
}

export async function changesOf(version: string): Promise<Changes> {
  try {
    const answer = await fetch(CHANGES, { next: { revalidate: 300 }, signal: AbortSignal.timeout(8000) });
    if (!answer.ok) throw new Error(`CHANGELOG.md: ${answer.status}`);
    return changesIn(await answer.text(), version);
  } catch (error) {
    console.error("The changelog could not be read.", error);
    return [];
  }
}

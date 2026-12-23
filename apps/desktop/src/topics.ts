// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import {
  AiBrain01Icon,
  ApiIcon,
  Bug01Icon,
  Calendar03Icon,
  Chart01Icon,
  CheckListIcon,
  CloudIcon,
  ComputerTerminal01Icon,
  DashboardSpeed01Icon,
  DashboardSquare01Icon,
  DatabaseIcon,
  EyeIcon,
  File01Icon,
  GitBranchIcon,
  GlobalIcon,
  Idea01Icon,
  Image01Icon,
  Layers01Icon,
  Mail01Icon,
  Megaphone01Icon,
  Message01Icon,
  MusicNote01Icon,
  PaintBoardIcon,
  Pdf01Icon,
  Presentation01Icon,
  QuillWrite01Icon,
  Robot01Icon,
  Rocket01Icon,
  Search01Icon,
  Shield01Icon,
  SmartPhone01Icon,
  SourceCodeIcon,
  Table01Icon,
  TestTube01Icon,
  TranslateIcon,
  Video01Icon,
  Wrench01Icon,
} from "@hugeicons/core-free-icons";
import type { IconSvgElement } from "@hugeicons/react";
import table from "./topics.json";

export const HUES = ["blue", "teal", "green", "orange", "red", "pink", "violet", "slate"] as const;
type Hue = (typeof HUES)[number];

const ICONS: Record<string, IconSvgElement> = {
  AiBrain01Icon,
  ApiIcon,
  Bug01Icon,
  Calendar03Icon,
  Chart01Icon,
  CheckListIcon,
  CloudIcon,
  ComputerTerminal01Icon,
  DashboardSpeed01Icon,
  DatabaseIcon,
  EyeIcon,
  File01Icon,
  GitBranchIcon,
  GlobalIcon,
  Idea01Icon,
  Image01Icon,
  Layers01Icon,
  Mail01Icon,
  Megaphone01Icon,
  Message01Icon,
  MusicNote01Icon,
  PaintBoardIcon,
  Pdf01Icon,
  Presentation01Icon,
  QuillWrite01Icon,
  Robot01Icon,
  Rocket01Icon,
  Search01Icon,
  Shield01Icon,
  SmartPhone01Icon,
  SourceCodeIcon,
  Table01Icon,
  TestTube01Icon,
  TranslateIcon,
  Video01Icon,
  Wrench01Icon,
};

/** In the order they are shown. The other half of the app sorts skills into them, by the same table. */
export const GROUPS: Record<string, { icon: IconSvgElement; hue: Hue }> = {
  Design: { icon: PaintBoardIcon, hue: "pink" },
  "Web and mobile": { icon: GlobalIcon, hue: "blue" },
  Development: { icon: SourceCodeIcon, hue: "slate" },
  Quality: { icon: TestTube01Icon, hue: "green" },
  Data: { icon: DatabaseIcon, hue: "blue" },
  Deployment: { icon: CloudIcon, hue: "teal" },
  Agents: { icon: Robot01Icon, hue: "violet" },
  Planning: { icon: CheckListIcon, hue: "orange" },
  Research: { icon: Search01Icon, hue: "teal" },
  Documents: { icon: File01Icon, hue: "red" },
  Writing: { icon: QuillWrite01Icon, hue: "slate" },
  Marketing: { icon: Megaphone01Icon, hue: "red" },
  Media: { icon: Video01Icon, hue: "pink" },
  Other: { icon: DashboardSquare01Icon, hue: "slate" },
};

/** What a skill is about, read from the words in its name. The first that fits wins. */
const BY_WORD = new Map(
  table.flatMap(({ words, icon, hue }, rank) => words.split(" ").map((word) => [word, { icon: ICONS[icon]!, hue: hue as Hue, rank }])),
);

/** Undefined when the name gives nothing away. */
export function topicOf(name: string) {
  return name
    .toLowerCase()
    .split(/[^a-z0-9]+/)
    .flatMap((word) => BY_WORD.get(word) ?? [])
    .sort((a, b) => a.rank - b.rank)[0];
}

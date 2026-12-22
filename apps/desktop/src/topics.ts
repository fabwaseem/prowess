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

export const HUES = ["blue", "teal", "green", "orange", "red", "pink", "violet", "slate"] as const;
type Hue = (typeof HUES)[number];

export const GROUPS = [
  "Design",
  "Web and mobile",
  "Development",
  "Quality",
  "Data",
  "Cloud and releases",
  "Agents",
  "Planning",
  "Research",
  "Documents",
  "Writing",
  "Marketing",
  "Media",
  "Other",
] as const;
export type Group = (typeof GROUPS)[number];

/** What a skill is about, read from the words in its name. The first that fits wins. */
const TOPICS: [words: string, icon: IconSvgElement, hue: Hue, group: Group][] = [
  ["pdf", Pdf01Icon, "red", "Documents"],
  ["xlsx excel spreadsheet csv sheet table", Table01Icon, "green", "Documents"],
  ["pptx slide deck presentation", Presentation01Icon, "orange", "Documents"],
  ["security hardening auth secret vulnerability audit threat", Shield01Icon, "red", "Quality"],
  ["test testing tdd qa e2e playwright", TestTube01Icon, "green", "Quality"],
  ["debug debugging bug error triage", Bug01Icon, "red", "Quality"],
  ["performance speed optimize optimization cache", DashboardSpeed01Icon, "orange", "Quality"],
  ["ci cd deploy deployment ship shipping launch release", Rocket01Icon, "violet", "Cloud and releases"],
  ["git github gitlab commit branch pr merge", GitBranchIcon, "orange", "Development"],
  ["api mcp graphql rest interface sdk", ApiIcon, "teal", "Development"],
  ["database sql postgres supabase redis migration", DatabaseIcon, "blue", "Data"],
  ["video film youtube animation motion remotion", Video01Icon, "pink", "Media"],
  ["image photo picture canvas gif screenshot", Image01Icon, "pink", "Media"],
  ["audio music voice speech sound podcast", MusicNote01Icon, "pink", "Media"],
  ["design ui ux frontend css tailwind brand theme style figma logo", PaintBoardIcon, "pink", "Design"],
  ["mobile ios android swift swiftui flutter native expo", SmartPhone01Icon, "blue", "Web and mobile"],
  ["browser web website webapp chrome scrape scraper crawler", GlobalIcon, "blue", "Web and mobile"],
  ["cli terminal shell bash powershell", ComputerTerminal01Icon, "slate", "Development"],
  ["cloud aws azure vercel docker kubernetes terraform", CloudIcon, "blue", "Cloud and releases"],
  ["observability monitoring analytics data chart metrics report", Chart01Icon, "teal", "Data"],
  ["review simplify simplification quality refactor", EyeIcon, "teal", "Quality"],
  ["plan planning task tasks breakdown todo roadmap spec incremental", CheckListIcon, "blue", "Planning"],
  ["idea brainstorm brainstorming refine interview", Idea01Icon, "orange", "Planning"],
  ["search research seo find reach explore", Search01Icon, "teal", "Research"],
  ["translate i18n localization language", TranslateIcon, "teal", "Writing"],
  ["mail email newsletter inbox", Mail01Icon, "blue", "Marketing"],
  ["marketing campaign social ads growth sales", Megaphone01Icon, "red", "Marketing"],
  ["chat slack message comms discord", Message01Icon, "violet", "Marketing"],
  ["calendar meeting schedule", Calendar03Icon, "red", "Planning"],
  ["write writing writer blog copy content article", QuillWrite01Icon, "slate", "Writing"],
  ["doc docs docx documentation adr adrs readme markdown", File01Icon, "blue", "Writing"],
  ["agent agents subagent orchestration skill skills", Robot01Icon, "violet", "Agents"],
  ["ai llm claude openai prompt context model", AiBrain01Icon, "violet", "Agents"],
  ["architecture system structure pattern patterns composition", Layers01Icon, "slate", "Development"],
  ["fix tool tools setup config build builder creator", Wrench01Icon, "slate", "Development"],
  ["code coding react next vue rust python typescript java go development engineering", SourceCodeIcon, "slate", "Development"],
];

const BY_WORD = new Map(TOPICS.flatMap(([words, icon, hue, group], rank) => words.split(" ").map((word) => [word, { icon, hue, group, rank }])));

/** Undefined when the name gives nothing away. */
export function topicOf(name: string) {
  return wordsOf(name)
    .flatMap((word) => BY_WORD.get(word) ?? [])
    .sort((a, b) => a.rank - b.rank)[0];
}

const wordsOf = (text: string) => text.toLowerCase().split(/[^a-z0-9]+/);

/** By its name, or else by the first telling word of its description. */
export function groupOf({ name, description }: { name: string; description: string }): Group {
  const word = wordsOf(description).find((one) => BY_WORD.has(one));
  return topicOf(name)?.group ?? (word ? BY_WORD.get(word)!.group : "Other");
}

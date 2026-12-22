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

/** What a skill is about, read from the words in its name. The first that fits wins. */
const TOPICS: [words: string, icon: IconSvgElement, hue: Hue][] = [
  ["pdf", Pdf01Icon, "red"],
  ["xlsx excel spreadsheet csv sheet table", Table01Icon, "green"],
  ["pptx slide deck presentation", Presentation01Icon, "orange"],
  ["security hardening auth secret vulnerability audit threat", Shield01Icon, "red"],
  ["test testing tdd qa e2e playwright", TestTube01Icon, "green"],
  ["debug debugging bug error triage", Bug01Icon, "red"],
  ["performance speed optimize optimization cache", DashboardSpeed01Icon, "orange"],
  ["ci cd deploy deployment ship shipping launch release", Rocket01Icon, "violet"],
  ["git github gitlab commit branch pr merge", GitBranchIcon, "orange"],
  ["api mcp graphql rest interface sdk", ApiIcon, "teal"],
  ["database sql postgres supabase redis migration", DatabaseIcon, "blue"],
  ["video film youtube animation motion remotion", Video01Icon, "pink"],
  ["image photo picture canvas gif screenshot", Image01Icon, "pink"],
  ["audio music voice speech sound podcast", MusicNote01Icon, "pink"],
  ["design ui ux frontend css tailwind brand theme style figma logo", PaintBoardIcon, "pink"],
  ["mobile ios android swift swiftui flutter native expo", SmartPhone01Icon, "blue"],
  ["browser web website webapp chrome scrape scraper crawler", GlobalIcon, "blue"],
  ["cli terminal shell bash powershell", ComputerTerminal01Icon, "slate"],
  ["cloud aws azure vercel docker kubernetes terraform", CloudIcon, "blue"],
  ["observability monitoring analytics data chart metrics report", Chart01Icon, "teal"],
  ["review simplify simplification quality refactor", EyeIcon, "teal"],
  ["plan planning task tasks breakdown todo roadmap spec incremental", CheckListIcon, "blue"],
  ["idea brainstorm brainstorming refine interview", Idea01Icon, "orange"],
  ["search research seo find reach explore", Search01Icon, "teal"],
  ["translate i18n localization language", TranslateIcon, "teal"],
  ["mail email newsletter inbox", Mail01Icon, "blue"],
  ["marketing campaign social ads growth sales", Megaphone01Icon, "red"],
  ["chat slack message comms discord", Message01Icon, "violet"],
  ["calendar meeting schedule", Calendar03Icon, "red"],
  ["write writing writer blog copy content article", QuillWrite01Icon, "slate"],
  ["doc docs docx documentation adr adrs readme markdown", File01Icon, "blue"],
  ["agent agents subagent orchestration skill skills", Robot01Icon, "violet"],
  ["ai llm claude openai prompt context model", AiBrain01Icon, "violet"],
  ["architecture system structure pattern patterns composition", Layers01Icon, "slate"],
  ["fix tool tools setup config build builder creator", Wrench01Icon, "slate"],
  ["code coding react next vue rust python typescript java go development engineering", SourceCodeIcon, "slate"],
];

const BY_WORD = new Map(TOPICS.flatMap(([words, icon, hue], rank) => words.split(" ").map((word) => [word, { icon, hue, rank }])));

/** Undefined when the name gives nothing away. */
export function topicOf(name: string) {
  return name
    .toLowerCase()
    .split(/[^a-z0-9]+/)
    .flatMap((word) => BY_WORD.get(word) ?? [])
    .sort((a, b) => a.rank - b.rank)[0];
}

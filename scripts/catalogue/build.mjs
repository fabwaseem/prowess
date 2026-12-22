// Makes catalogue.json, the list of popular skills that the app shows.
//
//   node scripts/catalogue/build.mjs path/to/prowess catalogue.json
//
// How often a skill was installed is taken from the start page of skills.sh,
// read once per run. Its robots.txt allows that page and its terms welcome
// caching. Everything else comes from the repositories themselves: names,
// descriptions, folders, and what `prowess audit` finds. No code from them runs.
import { execFile } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { promisify } from "node:util";

const PAGE = "https://www.skills.sh/";
/** Fewer than this means the page has changed, not the world. */
const LEAST = 300;
const AT_ONCE = 6;
const LONGEST_DESCRIPTION = 400;
const LEVELS = ["info", "low", "medium", "high", "critical"];
const run = promisify(execFile);

/** The ranking that the page brings along for its own scripts. */
export function ranking(html) {
  const parts = [...html.matchAll(/self\.__next_f\.push\(\[1,("(?:[^"\\]|\\.)*")\]\)/g)];
  const text = parts.map(([, part]) => JSON.parse(part)).join("");
  const key = '"initialSkills":[';
  const start = text.indexOf(key);
  if (start < 0) throw new Error("the page has no ranking any more");
  const from = start + key.length - 1;
  const rows = JSON.parse(text.slice(from, end(text, from)));
  const good = rows.filter(
    ({ source, name, installs }) =>
      /^\w[\w.-]*\/\w[\w.-]*$/.test(source) && typeof name === "string" && Number.isSafeInteger(installs) && installs >= 0,
  );
  return good.map(({ source, name, installs, isOfficial }) => ({ source, name, installs, official: isOfficial === true }));
}

/** Where the list that starts at `from` ends. */
function end(text, from) {
  let depth = 0;
  let quoted = false;
  for (let at = from; at < text.length; at++) {
    const c = text[at];
    if (quoted) {
      if (c === "\\") at++;
      else if (c === '"') quoted = false;
    } else if (c === '"') quoted = true;
    else if (c === "[" || c === "{") depth++;
    else if ((c === "]" || c === "}") && --depth === 0) return at + 1;
  }
  throw new Error("the ranking on the page is cut off");
}

/** Puts together what the page and the repositories say. */
export function join(rows, repositories) {
  const skills = [];
  for (const { source, name, installs, official } of rows) {
    const found = repositories.get(source)?.find((skill) => skill.name === name);
    if (!found?.description) continue;
    const worst = Math.max(-1, ...found.findings.map((finding) => LEVELS.indexOf(finding.severity)));
    const description = [...found.description.replace(/\s+/g, " ").trim()];
    skills.push({
      name,
      description: description.length > LONGEST_DESCRIPTION ? `${description.slice(0, LONGEST_DESCRIPTION).join("")}…` : description.join(""),
      source: `github:${source}`,
      path: found.place,
      installs,
      official,
      danger: LEVELS[worst] ?? null,
    });
  }
  return skills.sort((a, b) => b.installs - a.installs || a.name.localeCompare(b.name));
}

async function audit(program, source) {
  const options = { maxBuffer: 64 * 1024 * 1024, timeout: 180_000 };
  try {
    // Findings make it fail, which is not a problem here.
    const { stdout } = await run(program, ["audit", source, "--json"], options).catch((error) => {
      if (error.stdout) return error;
      throw error;
    });
    const answer = JSON.parse(stdout);
    if (!answer.ok) throw new Error(answer.error?.message);
    return answer.data.skills;
  } catch (error) {
    console.error(`left out ${source}: ${String(error.message).split("\n")[0]}`);
    return [];
  }
}

async function main(program, file) {
  const response = await fetch(PAGE, {
    headers: { "user-agent": "prowess-catalogue (+https://github.com/fabwaseem/prowess)" },
    signal: AbortSignal.timeout(30_000),
  });
  if (!response.ok) throw new Error(`${PAGE} answered ${response.status}`);
  const rows = ranking(await response.text());
  if (rows.length < LEAST) throw new Error(`only ${rows.length} skills on the page`);

  const waiting = [...new Set(rows.map((row) => row.source))];
  const repositories = new Map();
  const work = async () => {
    for (let source = waiting.shift(); source; source = waiting.shift()) {
      repositories.set(source, await audit(program, source));
    }
  };
  await Promise.all(Array.from({ length: AT_ONCE }, work));
  const skills = join(rows, repositories);
  if (skills.length < LEAST) throw new Error(`only ${skills.length} skills could be read`);
  const made = new Date().toISOString().slice(0, 10);
  // One skill per line, so that a new version is a small change.
  const lines = skills.map((skill) => JSON.stringify(skill)).join(",\n");
  writeFileSync(file, `{"version":1,"made":"${made}","installsFrom":"skills.sh","skills":[\n${lines}\n]}\n`);
  JSON.parse(readFileSync(file, "utf8"));
  console.log(`${skills.length} of ${rows.length} skills from ${repositories.size} repositories`);
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  const [program, file] = process.argv.slice(2);
  if (!file) throw new Error("usage: build.mjs <prowess> <catalogue.json>");
  await main(program, file);
}

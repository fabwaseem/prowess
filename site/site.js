// Everything on the page can be read without this file.
const one = (query, from = document) => from.querySelector(query);
const all = (query, from = document) => [...from.querySelectorAll(query)];

// The menu on small screens.
const bar = one(".bar");
const toggle = one(".toggle");
const menu = (open) => {
  bar.toggleAttribute("data-menu", open);
  toggle.setAttribute("aria-expanded", open);
};
toggle.addEventListener("click", () => menu(!bar.hasAttribute("data-menu")));
one(".words").addEventListener("click", () => menu(false));
addEventListener("keydown", ({ key }) => key === "Escape" && menu(false));

// The file for this computer. Phones and tablets have none.
const agent = navigator.userAgent;
const phone = /Android|iPhone|iPad/.test(agent) || (/Mac/.test(agent) && navigator.maxTouchPoints > 1);
const system = !phone && (/Windows/.test(agent) ? "windows" : /Mac/.test(agent) ? "macos" : /Linux/.test(agent) && "linux");
if (system) {
  const card = one(`[data-system="${system}"]`);
  card.dataset.yours = "";
  const main = one(".hero .gold");
  main.textContent = `Download for ${one("h3", card).textContent}`;
  main.href = one(".btn", card).href;
}

// The board. It follows the rules of Prowess itself: a server is written into
// the settings of each agent, a skill into as few folders as they need.
const SETTINGS = {
  "Claude Code": "~/.claude.json",
  Codex: "~/.codex/config.toml",
  Copilot: "~/.copilot/mcp-config.json",
  Cursor: "~/.cursor/mcp.json",
  "Gemini CLI": "~/.gemini/settings.json",
  OpenCode: "~/.config/opencode/opencode.json",
  Kiro: "~/.kiro/settings/mcp.json",
};
const READS_CLAUDE = ["Claude Code", "Cursor", "OpenCode"];
const folders = (agents) => {
  const own = { "Claude Code": "~/.claude/skills", Kiro: "~/.kiro/skills" };
  const found = agents.filter((name) => own[name]).map((name) => own[name]);
  const rest = agents.filter((name) => !own[name]);
  const covered = agents.includes("Claude Code") && rest.every((name) => READS_CLAUDE.includes(name));
  if (rest.length && !covered) found.push("~/.agents/skills");
  return found;
};
const list = new Intl.ListFormat("en-GB");
const show = (row) => {
  const name = row.dataset.name;
  const agents = all(".dot[aria-pressed=true]", row).map((dot) => dot.dataset.agent);
  const skill = row.dataset.kind === "skill";
  const files = skill ? folders(agents).map((folder) => `${folder}/${name}`) : agents.map((id) => SETTINGS[id]);
  all(".board tbody tr").forEach((other) => other.toggleAttribute("data-now", other === row));
  one(".files h3").textContent = agents.length ? `${name} is in ${agents.length} ${agents.length > 1 ? "agents" : "agent"}` : `${name} is in no agent`;
  one(".files .who").textContent = agents.length ? `${list.format(agents)} can use it. Prowess writes:` : "No agent can use it now.";
  one(".files ul").replaceChildren(
    ...files.map((file) => {
      const item = document.createElement("li");
      item.textContent = file;
      return item;
    }),
  );
  one(".files .why").textContent = skill
    ? "Agents share folders where they can, so there are as few copies as possible."
    : "Each file keeps its own format and everything else that is in it.";
};
one(".board").addEventListener("click", ({ target }) => {
  const dot = target.closest(".dot");
  if (!dot) return;
  dot.setAttribute("aria-pressed", dot.getAttribute("aria-pressed") !== "true");
  show(dot.closest("tr"));
});

// The three lists.
const tabs = all("[role=tab]");
const choose = (tab) =>
  tabs.forEach((other) => {
    const chosen = other === tab;
    other.setAttribute("aria-selected", chosen);
    other.tabIndex = chosen ? 0 : -1;
    one(`#${other.getAttribute("aria-controls")}`).hidden = !chosen;
  });
tabs.forEach((tab, at) => {
  tab.addEventListener("click", () => choose(tab));
  tab.addEventListener("keydown", ({ key }) => {
    const step = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[key];
    if (!step) return;
    const next = tabs[(at + step + tabs.length) % tabs.length];
    choose(next);
    next.focus();
  });
});

all(".copy").forEach((button) =>
  button.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(button.dataset.copy);
      button.textContent = "Copied";
    } catch {
      button.textContent = "Select the text to copy it";
    }
    setTimeout(() => (button.textContent = "Copy"), 2000);
  }),
);

// The dots of the logo behind the first picture. A wave fills them once, then
// they answer to the pointer and rest.
const canvas = one(".stage canvas");
const pen = canvas.getContext("2d");
const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
const PITCH = 46;
let pointer;
let started;
let running = false;
const chance = (x, y) => Math.abs(Math.sin(x * 127.1 + y * 311.7) * 43758.5453) % 1;
const draw = (now) => {
  started ??= now;
  const { clientWidth: width, clientHeight: height } = canvas;
  const scale = Math.min(devicePixelRatio, 2);
  if (canvas.width !== Math.round(width * scale) || canvas.height !== Math.round(height * scale)) {
    canvas.width = Math.round(width * scale);
    canvas.height = Math.round(height * scale);
  }
  pen.setTransform(scale, 0, 0, scale, 0, 0);
  pen.clearRect(0, 0, width, height);
  pen.lineWidth = 2;
  const columns = Math.floor(width / PITCH);
  const inset = (width - (columns - 1) * PITCH) / 2;
  const reach = still ? Infinity : ((now - started) / 1000) * 900;
  for (let row = 0; row * PITCH < height; row++) {
    for (let column = 0; column < columns; column++) {
      const [x, y] = [inset + column * PITCH, 28 + row * PITCH];
      const luck = chance(column + 1, row + 1);
      const passed = Math.abs(x - width / 2) + y < reach;
      const near = pointer && Math.hypot(x - pointer.x, y - pointer.y) < PITCH * 1.1;
      const full = passed && luck > 0.45;
      pen.beginPath();
      pen.arc(x, y, full || near ? 10 : 9, 0, 7);
      pen.fillStyle = near || (passed && luck > 0.93) ? "#ffbf3f" : "#416482";
      pen.strokeStyle = "#416482";
      if (full || near) pen.fill();
      else pen.stroke();
    }
  }
  running = reach < width + height;
  if (running) requestAnimationFrame(draw);
};
const redraw = () => running || requestAnimationFrame(draw);
new ResizeObserver(redraw).observe(canvas);
if (matchMedia("(hover: hover)").matches && !still) {
  const stage = one(".stage");
  stage.addEventListener("pointermove", ({ clientX, clientY }) => {
    const box = canvas.getBoundingClientRect();
    pointer = { x: clientX - box.x, y: clientY - box.y };
    redraw();
  });
  stage.addEventListener("pointerleave", () => {
    pointer = undefined;
    redraw();
  });
}

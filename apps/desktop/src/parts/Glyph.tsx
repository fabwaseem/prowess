import { memo } from "react";

const HUES = 6;
const SPOTS = [6, 16, 26];

/** FNV-1a: the same name always gives the same pattern. */
function hash(text: string) {
  let value = 0x811c9dc5;
  for (let i = 0; i < text.length; i++) value = Math.imul(value ^ text.charCodeAt(i), 0x01000193);
  return value >>> 0;
}

/** The dots a skill is known by. Skills of one source share a colour. */
export const Glyph = memo(function Glyph({ name, source, size = 36 }: { name: string; source: string | null; size?: number }) {
  const bits = hash(name);
  const bright = bits % 9;
  const pattern = (bits >>> 8) & 0x1ff;
  // Nearly empty patterns look alike, so those are turned around.
  const lit = pattern.toString(2).replaceAll("0", "").length < 3 ? ~pattern : pattern;
  return (
    <svg className={`glyph hue-${source ? hash(source) % HUES : "none"}`} width={size} height={size} viewBox="0 0 32 32" aria-hidden="true">
      <rect width="32" height="32" rx="9" />
      {SPOTS.flatMap((y, row) =>
        SPOTS.map((x, column) => {
          const spot = row * 3 + column;
          const kind = spot === bright ? "bright" : (lit >>> spot) & 1 ? "on" : "off";
          return <circle key={spot} cx={x} cy={y} r={kind === "off" ? 1.6 : 3.2} className={kind} />;
        }),
      )}
    </svg>
  );
});

/** The app's own mark. */
export function Mark({ size = 26 }: { size?: number }) {
  return (
    <svg className="mark" width={size} height={size} viewBox="0 0 32 32" aria-hidden="true">
      {SPOTS.flatMap((y, row) =>
        SPOTS.map((x, column) => (
          <circle key={`${row}${column}`} cx={x} cy={y} r={row === 1 && column === 1 ? 5 : 3} className={row === 1 && column === 1 ? "bright" : "on"} />
        )),
      )}
    </svg>
  );
}

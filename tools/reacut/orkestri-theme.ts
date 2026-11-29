// Orkestri's theme (added by github.com/MatheusSMA/orkestri-extensions, tools/reacut).
//
// patch.mjs rewrote every colour of ReaCut's stylesheets as `var(--ok-<rrggbbaa>, <the colour>)` and put
// their list in COLORS. When ORKESTRI_THEME_FILE names a "craft-design-theme" JSON file, the main process
// hands its text over (IPC "orkestri-file", polled once a second) and each of those variables gets the
// colour's place in Orkestri's palette: greys by lightness onto background..panel..raised..border..muted..
// text, tinted colours towards the accent or status colour of their hue. Without the variable no
// variable is set and ReaCut looks exactly as upstream; a file that can't be read keeps the last theme.

const COLORS: string[] = [];

type RGB = [number, number, number];
export type Palette = Record<"background" | "panel" | "raised" | "border" | "muted" | "text" | "accent" | "bad" | "good" | "info" | "warn", RGB>;

function hex(s: unknown): RGB | undefined {
  if (typeof s !== "string" || !/^#([0-9a-f]{6}|[0-9a-f]{8})$/i.test(s)) return undefined;
  return [1, 3, 5].map(i => parseInt(s.slice(i, i + 2), 16)) as RGB;
}

const mix = (a: RGB, b: RGB, t: number): RGB => a.map((x, i) => Math.round(x + (b[i] - x) * t)) as RGB;

/** The colours of a "craft-design-theme" file (its dark mode, else its light one), or undefined. */
export function parse(text: string): Palette | undefined {
  let v: any;
  try {
    v = JSON.parse(text);
  } catch {
    return undefined;
  }
  if (v?.schema !== "craft-design-theme") return undefined;
  const m = v.dark ?? v.light;
  const s = v.seeds?.status ?? {};
  const keys = { background: "surface.background", panel: "surface.panel", raised: "surface.raised", border: "line.border", muted: "text.muted", text: "text.normal", accent: "accent.solid" };
  const p: any = {};
  for (const [k, key] of Object.entries(keys)) if (!(p[k] = hex(m?.[key]))) return undefined;
  p.bad = hex(s.bad) ?? [0xff, 0x45, 0x3a];
  p.good = hex(s.good) ?? [0x30, 0xd1, 0x58];
  p.info = hex(s.info) ?? p.accent;
  p.warn = hex(s.warn) ?? [0xff, 0x9f, 0x0a];
  return p;
}

/** Where upstream's dark greys sit (lightness 0..255), mapped onto the palette in order. */
function neutral(p: Palette, l: number): RGB {
  const stops: [number, RGB][] = [[0, mix(p.background, [0, 0, 0], 0.35)], [21, p.background], [38, p.panel], [51, p.raised], [65, p.border], [141, p.muted], [222, p.text], [255, p.text]];
  for (let i = 1; i < stops.length; i++) {
    const [l0, c0] = stops[i - 1], [l1, c1] = stops[i];
    if (l <= l1) return mix(c0, c1, (l - l0) / (l1 - l0));
  }
  return p.text;
}

/** Upstream colour `rrggbbaa` in Orkestri's palette, as `#rrggbbaa`. */
export function mapColor(p: Palette, name: string): string {
  const [r, g, b] = [0, 2, 4].map(i => parseInt(name.slice(i, i + 2), 16));
  const alpha = name.slice(6, 8);
  const max = Math.max(r, g, b), min = Math.min(r, g, b), chroma = max - min;
  // Pure black and white are shadows, scrims and highlights: kept.
  if (chroma === 0 && (max === 0 || max === 255)) return `#${name}`;
  let out = neutral(p, (max + min) / 2);
  if (chroma >= 12) {
    const h = max === r ? (60 * (g - b) / chroma + 360) % 360 : max === g ? 60 * (b - r) / chroma + 120 : 60 * (r - g) / chroma + 240;
    const hue = h < 15 || h >= 330 ? p.bad : h < 70 ? p.warn : h < 160 ? p.good : h < 200 ? p.accent : p.info;
    out = mix(out, hue, Math.min(1, chroma / 140));
  }
  return `#${out.map(x => x.toString(16).padStart(2, "0")).join("")}${alpha}`;
}

function apply(p: Palette) {
  const root = document.documentElement.style;
  for (const name of COLORS) root.setProperty(`--ok-${name}`, mapColor(p, name));
  const [r, g, b] = p.background;
  root.colorScheme = 0.2126 * r + 0.7152 * g + 0.0722 * b < 128 ? "dark" : "light";
}

const read = (globalThis as any).orkestri?.read as undefined | ((kind: string) => Promise<string | null | false>);
let last: string | undefined;
async function tick() {
  const text = await read!("theme").catch(() => null);
  if (text === false) return; // ORKESTRI_THEME_FILE unset: upstream look.
  const p = text && text !== last ? parse(text) : undefined;
  if (p) {
    last = text!;
    apply(p);
  }
  setTimeout(tick, 1000);
}
if (read) void tick();

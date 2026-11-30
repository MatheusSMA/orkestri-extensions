// Orkestri's change to ReaCut (github.com/Xiangyu-CAS/ReaCut, MIT): its interface colours come from the theme
// file Orkestri writes (ORKESTRI_THEME_FILE, schema "craft-design-theme"), read again while the app runs, and
// ORKESTRI_VIEW_FILE ("result" or "tools") switches it live to the program monitor alone, and
// ORKESTRI_SCALE_FILE (a number) sets its windows' zoom as Orkestri's canvas zooms.
// Run from the root of ReaCut's checkout:  node <registry>/tools/reacut/patch.mjs
// 1. every colour of src/**/*.css becomes `var(--ok-<rrggbbaa>, <the colour>)`: unset, the upstream colour;
// 2. src/orkestriTheme.ts (orkestri-theme.ts with that list of colours) sets those variables from the theme,
//    imported first by src/main.tsx, with src/orkestriView.ts (orkestri-view.ts, the "result" view);
// 3. the main process reads both files for the window (IPC "orkestri-file"), the preload exposes it
//    (the renderer is sandboxed, with no file access).
// Without the two variables ReaCut looks and behaves exactly as upstream. Each source edit must match exactly
// once, or the script stops: a new upstream tag is checked, not patched blindly.
import { readFileSync, writeFileSync, readdirSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));

function edit(file, old, add) {
  const text = readFileSync(file, "utf8");
  const count = text.split(old).length - 1;
  if (count !== 1) throw new Error(`${file} changed upstream: '${old}' matches ${count} times, not once`);
  writeFileSync(file, text.replace(old, () => add(old)));
}

const COLOR = /#(?:[0-9a-f]{8}|[0-9a-f]{6}|[0-9a-f]{3,4})\b|rgba?\(\s*\d+\s*,\s*\d+\s*,\s*\d+\s*(?:,\s*[\d.]+\s*)?\)/gi;
/** A CSS colour literal as rrggbbaa. */
function name(literal) {
  let h;
  if (literal.startsWith("#")) {
    h = literal.slice(1).toLowerCase();
    if (h.length <= 4) h = [...h].map(c => c + c).join("");
    if (h.length === 6) h += "ff";
  } else {
    const [r, g, b, a = 1] = literal.match(/[\d.]+/g).map(Number);
    h = [r, g, b, Math.round(a * 255)].map(x => x.toString(16).padStart(2, "0")).join("");
  }
  return h;
}

const colors = new Set();
const sheets = readdirSync("src", { recursive: true }).filter(f => f.endsWith(".css")).map(f => path.join("src", f));
for (const file of sheets) {
  const css = readFileSync(file, "utf8");
  // Only declaration values (`prop: value;`), never selectors such as `#id`, nor values with url().
  const out = css.replace(/(:)([^;{}]*)(?=[;}])/g, (all, colon, value) =>
    value.includes("url(") ? all : colon + value.replace(COLOR, lit => (colors.add(name(lit)), `var(--ok-${name(lit)}, ${lit})`)));
  writeFileSync(file, out);
}
if (colors.size < 100) throw new Error(`only ${colors.size} colours found in ${sheets.length} stylesheets: upstream changed`);

const theme = readFileSync(path.join(here, "orkestri-theme.ts"), "utf8");
const list = "const COLORS: string[] = [];";
if (!theme.includes(list)) throw new Error("orkestri-theme.ts lost its COLORS line");
writeFileSync("src/orkestriTheme.ts", theme.replace(list, `const COLORS: string[] = ${JSON.stringify([...colors].sort())};`));
writeFileSync("src/orkestriView.ts", readFileSync(path.join(here, "orkestri-view.ts"), "utf8"));

edit("src/main.tsx", 'import App from "./App";', s => `${s}\nimport "./orkestriTheme";\nimport "./orkestriView";`);
edit("electron/preload.ts", 'contextBridge.exposeInMainWorld("editorAPI", api);', s =>
  `${s}\n// Orkestri's theme and view files (orkestri-extensions tools/reacut).\ncontextBridge.exposeInMainWorld("orkestri", { read: (kind: string) => ipcRenderer.invoke("orkestri-file", kind) });`);
edit("electron/main.ts", '  handle("set-ui-language", (language: unknown) => {', s => `  // Orkestri's theme and view files (orkestri-extensions tools/reacut): the text, "" when the file doesn't
  // exist, null when it can't be read, false when its variable is unset.
  handle("orkestri-file", (kind: unknown) => {
    const file = kind === "theme" ? process.env.ORKESTRI_THEME_FILE : kind === "view" ? process.env.ORKESTRI_VIEW_FILE : undefined;
    return file ? readFile(file, "utf8").catch(e => (e?.code === "ENOENT" ? "" : null)) : false;
  });
  // Orkestri's interface size (ORKESTRI_SCALE_FILE: a multiple of the monitor's own, such as "1.25", written
  // as the canvas zooms), read four times a second into every window's zoom.
  const orkestriScale = process.env.ORKESTRI_SCALE_FILE;
  if (orkestriScale) setInterval(() => void readFile(orkestriScale, "utf8").then(text => {
    const zoom = Number(text.trim());
    if (!(zoom > 0)) return;
    const want = Math.min(4, Math.max(0.25, zoom));
    for (const w of BrowserWindow.getAllWindows()) if (Math.abs(w.webContents.getZoomFactor() - want) > 0.001) w.webContents.setZoomFactor(want);
  }, () => {}), 250);
${s}`);
console.log(`patched ReaCut: ${colors.size} colours in ${sheets.length} stylesheets`);

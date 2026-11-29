// Checks orkestri-theme.ts's colour mapping (node 24+ runs the .ts directly): node tools/reacut/check.mjs
import assert from "node:assert/strict";
import { parse, mapColor } from "./orkestri-theme.ts";

const tokens = { "accent.solid": "#0a84ff", "line.border": "#3a3a3c", "line.focus": "#0a84ff", "state.selected": "#1c3a5e", "surface.background": "#1c1c1e", "surface.panel": "#2c2c2e", "surface.raised": "#333336", "text.muted": "#98989d", "text.normal": "#ffffff", "text.on_accent": "#ffffff" };
const p = parse(JSON.stringify({ schema: "craft-design-theme", seeds: { status: { bad: "#ff0000" } }, light: tokens, dark: tokens }));
assert.ok(p);
assert.equal(mapColor(p, "151515ff"), "#1c1c1eff"); // upstream background
assert.equal(mapColor(p, "262626ff"), "#2c2c2eff"); // panel
assert.equal(mapColor(p, "dededeff"), "#ffffffff"); // text
assert.equal(mapColor(p, "8d8d8dff"), "#98989dff"); // muted
assert.equal(mapColor(p, "16c4cb1f"), "#0a84ff1f"); // accent, alpha kept
assert.equal(mapColor(p, "000000aa"), "#000000aa"); // shadows kept
assert.equal(mapColor(p, "ff2020ff"), "#ff0000ff"); // red: the bad seed
assert.equal(parse('{"schema":"other"}'), undefined);
assert.equal(parse("not json"), undefined);
assert.equal(parse(JSON.stringify({ schema: "craft-design-theme", dark: { "accent.solid": "#fff" } })), undefined);
console.log("orkestri-theme ok");

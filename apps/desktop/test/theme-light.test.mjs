// Official light theme: palette values, WCAG contrast of the main pairs, and the shipped pack.
import assert from "node:assert/strict";
import console from "node:console";
import { readFileSync } from "node:fs";

const css = readFileSync(new globalThis.URL("../src/styles.css", import.meta.url), "utf8");
const pack = readFileSync(new globalThis.URL("../../../docs/branding/theme-clair/documentation/theme-light.css", import.meta.url), "utf8");

// Official palette (docs/branding/theme-clair/documentation/CHARTE-GRAPHIQUE-THEME-CLAIR.md)
const official = { "--bg": "#F1F5F9", "--panel": "#FFFFFF", "--panel-soft": "#E2E8F0", "--accent": "#087EA4", "--accent-strong": "#0891B2", "--text": "#0F172A", "--muted": "#475569", "--line": "#CBD5E1" };
const packNames = { "--bg": "--mc-bg", "--panel": "--mc-surface", "--panel-soft": "--mc-surface-muted", "--accent": "--mc-primary", "--accent-strong": "--mc-accent", "--text": "--mc-text", "--muted": "--mc-text-muted", "--line": "--mc-border" };

function declared(block, name) {
  const m = block.match(new RegExp(`${name}:\\s*(#[0-9A-Fa-f]{6})`));
  assert.ok(m, `${name} missing`);
  return m[1].toUpperCase();
}
const lightLine = css.split("\n").find((l) => l.startsWith(".app-shell.theme-light, :root[data-theme=\"light\"] .text-prompt {"));
assert.ok(lightLine, "light theme block present");
const systemLine = css.split("\n").find((l) => l.trim().startsWith(".app-shell.theme-system { --bg"));
assert.ok(systemLine, "system (light media query) block present");
for (const [name, value] of Object.entries(official)) {
  assert.equal(declared(lightLine, name), value, `theme-light ${name}`);
  assert.equal(declared(systemLine, name), value, `theme-system ${name}`);
  assert.equal(declared(pack, packNames[name]), value, `pack ${packNames[name]}`);
}

function luminance(hex) {
  const c = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255).map((x) => (x <= 0.03928 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4));
  return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
}
function contrast(a, b) {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}
const vars = Object.fromEntries(["--bg", "--panel", "--panel-soft", "--text", "--muted", "--faint", "--accent", "--mint", "--coral", "--warn"].map((n) => [n, declared(lightLine, n)]));
// Text pairs that must reach WCAG AA (4.5) in the light theme.
const required = [
  ["--text", "--bg"], ["--text", "--panel"], ["--text", "--panel-soft"],
  ["--muted", "--bg"], ["--muted", "--panel"], ["--muted", "--panel-soft"],
  ["--faint", "--panel"], ["--accent", "--panel"],
  ["--mint", "--panel"], ["--coral", "--panel"], ["--warn", "--panel"],
];
for (const [fg, bg] of required) {
  const ratio = contrast(vars[fg], vars[bg]);
  assert.ok(ratio >= 4.5, `${fg} on ${bg} is ${ratio.toFixed(2)}:1 (< 4.5)`);
}
// Primary button: white label on --accent.
assert.ok(contrast("#FFFFFF", vars["--accent"]) >= 4.5, "primary button label contrast");
console.log("light theme: official palette, pack CSS and WCAG AA text contrast passed");

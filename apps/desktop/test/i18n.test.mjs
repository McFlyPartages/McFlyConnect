import assert from "node:assert/strict";
import console from "node:console";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import {
  applyLanguagePreference, catalogs, format, getLanguage, isLanguagePreference, resolveLanguage, setLanguage, subscribeLanguage, t, tText, translate,
} from "../src/i18n.ts";

const en = catalogs.en;
const fr = catalogs.fr;

// Catalogue parity: fr and en have exactly the same keys, none empty.
const enKeys = Object.keys(en).sort();
const frKeys = Object.keys(fr).sort();
assert.deepEqual(frKeys.filter((key) => !(key in en)), [], "keys only in fr");
assert.deepEqual(enKeys.filter((key) => !(key in fr)), [], "keys only in en");
assert.ok(enKeys.length > 1000, "the catalogue holds the interface texts");
for (const language of ["en", "fr"]) {
  for (const [key, value] of Object.entries(catalogs[language])) {
    assert.equal(typeof value, "string", `${language}: ${key}`);
    assert.ok(value.trim().length > 0, `${language}: empty text for ${JSON.stringify(key)}`);
  }
}

// Same interpolation variables and same plural branches in both languages.
function describe(text) {
  const variables = new Set();
  const branches = new Set();
  const visit = (template) => {
    let index = 0;
    while (index < template.length) {
      const open = template.indexOf("{", index);
      if (open < 0) break;
      let depth = 0;
      let close = -1;
      for (let cursor = open; cursor < template.length; cursor += 1) {
        if (template[cursor] === "{") depth += 1;
        else if (template[cursor] === "}") { depth -= 1; if (depth === 0) { close = cursor; break; } }
      }
      assert.ok(close > 0, `unbalanced braces in ${JSON.stringify(template)}`);
      const inner = template.slice(open + 1, close);
      const plural = /^\s*(\w+)\s*,\s*plural\s*,([\s\S]*)$/.exec(inner);
      if (plural) {
        variables.add(plural[1]);
        const body = plural[2];
        let at = 0;
        while (at < body.length) {
          const start = body.indexOf("{", at);
          if (start < 0) break;
          const name = body.slice(at, start).trim();
          let level = 0;
          let end = -1;
          for (let cursor = start; cursor < body.length; cursor += 1) {
            if (body[cursor] === "{") level += 1;
            else if (body[cursor] === "}") { level -= 1; if (level === 0) { end = cursor; break; } }
          }
          branches.add(name);
          visit(body.slice(start + 1, end));
          at = end + 1;
        }
      } else {
        assert.match(inner.trim(), /^\w+$/, `bad placeholder {${inner}} in ${JSON.stringify(template)}`);
        variables.add(inner.trim());
      }
      index = close + 1;
    }
  };
  visit(text);
  return { variables: [...variables].sort(), branches: [...branches].sort() };
}
for (const key of enKeys) {
  const a = describe(en[key]);
  const b = describe(fr[key]);
  assert.deepEqual(b.variables, a.variables, `variables differ for ${JSON.stringify(key)}`);
  if (a.branches.length > 0) assert.ok(b.branches.includes("other"), `plural without "other" in fr for ${JSON.stringify(key)}`);
  assert.equal(en[key], key, "the English catalogue is the identity (the key is the English text)");
}

// en.ts is up to date with the t()/msg() calls found in the sources (run `pnpm i18n:extract`).
const used = new Set();
const walk = (directory) => {
  for (const name of readdirSync(directory)) {
    const path = join(directory, name);
    if (statSync(path).isDirectory()) { if (name !== "i18n") walk(path); continue; }
    if (!/\.(ts|tsx)$/.test(name) || ["i18n.ts"].includes(name)) continue;
    for (const match of readFileSync(path, "utf8").matchAll(/(?<![\w.$])(?:t|msg)\(\s*("(?:[^"\\\n]|\\.)*")/g)) used.add(JSON.parse(match[1]));
  }
};
walk(fileURLToPath(new globalThis.URL("../src", import.meta.url)));
assert.deepEqual([...used].sort(), enKeys.slice().sort(), "src/i18n/en.ts is out of date: run pnpm i18n:extract");

// Translation: interpolation, plurals, fallback.
assert.equal(translate("en", "Settings saved."), "Settings saved.");
assert.equal(translate("fr", "Settings saved."), "Réglages enregistrés.");
assert.equal(translate("en", "Saved {name}.", { name: "web-01" }), "Saved web-01.");
assert.equal(translate("fr", "Saved {name}.", { name: "web-01" }), "web-01 enregistrée.");
const sessions = "{count, plural, one {# session found} other {# sessions found}}";
assert.equal(format("en", sessions, { count: 1 }), "1 session found");
assert.equal(format("en", sessions, { count: 0 }), "0 sessions found");
assert.equal(format("en", sessions, { count: 5 }), "5 sessions found");
assert.equal(translate("fr", "{count, plural, one {# session found} other {# sessions found}}", { count: 0 }), "0 session trouvée", "French: 0 is singular");
assert.equal(translate("fr", "{count, plural, one {# session found} other {# sessions found}}", { count: 1 }), "1 session trouvée");
assert.equal(translate("fr", "{count, plural, one {# session found} other {# sessions found}}", { count: 2 }), "2 sessions trouvées");
// A placeholder without a value is left visible, an unknown key falls back to itself.
assert.equal(format("en", "Hello {who}", {}), "Hello {who}");
assert.equal(tText("Not in any catalogue {x}", { x: 1 }), "Not in any catalogue 1");
// Nested placeholders inside a plural branch.
assert.equal(format("en", "{n, plural, one {# file in {dir}} other {# files in {dir}}}", { n: 2, dir: "/tmp" }), "2 files in /tmp");
// Non-breaking spaces before : ? ! in French.
assert.ok(fr["Delete macro “{title}”?"].includes(" ?"), "narrow no-break space before ?");
assert.ok(fr["File: {fileName}."].includes(" :"), "no-break space before :");
assert.ok(fr["Delete macro “{title}”?"].includes("« "), "no-break space inside guillemets");

// Language choice: explicit, system (first supported locale), English fallback.
assert.equal(resolveLanguage("fr", ["en-US"]), "fr");
assert.equal(resolveLanguage("en", ["fr-FR"]), "en");
assert.equal(resolveLanguage("system", ["fr-CA", "en-US"]), "fr");
assert.equal(resolveLanguage("system", ["fr_FR.UTF-8"]), "fr");
assert.equal(resolveLanguage(undefined, ["de-DE", "fr-FR"]), "fr");
assert.equal(resolveLanguage("system", ["de-DE", "es"]), "en", "unsupported system language falls back to English");
assert.equal(resolveLanguage("system", []), "en");
assert.ok(isLanguagePreference("system") && isLanguagePreference("fr") && isLanguagePreference("en"));
assert.ok(!isLanguagePreference("de") && !isLanguagePreference(undefined) && !isLanguagePreference(null));

// Applying a preference changes the active language, notifies subscribers, and t() follows it.
let notifications = 0;
const unsubscribe = subscribeLanguage(() => { notifications += 1; });
setLanguage("en");
assert.equal(getLanguage(), "en");
assert.equal(t("Settings saved."), "Settings saved.");
assert.equal(applyLanguagePreference("fr", ["en-US"]), "fr");
assert.equal(getLanguage(), "fr");
assert.equal(t("Settings saved."), "Réglages enregistrés.");
assert.equal(notifications, 1);
applyLanguagePreference("fr", ["en-US"]);
assert.equal(notifications, 1, "no notification when the language does not change");
assert.equal(applyLanguagePreference("system", ["de-DE"]), "en");
assert.equal(t("Settings saved."), "Settings saved.");
assert.equal(notifications, 2);
unsubscribe();
applyLanguagePreference("en", []);
assert.equal(notifications, 2, "unsubscribed listeners are not called");

console.log(`i18n tests passed (${enKeys.length} messages, fr/en parity, plurals, language choice)`);

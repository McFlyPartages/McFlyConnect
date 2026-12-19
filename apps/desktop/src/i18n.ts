// Interface translation: one catalogue per language (src/i18n/en.ts, src/i18n/fr.ts).
//
// Keys are the English source texts, so the code stays readable (`t("Save")`) and a typo is a compile
// error. A message may contain `{name}` placeholders and plural groups:
//   "{count, plural, one {# session} other {# sessions}}"   (`#` is the count)
// Plural categories come from Intl.PluralRules of the active language.
// Texts that are not in the catalogue of the active language fall back to English, then to the key.

import { en, type MessageKey } from "./i18n/en.ts";
import { fr } from "./i18n/fr.ts";

export type { MessageKey } from "./i18n/en.ts";
export type Language = "en" | "fr";
export type LanguagePreference = "system" | Language;
export type MessageVars = Record<string, string | number>;

export const LANGUAGES: readonly Language[] = ["en", "fr"];
export const catalogs: Record<Language, Record<string, string>> = { en, fr };

export function isLanguagePreference(value: unknown): value is LanguagePreference {
  return value === "system" || value === "en" || value === "fr";
}

/** First supported language among the system locales (`fr-FR`, `fr_CA`…), English otherwise. */
export function resolveLanguage(preference: LanguagePreference | undefined, systemLocales: readonly string[]): Language {
  if (preference === "en" || preference === "fr") return preference;
  for (const locale of systemLocales) {
    const base = locale.toLowerCase().split(/[-_.@]/)[0];
    if (base === "fr") return "fr";
    if (base === "en") return "en";
  }
  return "en";
}

function systemLocales(): readonly string[] {
  if (typeof navigator === "undefined") return [];
  return navigator.languages?.length ? navigator.languages : navigator.language ? [navigator.language] : [];
}

/** Index of the closing brace matching the opening one at `open`, or -1. */
function matchingBrace(text: string, open: number): number {
  let depth = 0;
  for (let index = open; index < text.length; index += 1) {
    if (text[index] === "{") depth += 1;
    else if (text[index] === "}") {
      depth -= 1;
      if (depth === 0) return index;
    }
  }
  return -1;
}

function pluralBranches(body: string): Record<string, string> {
  const branches: Record<string, string> = {};
  let index = 0;
  while (index < body.length) {
    const open = body.indexOf("{", index);
    if (open < 0) break;
    const name = body.slice(index, open).trim();
    const close = matchingBrace(body, open);
    if (close < 0) break;
    branches[name] = body.slice(open + 1, close);
    index = close + 1;
  }
  return branches;
}

export function format(language: Language, template: string, vars: MessageVars = {}): string {
  let out = "";
  let index = 0;
  while (index < template.length) {
    const open = template.indexOf("{", index);
    if (open < 0) {
      out += template.slice(index);
      break;
    }
    out += template.slice(index, open);
    const close = matchingBrace(template, open);
    if (close < 0) {
      out += template.slice(open);
      break;
    }
    const inner = template.slice(open + 1, close);
    const plural = /^\s*(\w+)\s*,\s*plural\s*,([\s\S]*)$/.exec(inner);
    if (plural) {
      const count = Number(vars[plural[1]] ?? 0);
      const branches = pluralBranches(plural[2]);
      const category = new Intl.PluralRules(language).select(count);
      const chosen = branches[category] ?? branches.other ?? "";
      out += format(language, chosen.replace(/#/g, String(count)), vars);
    } else if (/^\w+$/.test(inner.trim()) && inner.trim() in vars) {
      out += String(vars[inner.trim()]);
    } else {
      out += template.slice(open, close + 1);
    }
    index = close + 1;
  }
  return out;
}

/** Translates a text known only at run time (a constant kept in English for tests); unknown texts come back unchanged. */
export function tText(text: string, vars?: MessageVars): string {
  return translate(current, text as MessageKey, vars);
}

export function translate(language: Language, key: MessageKey, vars?: MessageVars): string {
  const template = catalogs[language][key] ?? catalogs.en[key] ?? key;
  return format(language, template, vars);
}

// Active language, shared by the whole interface. `t` reads it at call time, so a change is applied by
// re-rendering (the app subscribes through `useLanguage`).
let current: Language = "en"; // main.tsx applies the stored preference before the first render
const listeners = new Set<() => void>();

export function getLanguage(): Language {
  return current;
}

export function setLanguage(language: Language): void {
  if (language === current) return;
  current = language;
  for (const listener of listeners) listener();
}

/** Applies a stored preference (`system` follows the operating system language). */
export function applyLanguagePreference(preference: LanguagePreference | undefined, locales: readonly string[] = systemLocales()): Language {
  const language = resolveLanguage(preference, locales);
  setLanguage(language);
  return language;
}

export function subscribeLanguage(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function t(key: MessageKey, vars?: MessageVars): string {
  return translate(current, key, vars);
}

const PREFERENCE_CACHE_KEY = "mcflyconnect-language";

/** Last preference seen, kept in browser storage so the first paint is already in the right language. */
export function cachedLanguagePreference(): LanguagePreference {
  try {
    const value = localStorage.getItem(PREFERENCE_CACHE_KEY);
    return isLanguagePreference(value) ? value : "system";
  } catch {
    return "system";
  }
}

export function cacheLanguagePreference(preference: LanguagePreference): void {
  try {
    localStorage.setItem(PREFERENCE_CACHE_KEY, preference);
  } catch {
    /* The native settings file remains the source of truth. */
  }
}

/** Marks a text for extraction without translating it yet (module-level constants): `t(msg("Save"))`. */
export function msg<K extends MessageKey>(key: K): K {
  return key;
}

/** BCP 47 tag for `toLocaleString` and friends. */
export function localeTag(): string {
  return current === "fr" ? "fr-FR" : "en-US";
}

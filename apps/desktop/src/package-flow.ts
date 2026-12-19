// Pure helpers for the export/import of a McFlyConnect package (.mcfpkg).
// The package is encrypted and merged natively; the interface only ever sees
// names and counts, never secrets. User-facing texts go through `t()` (src/i18n).

import { t } from "./i18n.ts";
import { nativeText } from "./native-messages.ts";

export const PACKAGE_EXTENSION = "mcfpkg";
/** Same minimum as the native side (`MIN_NEW_PASSPHRASE_CHARS` in mcflyconnect-vault), which enforces it. */
export const MIN_PACKAGE_PASSWORD_LENGTH = 12;
export const MIN_VAULT_PASSPHRASE_LENGTH = 12;

export type ConflictKind = "session" | "settings" | "credential" | "snippet" | "macro";
export type ImportChoice = "keep" | "replace";
export type VaultState = "unlocked" | "locked" | "missing";

export type PackageConflict = { key: string; kind: ConflictKind; label: string; detail: string };
export type PackageImportSummary = {
  sessionsAdded: number;
  sessionsReplaced: number;
  sessionsKept: number;
  sectionsAdded: number;
  settingsReplaced: boolean;
  credentialsWritten: number;
  credentialsKept: number;
  snippetsAdded: number;
  snippetsReplaced: number;
  snippetsKept: number;
  macrosAdded: number;
  macrosReplaced: number;
  macrosKept: number;
};
export type PackageImportPreview = {
  conflicts: PackageConflict[];
  summary: PackageImportSummary;
  vault: VaultState;
  needsVault: boolean;
};
export type PackageExportReport = { saved: boolean; sessions: number; credentials: number };
export type PackageResolutions = { default: ImportChoice; overrides: Record<string, ImportChoice> };

/** Returns an error message, or null when the export password is acceptable. */
export function validateExportPassword(password: string, confirmation: string): string | null {
  if (password.length < MIN_PACKAGE_PASSWORD_LENGTH) {
    return t("Use at least {min} characters. Anyone with the file and this password can read every secret in it.", { min: MIN_PACKAGE_PASSWORD_LENGTH });
  }
  if (password !== confirmation) return t("The two passwords do not match.");
  return null;
}

/** One choice per conflict, all set to the same value. */
export function uniformChoices(conflicts: PackageConflict[], choice: ImportChoice): Record<string, ImportChoice> {
  return Object.fromEntries(conflicts.map((conflict) => [conflict.key, choice]));
}

/** Choices not yet made default to `keep`: never overwrite by accident. */
export function buildResolutions(conflicts: PackageConflict[], choices: Record<string, ImportChoice>): PackageResolutions {
  const overrides: Record<string, ImportChoice> = {};
  for (const conflict of conflicts) {
    if (choices[conflict.key] === "replace") overrides[conflict.key] = "replace";
  }
  return { default: "keep", overrides };
}

export function conflictGroups(conflicts: PackageConflict[]): Array<{ kind: ConflictKind; title: string; items: PackageConflict[] }> {
  const titles: Record<ConflictKind, string> = { session: t("Sessions"), settings: t("Settings"), credential: t("Secrets"), snippet: t("Snippets"), macro: t("Macros") };
  return (["session", "settings", "credential", "snippet", "macro"] as const)
    .map((kind) => ({ kind, title: titles[kind], items: conflicts.filter((conflict) => conflict.kind === kind) }))
    .filter((group) => group.items.length > 0);
}

export function exportResultMessage(report: PackageExportReport): string {
  return t("Package saved with {sessions, plural, one {# session} other {# sessions}} and {credentials, plural, one {# secret} other {# secrets}}. Keep the password safe: it cannot be recovered.", { sessions: report.sessions, credentials: report.credentials });
}

export function importResultMessage(summary: PackageImportSummary): string {
  const snippets = summary.snippetsAdded + summary.snippetsReplaced;
  const macros = summary.macrosAdded + summary.macrosReplaced;
  const parts = [
    summary.sessionsAdded > 0 ? t("{count, plural, one {# session added} other {# sessions added}}", { count: summary.sessionsAdded }) : "",
    summary.sessionsReplaced > 0 ? t("{count, plural, one {# session replaced} other {# sessions replaced}}", { count: summary.sessionsReplaced }) : "",
    summary.sessionsKept > 0 ? t("{count, plural, one {# session kept as it was} other {# sessions kept as they were}}", { count: summary.sessionsKept }) : "",
    summary.sectionsAdded > 0 ? t("{count, plural, one {# section added} other {# sections added}}", { count: summary.sectionsAdded }) : "",
    summary.settingsReplaced ? t("settings replaced") : "",
    snippets > 0 ? t("{count, plural, one {# snippet imported} other {# snippets imported}}", { count: snippets }) : "",
    macros > 0 ? t("{count, plural, one {# macro imported} other {# macros imported}}", { count: macros }) : "",
    summary.credentialsWritten > 0 ? t("{count, plural, one {# secret stored} other {# secrets stored}}", { count: summary.credentialsWritten }) : "",
  ].filter(Boolean);
  return parts.length > 0 ? t("Package imported: {parts}.", { parts: parts.join(", ") }) : t("Package imported: nothing needed to change.");
}

/** Error codes returned by the native side when the encrypted vault must be handled first. */
export function vaultFollowUp(error: unknown): "locked" | "missing" | null {
  const text = String(error);
  if (text.includes("VAULT_LOCKED")) return "locked";
  if (text.includes("VAULT_MISSING")) return "missing";
  return null;
}

/** Native error text without the wrapper some runtimes add. */
export function errorText(error: unknown): string {
  return nativeText(String(error).replace(/^Error:\s*/, ""));
}

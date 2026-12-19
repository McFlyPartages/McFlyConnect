// Pure helpers for the export/import of a McFlyConnect package (.mcfpkg).
// The package is encrypted and merged natively; the interface only ever sees
// names and counts, never secrets. Texts are in English until the translation
// work lands, and are kept together here to be easy to extract.

export const PACKAGE_EXTENSION = "mcfpkg";
export const MIN_PACKAGE_PASSWORD_LENGTH = 8;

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
    return `Use at least ${MIN_PACKAGE_PASSWORD_LENGTH} characters. Anyone with the file and this password can read every secret in it.`;
  }
  if (password !== confirmation) return "The two passwords do not match.";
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
  const titles: Record<ConflictKind, string> = { session: "Sessions", settings: "Settings", credential: "Secrets", snippet: "Snippets", macro: "Macros" };
  return (["session", "settings", "credential", "snippet", "macro"] as const)
    .map((kind) => ({ kind, title: titles[kind], items: conflicts.filter((conflict) => conflict.kind === kind) }))
    .filter((group) => group.items.length > 0);
}

const plural = (count: number, word: string) => `${count} ${word}${count === 1 ? "" : "s"}`;

export function exportResultMessage(report: PackageExportReport): string {
  return `Package saved with ${plural(report.sessions, "session")} and ${plural(report.credentials, "secret")}. Keep the password safe: it cannot be recovered.`;
}

export function importResultMessage(summary: PackageImportSummary): string {
  const parts = [
    summary.sessionsAdded > 0 ? `${plural(summary.sessionsAdded, "session")} added` : "",
    summary.sessionsReplaced > 0 ? `${plural(summary.sessionsReplaced, "session")} replaced` : "",
    summary.sessionsKept > 0 ? `${plural(summary.sessionsKept, "session")} kept as they were` : "",
    summary.sectionsAdded > 0 ? `${plural(summary.sectionsAdded, "section")} added` : "",
    summary.settingsReplaced ? "settings replaced" : "",
    summary.snippetsAdded + summary.snippetsReplaced > 0 ? `${plural(summary.snippetsAdded + summary.snippetsReplaced, "snippet")} imported` : "",
    summary.macrosAdded + summary.macrosReplaced > 0 ? `${plural(summary.macrosAdded + summary.macrosReplaced, "macro")} imported` : "",
    summary.credentialsWritten > 0 ? `${plural(summary.credentialsWritten, "secret")} stored` : "",
  ].filter(Boolean);
  return parts.length > 0 ? `Package imported: ${parts.join(", ")}.` : "Package imported: nothing needed to change.";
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
  return String(error).replace(/^Error:\s*/, "");
}

// Encrypted vault: pure decisions of the interface (when to offer to create / unlock it, how to read the
// native errors, activity throttling, migration summary). No secret ever passes through here.

export type VaultStatus = { enabled: boolean; unlocked: boolean; exists: boolean; path: string };
export type SecretBackendChoice = "portable" | "platform";
export type VaultGateMode = "create" | "unlock";

/** Minimum length of a new passphrase: same rule as the native side (characters, not bytes). */
export const MIN_PASSPHRASE_CHARS = 12;
/** Auto-lock delays offered, in minutes; 0 = never. */
export const AUTO_LOCK_CHOICES = [5, 15, 30, 60, 0] as const;
export const DEFAULT_AUTO_LOCK_MINUTES = 15;
/** The interface tells the native side about activity at most this often. */
export const ACTIVITY_INTERVAL_MS = 10_000;

/** What to offer when the application starts, or null when nothing is needed. */
export function startupVaultAction(status: VaultStatus | null, backend: SecretBackendChoice): VaultGateMode | null {
  if (!status || !status.enabled || backend !== "portable") return null;
  if (!status.exists) return "create";
  return status.unlocked ? null : "unlock";
}

/** What a request for the vault needs (a secret to store or to use), or null when it is ready. */
export function neededVaultAction(status: VaultStatus | null): VaultGateMode | null {
  if (!status || !status.enabled) return null;
  if (!status.exists) return "create";
  return status.unlocked ? null : "unlock";
}

/** Recognises the native "vault missing / locked" errors that call for a dialog rather than an error message. */
export function vaultErrorKind(error: unknown): VaultGateMode | null {
  const text = String(error);
  if (text.includes("portable vault has not been created")) return "create";
  if (text.includes("portable vault is locked")) return "unlock";
  return null;
}

export function passphraseProblem(passphrase: string, confirmation: string | null): "empty" | "tooShort" | "mismatch" | null {
  if (passphrase.length === 0) return "empty";
  if ([...passphrase].length < MIN_PASSPHRASE_CHARS) return "tooShort";
  if (confirmation !== null && passphrase !== confirmation) return "mismatch";
  return null;
}

export function shouldReportActivity(lastReportedMs: number | null, nowMs: number): boolean {
  return lastReportedMs === null || nowMs < lastReportedMs || nowMs - lastReportedMs >= ACTIVITY_INTERVAL_MS;
}

export function isValidAutoLockMinutes(value: unknown): value is number {
  return typeof value === "number" && (AUTO_LOCK_CHOICES as readonly number[]).includes(value);
}

type SessionAuth = { kind: string; credentialRef?: string | null; keyRef?: string };
type SessionLike = { auth: SessionAuth; username?: string | null; jump_host_profiles?: Array<{ username?: string; auth?: SessionAuth }>; remote_desktop_profile?: { gateway?: { username?: string; credential_ref?: string } | null } | null };

export const VAULT_PREFIX = "vault:";

/** Entry name of a `vault:<reference>` value, or null for a plain value. */
export function vaultReference(value: string | null | undefined): string | null {
  const text = value?.trim();
  return text?.startsWith(VAULT_PREFIX) ? text.slice(VAULT_PREFIX.length).trim() : null;
}

export function isValidVaultReference(reference: string): boolean {
  return /^[A-Za-z0-9._-]{1,128}$/.test(reference);
}

/** Only these entries can be read as user names, and they accept nothing else (enforced natively). */
export const USERNAME_ENTRY_PREFIX = "user-";

export function isUsernameEntry(reference: string): boolean {
  return isValidVaultReference(reference) && reference.startsWith(USERNAME_ENTRY_PREFIX);
}

/** Vault entries that the sessions use as user names. */
export function usernameRefs(sessions: SessionLike[]): string[] {
  const values = sessions.flatMap((session) => [session.username, session.remote_desktop_profile?.gateway?.username, ...(session.jump_host_profiles ?? []).map((jump) => jump.username)]);
  return [...new Set(values.map(vaultReference).filter((reference): reference is string => !!reference))].sort();
}

/** Names of the credential references a session points to (never values). */
export function sessionCredentialRefs(session: SessionLike): string[] {
  const found: string[] = [];
  const add = (reference: string | null | undefined) => {
    const id = reference?.trim();
    if (id && !found.includes(id)) found.push(id);
  };
  const { auth } = session;
  if (auth.kind === "password" || auth.kind === "keyboardInteractive" || auth.kind === "privateKey") add(auth.credentialRef);
  if (auth.kind === "privateKey" && auth.keyRef?.trim().startsWith("vault:")) add(auth.keyRef.trim().slice("vault:".length));
  add(session.remote_desktop_profile?.gateway?.credential_ref);
  for (const reference of usernameRefs([session])) add(reference);
  return found;
}

export function allCredentialRefs(sessions: SessionLike[]): string[] {
  return [...new Set(sessions.flatMap(sessionCredentialRefs))];
}

export type MigrationReport = { migrated: string[]; skipped: string[]; failed: { id: string; reason: string }[] };

export function migrationSummary(report: MigrationReport): { migrated: number; skipped: number; failed: number } {
  return { migrated: report.migrated.length, skipped: report.skipped.length, failed: report.failed.length };
}

/**
 * The automatic offer is a discreet notice, never a modal that appears by itself and swallows the next
 * click: this is the number of secrets to announce (0 = show nothing).
 */
export function migrationHintCount(pending: string[] | null, dismissed: boolean): number {
  return dismissed || !pending ? 0 : pending.length;
}

/** Migration is offered automatically only when the vault is the backend, unlocked, and something is pending. */
export function shouldOfferMigration(backend: SecretBackendChoice, status: VaultStatus | null, pendingCount: number, alreadyOffered: boolean): boolean {
  return backend === "portable" && !!status?.unlocked && pendingCount > 0 && !alreadyOffered;
}

import assert from "node:assert/strict";
import console from "node:console";
import {
  migrationHintCount, ACTIVITY_INTERVAL_MS, AUTO_LOCK_CHOICES, allCredentialRefs, isValidAutoLockMinutes, migrationSummary, neededVaultAction,
  passphraseProblem, sessionCredentialRefs, shouldOfferMigration, shouldReportActivity, startupVaultAction, vaultErrorKind,
} from "../src/vault-gate.ts";

const status = (exists, unlocked) => ({ enabled: true, exists, unlocked, path: "/x/vault.bin" });

// First launch: no vault -> offer to create it. Existing and locked -> offer to unlock. Ready -> nothing.
assert.equal(startupVaultAction(status(false, false), "portable"), "create");
assert.equal(startupVaultAction(status(true, false), "portable"), "unlock");
assert.equal(startupVaultAction(status(true, true), "portable"), null);
assert.equal(startupVaultAction(null, "portable"), null, "status not loaded yet");
// Advanced keyring backend: no vault dialog at start-up.
assert.equal(startupVaultAction(status(false, false), "platform"), null);
// "Later" does not prevent the dialog when a secret needs the vault.
assert.equal(neededVaultAction(status(false, false)), "create");
assert.equal(neededVaultAction(status(true, false)), "unlock");
assert.equal(neededVaultAction(status(true, true)), null);

// Native errors that call for a dialog.
assert.equal(vaultErrorKind("portable vault has not been created"), "create");
assert.equal(vaultErrorKind(new Error("portable vault is locked")), "unlock");
assert.equal(vaultErrorKind("The server denied file access"), null);

// Passphrase: 12 characters (not bytes), confirmation must match.
assert.equal(passphraseProblem("", ""), "empty");
assert.equal(passphraseProblem("short one", "short one"), "tooShort");
assert.equal(passphraseProblem("éééééééééééé", "éééééééééééé"), null, "12 accented characters are enough");
assert.equal(passphraseProblem("a long enough passphrase", "a long enough passphrasX"), "mismatch");
assert.equal(passphraseProblem("a long enough passphrase", null), null, "unlock has no confirmation");

// Activity is reported at most every 10 seconds; a clock going back reports again.
assert.equal(shouldReportActivity(null, 1000), true);
assert.equal(shouldReportActivity(1000, 1000 + ACTIVITY_INTERVAL_MS - 1), false);
assert.equal(shouldReportActivity(1000, 1000 + ACTIVITY_INTERVAL_MS), true);
assert.equal(shouldReportActivity(5000, 1000), true);

// Auto-lock choices: 5, 15, 30, 60 and never (0).
assert.deepEqual([...AUTO_LOCK_CHOICES].sort((a, b) => a - b), [0, 5, 15, 30, 60]);
assert.equal(isValidAutoLockMinutes(15), true);
assert.equal(isValidAutoLockMinutes(0), true);
assert.equal(isValidAutoLockMinutes(7), false);

// References used by sessions: names only, no duplicates.
const sessions = [
  { auth: { kind: "password", credentialRef: "web-pw" } },
  { auth: { kind: "privateKey", keyRef: "vault:deploy-key", credentialRef: "deploy-pass" } },
  { auth: { kind: "privateKey", keyRef: "~/.ssh/id_ed25519", credentialRef: null } },
  { auth: { kind: "agent" }, remote_desktop_profile: { gateway: { credential_ref: "gw-pw" } } },
  { auth: { kind: "password", credentialRef: "web-pw" } },
];
assert.deepEqual(sessionCredentialRefs(sessions[1]), ["deploy-pass", "deploy-key"]);
assert.deepEqual(allCredentialRefs(sessions), ["web-pw", "deploy-pass", "deploy-key", "gw-pw"]);

// Migration is offered once, only for the vault backend, unlocked, with something to migrate.
assert.equal(shouldOfferMigration("portable", status(true, true), 2, false), true);
assert.equal(shouldOfferMigration("portable", status(true, true), 0, false), false);
assert.equal(shouldOfferMigration("portable", status(true, false), 2, false), false);
assert.equal(shouldOfferMigration("portable", status(true, true), 2, true), false);
assert.equal(shouldOfferMigration("platform", status(true, true), 2, false), false);
assert.deepEqual(migrationSummary({ migrated: ["a", "b"], skipped: ["c"], failed: [{ id: "d", reason: "verifyFailed" }] }), { migrated: 2, skipped: 1, failed: 1 });

// The automatic offer is a notice: how many secrets it announces, nothing once dismissed or when none.
assert.equal(migrationHintCount(["a", "b"], false), 2);
assert.equal(migrationHintCount(["a", "b"], true), 0);
assert.equal(migrationHintCount([], false), 0);
assert.equal(migrationHintCount(null, false), 0);

console.log("vault gate tests passed");

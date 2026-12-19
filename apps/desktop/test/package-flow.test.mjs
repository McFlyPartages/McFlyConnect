import assert from "node:assert/strict";
import console from "node:console";
import {
  MIN_PACKAGE_PASSWORD_LENGTH, buildResolutions, conflictGroups, errorText, exportResultMessage, importResultMessage,
  referenceList, uniformChoices, validateExportPassword, validateNewVaultPassphrase, vaultFollowUp,
} from "../src/package-flow.ts";

// Export password: long enough and confirmed.
assert.equal(MIN_PACKAGE_PASSWORD_LENGTH, 12);
assert.equal(validateExportPassword("longenough12", "longenough12"), null);
assert.match(validateExportPassword("elevenchars", "elevenchars"), /at least 12/);
assert.match(validateExportPassword("short", "short"), new RegExp(`at least ${MIN_PACKAGE_PASSWORD_LENGTH}`));
assert.match(validateExportPassword("longenough12", "different123"), /do not match/);
assert.match(validateExportPassword("", ""), /at least/);

const conflicts = [
  { key: "session:1", kind: "session", label: "Lab/web", detail: "same id" },
  { key: "settings", kind: "settings", label: "Application settings", detail: "differ" },
  { key: "credential:portable:k", kind: "credential", label: "k", detail: "vault" },
  { key: "session:2", kind: "session", label: "db", detail: "same name" },
];

// Resolutions never overwrite unless the user said so.
assert.deepEqual(buildResolutions(conflicts, {}), { default: "keep", overrides: {} });
assert.deepEqual(buildResolutions(conflicts, { "session:1": "replace", settings: "keep" }), { default: "keep", overrides: { "session:1": "replace" } });
assert.deepEqual(buildResolutions(conflicts, uniformChoices(conflicts, "replace")).overrides, uniformChoices(conflicts, "replace"));
assert.deepEqual(buildResolutions([], { ghost: "replace" }), { default: "keep", overrides: {} });

// Grouping keeps a stable order and drops empty groups.
assert.deepEqual(conflictGroups(conflicts).map((group) => [group.title, group.items.length]), [["Sessions", 2], ["Settings", 1], ["Secrets", 1]]);
assert.deepEqual(conflictGroups([conflicts[2]]).map((group) => group.kind), ["credential"]);

// Messages.
assert.match(exportResultMessage({ saved: true, sessions: 1, credentials: 2 }), /1 session and 2 secrets/);
const none = { sessionsAdded: 0, sessionsReplaced: 0, sessionsKept: 0, sectionsAdded: 0, settingsReplaced: false, credentialsWritten: 0, credentialsKept: 0, snippetsAdded: 0, snippetsReplaced: 0, snippetsKept: 0, macrosAdded: 0, macrosReplaced: 0, macrosKept: 0 };
assert.equal(importResultMessage(none), "Package imported: nothing needed to change.");
assert.equal(importResultMessage({ ...none, sessionsAdded: 2, sectionsAdded: 1, credentialsWritten: 1, settingsReplaced: true }),
  "Package imported: 2 sessions added, 1 section added, settings replaced, 1 secret stored.");

assert.equal(importResultMessage({ ...none, snippetsAdded: 2, snippetsReplaced: 1, macrosAdded: 1 }), "Package imported: 3 snippets imported, 1 macro imported.");
assert.deepEqual(conflictGroups([{ key: "snippet:1", kind: "snippet", label: "df", detail: "" }, { key: "macro:1", kind: "macro", label: "m", detail: "" }]).map((group) => group.title), ["Snippets", "Macros"]);

// The native side signals vault follow-ups with fixed codes.
assert.equal(vaultFollowUp("VAULT_LOCKED"), "locked");
assert.equal(vaultFollowUp(new Error("VAULT_MISSING")), "missing");
assert.equal(vaultFollowUp("Wrong password"), null);
assert.equal(errorText(new Error("boom")), "boom");

// New vault passphrase (created from the import dialog): same minimum as the native side, confirmed.
assert.equal(validateNewVaultPassphrase("a-long-enough-phrase", "a-long-enough-phrase"), null);
assert.match(validateNewVaultPassphrase("elevenchars", "elevenchars"), /at least 12/);
assert.match(validateNewVaultPassphrase("", ""), /at least 12/);
assert.match(validateNewVaultPassphrase("a-long-enough-phrase", "another-long-phrase"), /do not match/);

// Import without secrets: the end message lists the references left out, never values.
const skipped = importResultMessage({ ...none, sessionsAdded: 3, skippedSecrets: ["homelab_anthony_key", "homelab_anthony_pp"] });
assert.equal(skipped, "Package imported: 3 sessions added. 2 secrets were not imported (vault not available). Define them in Credential vault: homelab_anthony_key, homelab_anthony_pp.");
assert.match(importResultMessage({ ...none, sessionsAdded: 1, skippedSecrets: ["k"] }), /1 secret was not imported/);
assert.equal(importResultMessage({ ...none, sessionsAdded: 1, skippedSecrets: [] }), "Package imported: 1 session added.");
assert.equal(importResultMessage({ ...none, sessionsAdded: 1 }), "Package imported: 1 session added.", "older results without the field still work");
assert.equal(referenceList(["a", "b"]), "a, b");
const many = Array.from({ length: 13 }, (_, index) => `ref${index}`);
assert.match(referenceList(many), /^ref0, .*ref9 and 3 more$/);

console.log("package-flow tests passed");

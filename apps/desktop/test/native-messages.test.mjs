import assert from "node:assert/strict";
import console from "node:console";
import { nativeError, nativeText, stateText } from "../src/native-messages.ts";
import { setLanguage } from "../src/i18n.ts";

setLanguage("en");
assert.equal(nativeText("Application settings"), "Application settings");
setLanguage("fr");
assert.equal(nativeText("A session with the same identifier already exists"), "Une session avec le même identifiant existe déjà");
assert.equal(nativeText("Application settings"), "Réglages de l’application");
assert.equal(nativeText("The imported settings differ from the current ones"), "Les réglages importés diffèrent des réglages actuels");
// Placeholders are carried over; unknown texts and names are left alone.
assert.match(nativeError(new Error("SSH host key rejected. Observed fingerprint SHA256:abc. Verify the server's key before retrying.")), /SHA256:abc/);
assert.notEqual(nativeError("SSH host key rejected. Observed fingerprint SHA256:abc. Verify the server's key before retrying."), "SSH host key rejected. Observed fingerprint SHA256:abc. Verify the server's key before retrying.");
assert.match(nativeText("SSH host key rejected for jump host [bastion]:2222. Observed fingerprint SHA256:x. Verify the jump host's key before retrying."), /\[bastion\]:2222/);
assert.equal(nativeText("web-01 / prod"), "web-01 / prod");
assert.equal(nativeText("Some unknown failure"), "Some unknown failure");
assert.equal(nativeError("Error: approval declined"), "approbation refusée");
assert.equal(stateText("completed"), "terminé");
assert.equal(stateText("unheard-of"), "unheard-of");
setLanguage("en");
assert.equal(stateText("queued"), "queued");
console.log("native-messages tests passed");

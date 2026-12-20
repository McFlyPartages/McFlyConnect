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
// Refused SFTP request wrapped by the SSH manager: a known reason is shown alone, without the wrapper.
assert.equal(
  nativeError("invalid SSH request: The server denied file access. Check your account's permissions on the remote path."),
  "Le serveur a refusé l’accès au fichier. Vérifiez les droits de votre compte sur le chemin distant.",
);
assert.equal(
  nativeError("invalid SSH request: SFTP could not find the path. Refresh the directory and check the file or folder name."),
  "SFTP n’a pas trouvé le chemin. Actualisez le dossier et vérifiez le nom du fichier ou du dossier.",
);
assert.match(nativeError("invalid SSH request: The SFTP connection was lost. Reconnect SSH before trying again."), /^La connexion SFTP a été perdue/);
// An unknown reason keeps its (translated) label.
assert.equal(nativeError("invalid SSH request: something unknown"), "requête SSH invalide\u00a0: something unknown");
setLanguage("en");
assert.equal(nativeError("invalid SSH request: The server denied file access. Check your account's permissions on the remote path."), "The server denied file access. Check your account's permissions on the remote path.");
assert.equal(nativeError("invalid SSH request: something unknown"), "invalid SSH request: something unknown");
setLanguage("fr");
assert.equal(nativeError("portable vault is locked"), "le coffre est verrouillé");
assert.equal(nativeError("portable vault has not been created"), "le coffre n’a pas encore été créé");
assert.equal(nativeError("portable vault passphrase is incorrect or the file is corrupt"), "La phrase secrète du coffre est incorrecte, ou le fichier du coffre est corrompu.");
setLanguage("en");
assert.equal(nativeError("portable vault passphrase is incorrect or the file is corrupt"), "The vault passphrase is incorrect, or the vault file is corrupted.");
assert.equal(stateText("queued"), "queued");
console.log("native-messages tests passed");

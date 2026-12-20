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
// Refused SFTP request wrapped by the SSH manager: the whole sentence is translated.
assert.equal(
  nativeError("invalid SSH request: The server denied file access. Check your account's permissions on the remote path."),
  "requête SSH invalide\u00a0: Le serveur a refusé l’accès au fichier. Vérifiez les droits de votre compte sur le chemin distant.",
);
assert.equal(
  nativeError("invalid SSH request: SFTP could not find the path. Refresh the directory and check the file or folder name."),
  "requête SSH invalide\u00a0: SFTP n’a pas trouvé le chemin. Actualisez le dossier et vérifiez le nom du fichier ou du dossier.",
);
assert.match(nativeError("invalid SSH request: The SFTP connection was lost. Reconnect SSH before trying again."), /connexion SFTP a été perdue/);
assert.equal(nativeError("invalid SSH request: something unknown"), "requête SSH invalide\u00a0: something unknown");
setLanguage("en");
assert.equal(nativeError("invalid SSH request: The server denied file access. Check your account's permissions on the remote path."), "invalid SSH request: The server denied file access. Check your account's permissions on the remote path.");
setLanguage("fr");
assert.equal(nativeError("portable vault is locked"), "le coffre est verrouillé");
assert.equal(nativeError("portable vault has not been created"), "le coffre n’a pas encore été créé");
assert.equal(nativeError("portable vault passphrase is incorrect or the file is corrupt"), "La phrase secrète du coffre est incorrecte, ou le fichier du coffre est corrompu.");
setLanguage("en");
assert.equal(nativeError("portable vault passphrase is incorrect or the file is corrupt"), "The vault passphrase is incorrect, or the vault file is corrupted.");
assert.equal(stateText("queued"), "queued");
console.log("native-messages tests passed");

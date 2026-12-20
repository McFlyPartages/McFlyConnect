// Texts produced by the native side (Rust) or by internal checks, shown to the user as they come.
// Each rule is the exact English text with `{name}` placeholders; a matching message is translated
// through the catalogue, anything else is returned unchanged (names, paths, unknown errors).
// To be replaced by error codes once the native side sends them.

import { msg, t, type MessageKey } from "./i18n.ts";

type Rule = { pattern: RegExp; key: MessageKey; names: string[] };

function escapeRegExp(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

function rule(key: MessageKey): Rule {
  const names: string[] = [];
  let source = "";
  let index = 0;
  for (const match of key.matchAll(/\{(\w+)\}/g)) {
    source += escapeRegExp(key.slice(index, match.index)) + "([\\s\\S]+?)";
    names.push(match[1]);
    index = match.index + match[0].length;
  }
  source += escapeRegExp(key.slice(index));
  return { pattern: new RegExp(`^${source}$`), key, names };
}

const RULES: Rule[] = [
  msg("A session with the same identifier already exists"),
  msg("A different session with the same name already exists in this folder"),
  msg("Application settings"),
  msg("The imported settings differ from the current ones"),
  msg("Entry of the encrypted vault"),
  msg("Entry of the system keyring"),
  msg("An entry with the same identifier already exists"),
  msg("A different entry with the same name already exists"),
  msg("portable vault passphrase cannot be empty"),
  msg("passphrase is too short: use at least {min} characters"),
  msg("portable vault already exists"),
  msg("The two passphrases do not match."),
  msg("A vault already exists on this computer: unlock it instead."),
  msg("portable vault state is unavailable"),
  msg("portable vault format is invalid"),
  msg("package format is invalid: {detail}"),
  msg("package was written by a newer version (format {version})"),
  msg("the package content is not valid: {detail}"),
  msg("the package uses an unsupported content version ({version})"),
  msg("the merged settings are not valid: {detail}"),
  msg("native credential store error"),
  msg("SSH host and username are required"),
  msg("SSH host key rejected. Observed fingerprint {fingerprint}. Verify the server's key before retrying."),
  msg("SSH host key rejected for jump host [{host}]:{port}. Observed fingerprint {fingerprint}. Verify the jump host's key before retrying."),
  msg("The server rejected SSH authentication. Check the username and selected credentials."),
  msg("SSH agent authentication failed. Check that the agent is running and has the right key."),
  msg("SSH authentication was cancelled"),
  msg("The SSH operation timed out. Check that the server is reachable and try again."),
  msg("SSH could not resolve the host. Check the hostname or IP address."),
  msg("The SSH connection was refused. Check the port and that the server is running SSH."),
  msg("The SSH host is unreachable. Check your network connection and any required VPN."),
  msg("The SSH network connection failed. Check the network and try again."),
  msg("The SSH key is encrypted. Add its passphrase to the vault and select it for this profile."),
  msg("The SSH key file was not found. Select the key's current location."),
  msg("McFlyConnect could not read the SSH key file. Check its local read permissions."),
  msg("McFlyConnect cannot read this {type} key file. Convert a copy with ssh-keygen -p, or select another key."),
  msg("The SSH server refused to forward this connection. Check that it allows TCP forwarding to this target."),
  msg("The SSH server could not reach the target. Check the target host and port from that server."),
  msg("SFTP could not find the path. Refresh the directory and check the file or folder name."),
  msg("The SFTP operation failed. Check the remote path, permissions and available space."),
  msg("The server denied file access. Check your account's permissions on the remote path."),
  msg("The SFTP connection was lost. Reconnect SSH before trying again."),
  msg("invalid SSH request: {detail}"),
  msg("portable vault is locked"),
  msg("portable vault has not been created"),
  msg("SFTP transfer cancelled"),
  msg("The local destination is out of space. Free some space or choose another folder."),
  msg("The local file could not be accessed. Check its permissions or choose another location."),
  msg("The local file operation failed. Check the file and destination before retrying."),
  msg("terminal target no longer exists"),
  msg("terminal is not ready; input was not sent"),
  msg("broadcast text input is not available for remote desktop sessions"),
  msg("terminal changed or closed; queued input was not sent"),
  msg("paste targets changed; queued input was not sent"),
  msg("a selected terminal changed or closed during the macro; this action was not sent"),
  msg("approval declined"),
  msg("workspace target no longer exists"),
  msg("saved session target no longer exists"),
  msg("The remote desktop sent an invalid framebuffer."),
  msg("The remote desktop sent an invalid framebuffer generation."),
].map(rule);

/** Backend texts that read better rephrased (capitalised, wording for the user): backend text -> catalogue key. */
const ALIASES: Array<[string, MessageKey]> = [
  ["portable vault passphrase is incorrect or the file is corrupt", msg("The vault passphrase is incorrect, or the vault file is corrupted.")],
];

function isKnownMessage(text: string): boolean {
  return ALIASES.some(([source]) => source === text) || RULES.some((entry) => entry.pattern.test(text));
}

/** Translates a known native message; other texts come back unchanged. */
export function nativeText(text: string): string {
  const trimmed = text.trim();
  for (const [source, key] of ALIASES) if (trimmed === source) return t(key);
  // A request refused by the SSH manager wraps the (already translatable) reason of the SFTP layer.
  // When the reason is a known message, it says everything: the wrapper is dropped. Otherwise the
  // wrapper is kept (translated) so that an unknown detail is still labelled.
  const wrapped = /^invalid SSH request: ([\s\S]+)$/.exec(trimmed);
  if (wrapped) {
    const detail = wrapped[1].trim();
    return isKnownMessage(detail) ? nativeText(detail) : t("invalid SSH request: {detail}", { detail });
  }
  for (const entry of RULES) {
    const match = entry.pattern.exec(trimmed);
    if (match) return t(entry.key, Object.fromEntries(entry.names.map((name, index) => [name, match[index + 1]])));
  }
  return text;
}

/** Error (Error object, string…) as text for the user, translated when known. */
export function nativeError(error: unknown): string {
  return nativeText(String(error).replace(/^Error:\s*/, ""));
}

/** Status words of transfers, tunnels, terminals and group connections. */
export function stateText(state: string): string {
  switch (state) {
    case "queued": return t("queued");
    case "preparing": return t("preparing");
    case "running": return t("running");
    case "paused": return t("paused");
    case "cancelling": return t("cancelling");
    case "cancelled": return t("cancelled");
    case "completed": return t("completed");
    case "failed": return t("failed");
    case "listening": return t("listening");
    case "stopping": return t("stopping");
    case "stopped": return t("stopped");
    case "connecting": return t("connecting");
    case "connected": return t("connected");
    case "new server": return t("new server");
    case "disconnected": return t("disconnected");
    case "reconnecting": return t("reconnecting");
    case "starting": return t("starting");
    case "closed": return t("closed");
    case "error": return t("error");
    default: return state;
  }
}

// Connections launched without being saved: kept so they can be launched again.
// Only an explicit list of non-secret fields is copied: never a password, a typed
// response, key text, an environment or a startup command.
import { readUiPref, writeUiPref } from "./workspace-layout.ts";

export const MAX_RECENT_CONNECTIONS = 15;

export type RecentKind = "ssh" | "telnet" | "serial" | "desktop";
export type RecentConnection = { id: string; kind: RecentKind; label: string; protocol: string; request: Record<string, unknown>; at: number };

type Bag = Record<string, unknown>;
const isBag = (value: unknown): value is Bag => !!value && typeof value === "object" && !Array.isArray(value);
const pick = (source: Bag, keys: string[]): Bag => Object.fromEntries(keys.filter((key) => source[key] !== undefined && source[key] !== null).map((key) => [key, source[key]]));
/** A value that may carry credentials (URL user info) or key material is refused. */
const unsafe = (value: unknown) => typeof value === "string" && (value.includes("://") || value.includes("PRIVATE KEY") || /[\r\n]/.test(value));

function cleanAuth(auth: unknown): Bag {
  if (!isBag(auth)) return { method: "agent" };
  return pick(auth, ["method", "credentialId", "passphraseCredentialId", "path"]);
}

function cleanHop(hop: Bag): Bag {
  return { ...pick(hop, ["host", "port", "username", "knownHostsPath", "pinnedFingerprint", "serverAliveInterval"]), auth: cleanAuth(hop.auth) };
}

const FIELDS: Record<RecentKind, string[]> = {
  ssh: ["host", "port", "username", "knownHostsPath", "pinnedFingerprint", "x11", "serverAliveInterval", "startupDirectory", "cols", "rows"],
  telnet: ["host", "port", "terminal", "encoding", "columns", "rows"],
  serial: ["device", "baudRate", "dataBits", "stopBits", "parity", "flowControl", "lineEnding"],
  desktop: ["protocol", "host", "port", "username", "domain", "gatewayEndpoint", "gatewayUsername", "gatewayCredentialId", "credentialId", "pinnedCertSha256", "width", "height", "colorDepth", "audioEnabled", "clipboardEnabled", "vncQuality", "allowInsecureVnc", "reconnectEnabled", "reconnectAttempts"],
};

/** The persistable form of a request, or null when it must not be written at all. */
export function sanitizeRequest(kind: RecentKind, request: object): Bag | null {
  const source = request as Bag;
  const clean = pick(source, FIELDS[kind]);
  if (kind === "ssh") {
    clean.auth = cleanAuth(source.auth);
    if (Array.isArray(source.jumpHosts)) clean.jumpHosts = source.jumpHosts.filter(isBag).map(cleanHop);
  }
  const hops = [clean, ...((clean.jumpHosts as Bag[] | undefined) ?? [])];
  for (const hop of hops) {
    const auth = isBag(hop.auth) ? hop.auth : {};
    if ([hop.host, hop.username, hop.device, hop.gatewayEndpoint, hop.gatewayUsername, auth.path, auth.credentialId, auth.passphraseCredentialId].some(unsafe)) return null;
    // "user:password@host" must never be stored.
    if (typeof hop.host === "string" && hop.host.includes("@")) return null;
  }
  return clean;
}

function describe(kind: RecentKind, request: Bag): { label: string; protocol: string } {
  if (kind === "serial") return { protocol: "SERIAL", label: `${String(request.device)} · ${String(request.baudRate)}` };
  const protocol = kind === "desktop" ? String(request.protocol).toUpperCase() : kind.toUpperCase();
  const username = typeof request.username === "string" && request.username && !request.username.startsWith("vault:") ? `${request.username}@` : "";
  return { protocol, label: `${username}${String(request.host)}:${String(request.port)}` };
}

export function addRecent(list: RecentConnection[], kind: RecentKind, request: object, now = Date.now()): RecentConnection[] {
  const clean = sanitizeRequest(kind, request);
  if (!clean) return list;
  const entry: RecentConnection = { id: `${now}-${Math.random().toString(36).slice(2, 8)}`, kind, request: clean, at: now, ...describe(kind, clean) };
  return [entry, ...list.filter((other) => other.protocol !== entry.protocol || other.label !== entry.label)].slice(0, MAX_RECENT_CONNECTIONS);
}

export function parseRecents(raw: string | null): RecentConnection[] {
  let value: unknown;
  try { value = JSON.parse(raw ?? "[]"); } catch { return []; }
  if (!Array.isArray(value)) return [];
  return value.flatMap((item): RecentConnection[] => {
    if (!isBag(item) || typeof item.id !== "string" || !isBag(item.request) || !Object.hasOwn(FIELDS, String(item.kind))) return [];
    const kind = item.kind as RecentKind;
    const request = sanitizeRequest(kind, item.request);
    return request ? [{ id: item.id, kind, request, at: Number(item.at) || 0, ...describe(kind, request) }] : [];
  }).slice(0, MAX_RECENT_CONNECTIONS);
}

export const loadRecents = () => parseRecents(readUiPref("recentConnections"));
export const storeRecents = (list: RecentConnection[]) => writeUiPref("recentConnections", JSON.stringify(list));

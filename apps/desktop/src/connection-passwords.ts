// Passwords missing from a request are asked when connecting. They are added to a
// copy used for that one connection, and never stored.

export type Ask = (who: string, optional: boolean) => Promise<string | null>;
/** True when the vault holds the reference; unknown answers count as present. */
export type Present = (credentialId: string) => Promise<boolean>;

type SshAuth = { method: string; credentialId?: string; password?: string };
type SshHop = { host: string; port: number; username: string; auth: SshAuth };

const stored = async (reference: string | undefined, present: Present) => !!reference?.trim() && await present(reference.trim());

/** Null when the user cancels. Jump hosts are asked first, in connection order. */
export async function withSshPasswords<R extends SshHop & { jumpHosts?: SshHop[] }>(request: R, ask: Ask, present: Present): Promise<R | null> {
  const copy = structuredClone(request);
  for (const hop of [...(copy.jumpHosts ?? []), copy]) {
    if (hop.auth.method !== "password" || hop.auth.password || await stored(hop.auth.credentialId, present)) continue;
    const typed = await ask(`${hop.username}@${hop.host}`, false);
    if (!typed) return null;
    hop.auth = { ...hop.auth, password: typed };
  }
  return copy;
}

/** The same request without any typed password (for tabs that are reopened later). */
export function withoutSshPasswords<R extends SshHop & { jumpHosts?: SshHop[] }>(request: R): R {
  const copy = structuredClone(request);
  for (const hop of [...(copy.jumpHosts ?? []), copy]) delete hop.auth.password;
  return copy;
}

type Desktop = {
  protocol: string; host: string; username: string;
  credentialId?: string; password?: string;
  gatewayEndpoint?: string; gatewayUsername?: string; gatewayCredentialId?: string; gatewayPassword?: string;
};

export async function withDesktopPasswords<R extends Desktop>(request: R, ask: Ask, present: Present): Promise<R | null> {
  const copy = { ...request };
  if (copy.protocol === "rdp" && copy.gatewayEndpoint && !copy.gatewayPassword && !await stored(copy.gatewayCredentialId, present)) {
    const typed = await ask(`${copy.gatewayUsername ?? ""}@${copy.gatewayEndpoint}`, false);
    if (!typed) return null;
    copy.gatewayPassword = typed;
  }
  if (!copy.password && !await stored(copy.credentialId, present)) {
    // VNC servers may need no password at all: an empty answer is accepted.
    const optional = copy.protocol === "vnc";
    const typed = await ask(copy.username ? `${copy.username}@${copy.host}` : copy.host, optional);
    if (typed === null || (!typed && !optional)) return null;
    if (typed) copy.password = typed;
    else delete copy.credentialId;
  }
  return copy;
}

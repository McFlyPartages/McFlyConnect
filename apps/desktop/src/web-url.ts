// Address of a "Web" session. Same rules as `parse_web_url` on the Rust side (web.rs).

export type WebAddress = {
  scheme: "http" | "https";
  host: string;
  port: number;
  /** Path, query and fragment, starting with `/`. */
  path: string;
};

/** `null` when the text is not an http(s) address without credentials. A missing scheme means https. */
export function parseWebUrl(value: string): WebAddress | null {
  const input = value.trim();
  if (!input || /\s/.test(input)) return null;
  let url: URL;
  try {
    url = new URL(input.includes("://") ? input : `https://${input}`);
  } catch {
    return null;
  }
  if ((url.protocol !== "http:" && url.protocol !== "https:") || url.username || url.password) return null;
  const scheme = url.protocol === "http:" ? "http" : "https";
  const host = url.hostname.replace(/^\[|\]$/g, "");
  const port = url.port ? Number(url.port) : scheme === "http" ? 80 : 443;
  if (!host || host.endsWith(".localhost") || port < 1) return null;
  return { scheme, host, port, path: `${url.pathname}${url.search}${url.hash}` };
}

export function formatWebUrl(scheme: "http" | "https", host: string, port: number, path: string): string {
  const authority = host.includes(":") ? `[${host}]` : host;
  const suffix = port === (scheme === "http" ? 80 : 443) ? "" : `:${port}`;
  return `${scheme}://${authority}${suffix}${path === "/" ? "" : path}`;
}

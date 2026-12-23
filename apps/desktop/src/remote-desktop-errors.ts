import { msg, tText } from "./i18n.ts";

export const REMOTE_DESKTOP_FALLBACK_ERROR = msg("The remote desktop helper stopped unexpectedly.");

/** True for a literal IPv4 or IPv6 address, with or without brackets. */
export function isIpAddress(host: string): boolean {
  const value = host.trim().replace(/^\[|\]$/g, "");
  return /^(\d{1,3}\.){3}\d{1,3}$/.test(value) || (value.includes(":") && /^[0-9a-fA-F:.]+(%[\w.-]+)?$/.test(value));
}

/** Keep an actionable native diagnostic when a terminal state arrives after it. */
export function preserveRemoteDesktopError(
  current: string | null,
  fallback = REMOTE_DESKTOP_FALLBACK_ERROR,
): string {
  return current ?? tText(fallback);
}

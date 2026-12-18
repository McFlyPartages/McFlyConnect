import { defaultServiceIconId, isServiceIconId } from "./service-icon-ids";

// Vite turns every bundled SVG into a URL (inlined as a data URI when small, which the CSP allows).
const bundled = import.meta.glob("./assets/service-icons/*/*.svg", { eager: true, query: "?url", import: "default" }) as Record<string, string>;
const urlById = new Map<string, string>(
  Object.entries(bundled).map(([path, url]) => [path.replace("./assets/service-icons/", "").replace(/\.svg$/, ""), url]),
);

/** URL of the icon to show: the session's own icon, else the protocol default, else `null`. */
export function serviceIconUrl(id: string | null | undefined, protocol?: string): string | null {
  const key = isServiceIconId(id) ? id : defaultServiceIconId(protocol ?? "");
  return key ? urlById.get(key) ?? null : null;
}

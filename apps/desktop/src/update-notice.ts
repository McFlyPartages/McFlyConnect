// Update notice: pure logic, no network. The native side asks GitHub (see src-tauri/src/updates.rs) and
// answers with a validated version number; this module only decides what the interface shows.

export type UpdateCheckResult =
  | { status: "upToDate"; current: string }
  | { status: "available"; current: string; latest: string; url: string; published?: string | null; prerelease?: boolean; ignored: boolean };

export type UpdateOffer = { latest: string; url: string; published: string | null; prerelease: boolean };

export type UpdateErrorKind = "offline" | "timeout" | "rateLimited" | "invalid" | "failed";

const RELEASE_PAGE = /^https:\/\/github\.com\/McFlyPartages\/McFlyConnect\/releases\/tag\/[0-9A-Za-z.+-]{1,64}$/;
const VERSION = /^[0-9A-Za-z.+-]{1,64}$/;

/** Last line of defence: only the project's own release pages are ever offered. */
export function isReleasePageUrl(url: unknown): url is string {
  return typeof url === "string" && RELEASE_PAGE.test(url);
}

/**
 * What the banner shows for an answer of the native side: nothing when there is no newer release,
 * when the user ignored that version, or when the answer is not what was expected.
 */
export function bannerOffer(result: UpdateCheckResult | null | undefined, ignoredHere: string | null = null): UpdateOffer | null {
  if (!result || result.status !== "available" || result.ignored) return null;
  if (!isReleasePageUrl(result.url) || typeof result.latest !== "string" || !VERSION.test(result.latest)) return null;
  if (ignoredHere === result.latest) return null;
  const published = typeof result.published === "string" && /^\d{4}-\d{2}-\d{2}$/.test(result.published) ? result.published : null;
  return { latest: result.latest, url: result.url, published, prerelease: result.prerelease === true };
}

/** Groups the error codes of the native side into the messages the interface has. */
export function updateErrorKind(code: unknown): UpdateErrorKind {
  switch (code) {
    case "offline": return "offline";
    case "timeout": return "timeout";
    case "rateLimited": return "rateLimited";
    case "invalidResponse":
    case "tooLarge":
    case "redirectRefused": return "invalid";
    default: return "failed";
  }
}

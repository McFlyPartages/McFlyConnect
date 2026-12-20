import assert from "node:assert/strict";
import console from "node:console";
import { bannerOffer, isReleasePageUrl, updateErrorKind } from "../src/update-notice.ts";

const url = "https://github.com/McFlyPartages/McFlyConnect/releases/tag/v0.3.1";
const available = { status: "available", current: "0.3.0", latest: "0.3.1", url, published: "2026-12-20", ignored: false };

// Banner: shown for a newer release only.
assert.deepEqual(bannerOffer(available), { latest: "0.3.1", url, published: "2026-12-20", prerelease: false });
// A pre-release is flagged so that the banner can say so; the flag is only true when the native side says so.
const beta = { ...available, latest: "2026.12.1-beta.1", url: url.replace("v0.3.1", "v2026.12.1-beta.1"), prerelease: true };
assert.deepEqual(bannerOffer(beta), { latest: "2026.12.1-beta.1", url: beta.url, published: "2026-12-20", prerelease: true });
assert.equal(bannerOffer({ ...beta, prerelease: "yes" })?.prerelease, false);
assert.equal(bannerOffer({ ...beta, ignored: true }), null, "ignoring is per version");
assert.equal(bannerOffer(beta, "2026.12.1-beta.1"), null);
assert.equal(bannerOffer(null), null);
assert.equal(bannerOffer(undefined), null);
assert.equal(bannerOffer({ status: "upToDate", current: "0.3.0" }), null);

// Ignored version: hidden (by the native side or right after the click), shown again for a newer one.
assert.equal(bannerOffer({ ...available, ignored: true }), null);
assert.equal(bannerOffer(available, "0.3.1"), null);
assert.deepEqual(bannerOffer({ ...available, latest: "0.3.2", url: url.replace("0.3.1", "0.3.2") }, "0.3.1")?.latest, "0.3.2");

// Defence in depth: nothing unexpected is displayed.
assert.equal(bannerOffer({ ...available, url: "https://evil.example/releases/tag/v0.3.1" }), null);
assert.equal(bannerOffer({ ...available, url: url + "?x=1" }), null);
assert.equal(bannerOffer({ ...available, latest: "<b>x</b>" }), null);
assert.equal(bannerOffer({ ...available, published: "<script>" })?.published, null);
for (const bad of [undefined, null, 3, "http://github.com/McFlyPartages/McFlyConnect/releases/tag/v1", "https://github.com/McFlyPartages/McFlyConnect/releases/tag/" + "a".repeat(65), "https://github.com/McFlyPartages/McFlyConnect/releases/tag/v1/../../x"]) {
  assert.equal(isReleasePageUrl(bad), false, String(bad));
}
assert.equal(isReleasePageUrl(url), true);

// Error codes.
assert.equal(updateErrorKind("offline"), "offline");
assert.equal(updateErrorKind("timeout"), "timeout");
assert.equal(updateErrorKind("rateLimited"), "rateLimited");
for (const code of ["invalidResponse", "tooLarge", "redirectRefused"]) assert.equal(updateErrorKind(code), "invalid");
for (const code of ["httpStatus", "whatever", undefined, 42]) assert.equal(updateErrorKind(code), "failed");

console.log("update-notice tests passed");

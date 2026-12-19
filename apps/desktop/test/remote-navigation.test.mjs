import assert from "node:assert/strict";
import console from "node:console";
import { isAbsoluteRemotePath, isRemoteRoot, normalizeRemotePath, remoteChildPath, remoteParentPath, resolveRemotePath } from "../src/remote-path.ts";

// Folding: `//`, `.` and `..` never reach the server; names keep spaces and accents.
assert.equal(normalizeRemotePath("/opt//workspace/"), "/opt/workspace");
assert.equal(normalizeRemotePath("/opt/./workspace/."), "/opt/workspace");
assert.equal(normalizeRemotePath("/opt/workspace/../x"), "/opt/x");
assert.equal(normalizeRemotePath("/../.."), "/");
assert.equal(normalizeRemotePath("//"), "/");
assert.equal(normalizeRemotePath("/home/élodie/Mes documents/"), "/home/élodie/Mes documents");
assert.equal(normalizeRemotePath("relative/path"), "relative/path");

// Home folder `/home/anthony`: relative paths (including the former `../../opt/workspace`) become absolute.
assert.equal(resolveRemotePath("/home/anthony", "."), "/home/anthony");
assert.equal(resolveRemotePath("/home/anthony", ".."), "/home");
assert.equal(resolveRemotePath("/home/anthony", "../../opt/workspace"), "/opt/workspace");
assert.equal(resolveRemotePath("/home/anthony", "../../../../etc"), "/etc");
assert.equal(resolveRemotePath("/home/anthony", "docs/Mes notes"), "/home/anthony/docs/Mes notes");
assert.equal(resolveRemotePath("/home/anthony", "//srv//data/"), "/srv/data");

// Going up from a folder whose listing failed only needs the path: several times, down to the root.
let path = "/opt/workspace";
const seen = [];
while (!isRemoteRoot(path)) { path = remoteParentPath(path); seen.push(path); }
assert.deepEqual(seen, ["/opt", "/"]);
assert.equal(remoteParentPath("/"), "/");
assert.equal(remoteParentPath("//"), "/");
assert.equal(remoteParentPath("/opt/workspace/./"), "/opt");
assert.equal(remoteParentPath("/home/élodie/Mes documents"), "/home/élodie");
assert.equal(remoteParentPath("/a/b/../c"), "/a");
assert.equal(isRemoteRoot("/"), true);
assert.equal(isRemoteRoot("/opt/.."), true);
assert.equal(isRemoteRoot("/opt"), false);
assert.equal(isRemoteRoot("."), false, "a relative fallback path has no known root");
assert.equal(isAbsoluteRemotePath("/x"), true);
assert.equal(isAbsoluteRemotePath("x"), false);
assert.equal(remoteChildPath("/opt/workspace", "a b"), "/opt/workspace/a b");

// The relative fallback (server could not give the home folder) keeps working as before.
assert.equal(remoteParentPath("."), "..");
assert.equal(remoteParentPath("../folder"), "..");

console.log("remote navigation tests passed");

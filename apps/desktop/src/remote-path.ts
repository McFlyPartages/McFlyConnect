export function isAbsoluteRemotePath(path: string): boolean {
  return path.startsWith("/");
}

/**
 * Lexical normalisation of an absolute remote path: `//`, `.` and `..` segments are folded here, so
 * that no `..` is ever sent to the server and `..` at the root stays at the root. Names (spaces,
 * accents) are kept as they are; symbolic links are not resolved. A relative path is returned as is.
 */
export function normalizeRemotePath(path: string): string {
  if (!isAbsoluteRemotePath(path)) return path;
  const segments: string[] = [];
  for (const segment of path.split("/")) {
    if (segment === "" || segment === ".") continue;
    if (segment === "..") segments.pop();
    else segments.push(segment);
  }
  return `/${segments.join("/")}`;
}

/** A path typed or derived relative to the home folder, made absolute once the home folder is known. */
export function resolveRemotePath(home: string, path: string): string {
  if (isAbsoluteRemotePath(path)) return normalizeRemotePath(path);
  return normalizeRemotePath(`${home}/${path}`);
}

export function isRemoteRoot(path: string): boolean {
  return isAbsoluteRemotePath(path) && normalizeRemotePath(path) === "/";
}

export function remoteParentPath(rawPath: string): string {
  const path = normalizeRemotePath(rawPath);
  const withoutTrailingSlashes = path.replace(/\/+$/, "") || "/";
  if (withoutTrailingSlashes === ".") return "..";
  if (withoutTrailingSlashes === "/") return "/";
  if (withoutTrailingSlashes === ".." || (!withoutTrailingSlashes.startsWith("/") && withoutTrailingSlashes.endsWith("/.."))) {
    return `${withoutTrailingSlashes}/..`;
  }
  const separator = withoutTrailingSlashes.lastIndexOf("/");
  return separator < 0 ? "." : separator === 0 ? "/" : withoutTrailingSlashes.slice(0, separator);
}

export function remoteChildPath(parent: string, name: string): string {
  if (parent === ".") return `./${name}`;
  if (parent === "/") return `/${name}`;
  return `${parent.replace(/\/+$/, "")}/${name}`;
}

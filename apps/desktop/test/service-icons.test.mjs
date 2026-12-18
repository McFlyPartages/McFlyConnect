import assert from "node:assert/strict";
import console from "node:console";
import { readdirSync } from "node:fs";
import { fileURLToPath, URL } from "node:url";
import { defaultServiceIconId, isServiceIconId, SERVICE_ICON_FAMILIES, SERVICE_ICON_IDS, serviceIconLabel, serviceIconsOfFamily } from "../src/service-icon-ids.ts";

const root = fileURLToPath(new URL("../src/assets/service-icons/", import.meta.url));
const onDisk = readdirSync(root, { withFileTypes: true })
  .filter((entry) => entry.isDirectory())
  .flatMap((family) => readdirSync(root + family.name).filter((file) => file.endsWith(".svg")).map((file) => `${family.name}/${file.slice(0, -4)}`))
  .sort();

assert.deepEqual([...SERVICE_ICON_IDS].sort(), onDisk, "SERVICE_ICON_IDS must list exactly the bundled SVG files");
assert.equal(new Set(SERVICE_ICON_IDS).size, SERVICE_ICON_IDS.length, "no duplicate icon id");
for (const family of SERVICE_ICON_FAMILIES) assert.ok(serviceIconsOfFamily(family.id).length > 0, `family ${family.id} is not empty`);
assert.equal(SERVICE_ICON_FAMILIES.reduce((sum, family) => sum + serviceIconsOfFamily(family.id).length, 0), SERVICE_ICON_IDS.length, "every icon belongs to a declared family");

for (const protocol of ["SSH", "SFTP", "RDP", "VNC", "TELNET", "SERIAL"]) {
  const id = defaultServiceIconId(protocol);
  assert.ok(id && isServiceIconId(id), `default icon for ${protocol} exists`);
}
assert.equal(defaultServiceIconId("LOCAL"), null, "local shells keep the built-in terminal glyph");
assert.equal(defaultServiceIconId("ssh"), "remote-access/ssh", "protocol names are case-insensitive");

assert.ok(isServiceIconId("servers/proxmox"));
for (const bad of ["", "proxmox", "servers/unknown-icon", "../etc/passwd", "Servers/Proxmox", "servers/proxmox/extra", null, undefined, 3]) {
  assert.equal(isServiceIconId(bad), false, `rejects ${String(bad)}`);
}
assert.equal(serviceIconLabel("network/patch-panel"), "Patch panel");
console.log(`Service icon registry checks passed (${SERVICE_ICON_IDS.length} icons)`);

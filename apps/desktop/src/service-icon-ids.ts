// Service icons of the McFlyConnect brand kit (see branding/docs/CHARTE-GRAPHIQUE.md).
// Pure data and helpers, free of bundler features, so they can be unit-tested with Node.
// `test/service-icons.test.mjs` keeps SERVICE_ICON_IDS in sync with assets/service-icons.

import { msg } from "./i18n.ts";

export const SERVICE_ICON_FAMILIES = [
  { id: "remote-access", label: msg("Remote access") },
  { id: "servers", label: msg("Servers") },
  { id: "network", label: msg("Network") },
  { id: "security", label: msg("Security") },
  { id: "operations", label: msg("Operations") },
  { id: "communication", label: msg("Communication") },
] as const;

export const SERVICE_ICON_IDS: readonly string[] = [
  "remote-access/bastion",
  "remote-access/key",
  "remote-access/rdp",
  "remote-access/remote-desktop",
  "remote-access/sftp",
  "remote-access/ssh",
  "remote-access/x11",
  "servers/container",
  "servers/database",
  "servers/docker",
  "servers/file-server",
  "servers/linux-server",
  "servers/nas-storage",
  "servers/proxmox",
  "servers/virtual-machine",
  "servers/vmware-esxi",
  "servers/web-server",
  "servers/windows-server",
  "network/dhcp",
  "network/dns",
  "network/firewall",
  "network/patch-panel",
  "network/router",
  "network/switch",
  "network/vlan",
  "network/vpn",
  "network/wan-internet",
  "network/wifi",
  "security/access-control",
  "security/biometrics",
  "security/cctv",
  "security/door",
  "security/intrusion-alarm",
  "security/vault",
  "operations/active-directory",
  "operations/alerts",
  "operations/availability",
  "operations/backup",
  "operations/inventory",
  "operations/kubernetes",
  "operations/licenses",
  "operations/logs",
  "operations/maintenance",
  "operations/microsoft-365",
  "operations/monitoring",
  "operations/performance",
  "operations/printer",
  "operations/scheduler",
  "operations/ssl-certificate",
  "operations/ups",
  "communication/call-center",
  "communication/intercom",
  "communication/ip-telephony",
  "communication/nurse-call",
  "communication/pa-system",
  "communication/video-conference",
];

// Same rule as `is_valid_service_icon_id` on the Rust side (crates/mcflyconnect-core).
const ICON_ID_PATTERN = /^[a-z0-9-]{1,32}\/[a-z0-9-]{1,48}$/;

export function isServiceIconId(value: unknown): value is string {
  return typeof value === "string" && ICON_ID_PATTERN.test(value) && SERVICE_ICON_IDS.includes(value);
}

/** Icon shown for a protocol when the session has no icon of its own. `null` keeps the built-in glyph. */
export function defaultServiceIconId(protocol: string): string | null {
  switch (protocol.toUpperCase()) {
    case "SSH": return "remote-access/ssh";
    case "SFTP": return "remote-access/sftp";
    case "RDP": return "remote-access/rdp";
    case "VNC": return "remote-access/remote-desktop";
    case "TELNET": return "network/router";
    case "SERIAL": return "network/patch-panel";
    case "WEB": return "servers/web-server";
    default: return null;
  }
}

export function serviceIconsOfFamily(family: string): string[] {
  return SERVICE_ICON_IDS.filter((id) => id.startsWith(`${family}/`));
}

export function serviceIconLabel(id: string): string {
  const name = id.split("/")[1] ?? id;
  return name.replace(/-/g, " ").replace(/^./, (letter) => letter.toUpperCase());
}

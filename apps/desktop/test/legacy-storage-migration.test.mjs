import assert from "node:assert/strict";
import console from "node:console";
import { migrateLegacyStorage } from "../src/workspace-layout.ts";

const memory = (initial) => {
  const data = new Map(Object.entries(initial));
  return {
    get length() { return data.size; },
    key: (index) => [...data.keys()][index] ?? null,
    getItem: (key) => data.get(key) ?? null,
    setItem: (key, value) => { data.set(key, String(value)); },
    dump: () => Object.fromEntries(data),
  };
};

const storage = memory({
  "mobarust.ui.sidebarWidth": "300",
  "mobarust.ui.groups": "[\"a\"]",
  "mobarust-theme": "dark",
  "mcflyconnect.ui.groups": "[\"already-new\"]",
  "unrelated": "kept",
});
assert.equal(migrateLegacyStorage(storage), 2, "sidebarWidth and theme are copied; groups already exists under the new key");
const after = storage.dump();
assert.equal(after["mcflyconnect.ui.sidebarWidth"], "300");
assert.equal(after["mcflyconnect-theme"], "dark");
assert.equal(after["mcflyconnect.ui.groups"], "[\"already-new\"]", "an existing new key is never overwritten");
assert.equal(after["mobarust.ui.sidebarWidth"], "300", "old keys are left in place");
assert.equal(after.unrelated, "kept");
assert.equal(migrateLegacyStorage(storage), 0, "second run changes nothing");
console.log("Legacy storage key migration checks passed");

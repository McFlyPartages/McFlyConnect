import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "@fontsource-variable/inter";
import "@xterm/xterm/css/xterm.css";
import "./styles.css";
import App from "./App";
import { migrateLegacyStorage } from "./workspace-layout";
import { applyLanguagePreference, cachedLanguagePreference } from "./i18n.ts";

try {
  migrateLegacyStorage(window.localStorage);
} catch {
  // Storage can be unavailable (private mode); preferences then start fresh.
}

applyLanguagePreference(cachedLanguagePreference());

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);

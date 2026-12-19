import { useSyncExternalStore } from "react";
import { getLanguage, subscribeLanguage, type Language } from "./i18n.ts";

/** Re-renders the calling component when the interface language changes. */
export function useLanguage(): Language {
  return useSyncExternalStore(subscribeLanguage, getLanguage, getLanguage);
}

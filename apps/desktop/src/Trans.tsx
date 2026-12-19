import { Fragment, type ReactNode } from "react";
import { t, type MessageKey } from "./i18n.ts";

/** A translated text that embeds elements: `<Trans id={msg("Press {key} to stop.")} values={{ key: <kbd>Esc</kbd> }} />`. */
export function Trans({ id, values }: { id: MessageKey; values: Record<string, ReactNode> }) {
  const marker = "\u0000";
  const text = t(id, Object.fromEntries(Object.keys(values).map((name) => [name, `${marker}${name}${marker}`])));
  return <>{text.split(marker).map((part, index) => (index % 2 === 1 ? <Fragment key={index}>{values[part]}</Fragment> : part))}</>;
}

import { X } from "lucide-react";
import { t } from "./i18n.ts";
import type { RecentConnection } from "./recent-connections.ts";

export function RecentConnections({ entries, onOpen, onRemove, onClear }: { entries: RecentConnection[]; onOpen: (entry: RecentConnection) => void; onRemove: (id: string) => void; onClear: () => void }) {
  if (entries.length === 0) return null;
  return <div className="recent-connections">
    <div className="folder-heading"><span className="folder-name">{t("Not saved")}</span> <button type="button" className="recent-clear" onClick={onClear}>{t("Clear")}</button> <span>{entries.length}</span></div>
    {entries.map((entry) => <div key={entry.id} className="recent-row">
      <button type="button" className="recent-open" title={t("Connect again")} onClick={() => onOpen(entry)}><small>{entry.protocol}</small> <span>{entry.label}</span></button>
      <button type="button" className="recent-remove" aria-label={t("Remove {name} from recent connections", { name: entry.label })} title={t("Remove")} onClick={() => onRemove(entry.id)}><X size={12} /></button>
    </div>)}
  </div>;
}

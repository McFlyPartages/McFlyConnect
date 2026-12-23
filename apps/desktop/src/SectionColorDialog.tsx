import { X } from "lucide-react";
import { Modal } from "./Modal";
import { t } from "./i18n.ts";
import { sessionAccentOptions, type SessionAccent } from "./workspace-layout.ts";

export function SectionColorDialog({ path, color, onPick, onClose }: { path: string; color: string | undefined; onPick: (color: SessionAccent) => void; onClose: () => void }) {
  return <Modal label={t("Colour of group {path}", { path })} onClose={onClose}>
    <div className="section-color-dialog">
      <div className="session-editor-heading"><h2>{t("Colour of group {path}", { path })}</h2><button type="button" className="icon-button" aria-label={t("Close")} onClick={onClose}><X size={17} /></button></div>
      <div className="section-color-choices">
        {(Object.keys(sessionAccentOptions) as SessionAccent[]).map((id) => <button key={id} type="button" className="outline-button" aria-pressed={(color ?? "default") === id} onClick={() => onPick(id)}>
          <span className="section-color-swatch" style={{ background: sessionAccentOptions[id].hue ?? "transparent" }} aria-hidden="true" />{t(sessionAccentOptions[id].label)}
        </button>)}
      </div>
    </div>
  </Modal>;
}

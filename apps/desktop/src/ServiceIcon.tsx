import { useState, type ReactNode } from "react";
import { t } from "./i18n.ts";
import { SERVICE_ICON_FAMILIES, serviceIconLabel, serviceIconsOfFamily } from "./service-icon-ids";
import { serviceIconUrl } from "./service-icons";

/** A brand-kit service icon; `fallback` is drawn when neither the session nor its protocol has one. */
export function ServiceIcon({ id, protocol, size = 16, fallback = null }: { id?: string | null; protocol?: string; size?: number; fallback?: ReactNode }) {
  const url = serviceIconUrl(id, protocol);
  if (!url) return <>{fallback}</>;
  return <img className="service-icon" src={url} width={size} height={size} alt="" aria-hidden="true" draggable={false} />;
}

/** Icon chooser used when creating or editing a connection. `null` means the protocol default. */
export function ServiceIconPicker({ value, protocol, onChange }: { value: string | null; protocol: string; onChange: (id: string | null) => void }) {
  const [open, setOpen] = useState(false);
  const [family, setFamily] = useState<string>(SERVICE_ICON_FAMILIES[0].id);
  return <div className="icon-picker">
    <div className="icon-picker-current">
      <span className="icon-picker-preview"><ServiceIcon id={value} protocol={protocol} size={30} /></span>
      <span>{value ? serviceIconLabel(value) : t("Default for this protocol")}</span>
      <button type="button" className="outline-button" aria-expanded={open} onClick={() => setOpen((current) => !current)}>{open ? t("Close") : t("Choose an icon")}</button>
      {value && <button type="button" className="outline-button" onClick={() => onChange(null)}>{t("Use the default")}</button>}
    </div>
    {open && <div className="icon-picker-panel">
      <div className="icon-picker-tabs" role="tablist" aria-label={t("Icon families")}>
        {SERVICE_ICON_FAMILIES.map((entry) => <button key={entry.id} type="button" role="tab" aria-selected={family === entry.id} className={family === entry.id ? "selected" : ""} onClick={() => setFamily(entry.id)}>{t(entry.label)}</button>)}
      </div>
      <div className="icon-picker-grid" role="listbox" aria-label={t("Icons")}>
        {serviceIconsOfFamily(family).map((id) => <button key={id} type="button" role="option" aria-selected={value === id} className={value === id ? "selected" : ""} title={serviceIconLabel(id)} aria-label={serviceIconLabel(id)} onClick={() => { onChange(id); setOpen(false); }}><ServiceIcon id={id} size={32} /></button>)}
      </div>
    </div>}
  </div>;
}

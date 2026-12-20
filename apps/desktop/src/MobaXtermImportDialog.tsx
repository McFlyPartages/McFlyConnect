import { useState } from "react";
import { msg, t } from "./i18n.ts";
import { nativeError } from "./native-messages.ts";
import { Trans } from "./Trans.tsx";
import { invoke } from "@tauri-apps/api/core";
import { AlertTriangle, FileUp, LoaderCircle, X } from "lucide-react";
import { Modal } from "./Modal";

type ImportedSession = {
  id: string;
  name: string;
  protocol: string;
  hostname: string;
  port: number;
  username?: string | null;
  folder?: string | null;
  auth?: { kind: string; keyRef?: string };
  jump_host_profiles?: { host: string }[];
  serial_profile?: { device: string; baud_rate: number } | null;
} & Record<string, unknown>;
type Candidate = { session: ImportedSession; duplicateOf: string | null };
type Preview = { candidates: Candidate[]; skipped: string[]; warnings: string[] };
type Action = "add" | "replace" | "skip";
type ImportReport = { importedCount: number; skipped: string[] };

const MAX_BYTES = 1024 * 1024;

export function MobaXtermImportDialog({ onClose, onImported }: { onClose: () => void; onImported: (message: string) => void }) {
  const [fileName, setFileName] = useState<string | null>(null);
  const [preview, setPreview] = useState<Preview | null>(null);
  const [actions, setActions] = useState<Action[]>([]);
  const [visibleSkipped, setVisibleSkipped] = useState(100);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const choose = async (file: File | undefined) => {
    if (!file) return;
    setError(null);
    setPreview(null);
    setVisibleSkipped(100);
    if (file.size > MAX_BYTES) {
      setError(t("This file is larger than 1 MiB. Export only the session folders you need from MobaXterm."));
      return;
    }
    setBusy(true);
    try {
      const bytes = Array.from(new Uint8Array(await file.arrayBuffer()));
      const result = await invoke<Preview>("session_preview_mobaxterm", { payload: { bytes } });
      setFileName(file.name);
      setPreview(result);
      setActions(result.candidates.map((candidate) => candidate.duplicateOf ? "skip" : "add"));
    } catch (failure) {
      setError(nativeError(failure));
    } finally {
      setBusy(false);
    }
  };

  const setAllDuplicates = (action: Action) => setActions((current) => current.map((value, index) => preview?.candidates[index].duplicateOf ? action : value));

  const apply = async () => {
    if (!preview) return;
    setBusy(true);
    setError(null);
    try {
      const decisions = preview.candidates.map((candidate, index) => ({ session: candidate.session, action: actions[index], replaceId: actions[index] === "replace" ? candidate.duplicateOf : null }));
      const report = await invoke<ImportReport>("session_apply_import", { decisions });
      const skipped = preview.skipped.length + report.skipped.length;
      onImported(t("Imported {count, plural, one {# MobaXterm session} other {# MobaXterm sessions}}{skipped}. Check the session notes for settings to review.", { count: report.importedCount, skipped: skipped ? ` · ${t("{count} skipped", { count: skipped })}` : "" }));
      onClose();
    } catch (failure) {
      setError(t("Import failed; your existing sessions were not changed. {failure}", { failure: nativeError(failure) }));
    } finally {
      setBusy(false);
    }
  };

  const counts = { add: actions.filter((a) => a === "add").length, replace: actions.filter((a) => a === "replace").length, skip: actions.filter((a) => a === "skip").length };
  const duplicates = preview?.candidates.filter((candidate) => candidate.duplicateOf).length ?? 0;

  return <Modal labelledBy="mobaxterm-import-title" onClose={() => { if (!busy) onClose(); }}>
    <section className="import-dialog">
      <header className="import-dialog-header">
        <div><h2 id="mobaxterm-import-title">{t("Import MobaXterm sessions")}</h2><p><Trans id={msg("Choose a {mxtsessions}, {moba} or {ini} file. Review supported bookmarks and skipped entries before importing. Passwords are never read.")} values={{ mxtsessions: <code>.mxtsessions</code>, moba: <code>.moba</code>, ini: <code>MobaXterm.ini</code> }} /></p></div>
        <button type="button" className="icon-button" aria-label={t("Close import")} onClick={onClose} disabled={busy}><X size={16} /></button>
      </header>
      <label className="import-file-picker">
        <FileUp size={16} />
        <span>{fileName ?? t("Choose file…")}</span>
        <input type="file" accept=".mxtsessions,.moba,.ini,.txt" data-initial-focus onChange={(event) => void choose(event.target.files?.[0])} disabled={busy} />
      </label>
      {busy && <p className="import-status"><LoaderCircle className="spin" size={14} /> {t("Working…")}</p>}
      {error && <div className="connect-error" role="alert"><span>{error}</span></div>}
      {preview && <>
        {preview.warnings.length > 0 && <ul className="import-warnings">{preview.warnings.map((warning) => <li key={warning}><AlertTriangle size={13} /> {warning}</li>)}</ul>}
        <div className="import-summary">
          <span>{t("{count, plural, one {# session found} other {# sessions found}}", { count: preview.candidates.length })}</span>
          {duplicates > 0 && <span>{t("{count, plural, one {# duplicate} other {# duplicates}}", { count: duplicates })} · <button type="button" className="link-button" onClick={() => setAllDuplicates("skip")}>{t("skip all")}</button> · <button type="button" className="link-button" onClick={() => setAllDuplicates("replace")}>{t("replace all")}</button> · <button type="button" className="link-button" onClick={() => setAllDuplicates("add")}>{t("keep both")}</button></span>}
        </div>
        {preview.candidates.length > 0 && <div className="import-table-wrap"><table className="import-table">
          <thead><tr><th>{t("Folder")}</th><th>{t("Name")}</th><th>{t("Target")}</th><th>{t("Action")}</th></tr></thead>
          <tbody>{preview.candidates.map(({ session, duplicateOf }, index) => {
            const host = session.hostname.includes(":") && !session.hostname.startsWith("[")
              ? `[${session.hostname}]` : session.hostname;
            const login = session.username ? `${session.username}@` : "";
            const serial = session.serial_profile;
            const target = serial ? t("{device} · {baud} baud", { device: serial.device, baud: serial.baud_rate }) : `${login}${host}:${session.port}`;
            const protocol = session.protocol === "TELNET" ? t("Telnet · unencrypted")
              : ["RDP", "VNC"].includes(session.protocol) ? t("{protocol} · experimental", { protocol: session.protocol }) : session.protocol;
            return <tr key={session.id}>
              <td>{session.folder}</td>
              <td>{session.name}{duplicateOf && <small className="import-duplicate">{t("duplicate")}</small>}</td>
              <td>
                <code>{target}</code>
                <small className="import-duplicate">{protocol}</small>
                {["SSH", "RDP"].includes(session.protocol) && !session.username && <small className="import-duplicate">{t("no user")}</small>}
                {!!session.jump_host_profiles?.length && <small className="import-duplicate">{t("via {hosts}", { hosts: session.jump_host_profiles.map((jump) => jump.host).join(" → ") })}</small>}
                {session.auth?.kind === "privateKey" && <small className="import-duplicate">{t("key {ref}", { ref: session.auth.keyRef ?? "" })}</small>}
              </td>
              <td><select aria-label={t("Import action for {name}", { name: session.name })} value={actions[index]} onChange={(event) => { const value = event.target.value as Action; setActions((current) => current.map((item, itemIndex) => itemIndex === index ? value : item)); }}>
                <option value="add">{duplicateOf ? t("Keep both") : t("Add")}</option>
                {duplicateOf && <option value="replace">{t("Replace existing")}</option>}
                <option value="skip">{t("Skip")}</option>
              </select></td>
            </tr>;
          })}</tbody>
        </table></div>}
        {preview.skipped.length > 0 && <details className="import-skipped">
          <summary>{t("{count, plural, one {# bookmark not imported} other {# bookmarks not imported}}", { count: preview.skipped.length })}</summary>
          <ul>{preview.skipped.slice(0, visibleSkipped).map((item, index) => <li key={`${index}:${item}`}>{item}</li>)}</ul>
          {preview.skipped.length > visibleSkipped && <button type="button" className="link-button" onClick={() => setVisibleSkipped((count) => count + 100)}>{t("Show more skipped bookmarks")}</button>}
        </details>}
      </>}
      <footer className="import-dialog-footer">
        <button type="button" className="outline-button" onClick={onClose} disabled={busy}>{t("Cancel")}</button>
        <button type="button" className="primary-button" onClick={() => void apply()} disabled={busy || !preview || counts.add + counts.replace === 0}>{counts.add + counts.replace > 0 ? t("{count, plural, one {Import # session} other {Import # sessions}}", { count: counts.add + counts.replace }) : t("Import")}</button>
      </footer>
    </section>
  </Modal>;
}

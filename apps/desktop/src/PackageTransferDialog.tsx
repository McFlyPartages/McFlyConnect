import { useCallback, useEffect, useRef, useState, type FormEvent } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Modal } from "./Modal";
import {
  buildResolutions, conflictGroups, errorText, exportResultMessage, importResultMessage, uniformChoices, validateExportPassword, vaultFollowUp,
  type ImportChoice, type PackageExportReport, type PackageImportPreview, type PackageImportSummary, type VaultState,
} from "./package-flow";

type Stage = "working" | "unlock" | "missing" | "password" | "review";

/**
 * Export or import of a whole McFlyConnect setup as one encrypted file.
 * Passwords are sent to the native side and cleared; secrets never come back.
 */
export function PackageTransferDialog({ mode, onClose, onFinished }: { mode: "export" | "import"; onClose: () => void; onFinished: (message: string) => void }) {
  const [stage, setStage] = useState<Stage>("working");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [fileName, setFileName] = useState("");
  const [password, setPassword] = useState("");
  const [confirmation, setConfirmation] = useState("");
  const [vaultPassphrase, setVaultPassphrase] = useState("");
  const [preview, setPreview] = useState<PackageImportPreview | null>(null);
  const [choices, setChoices] = useState<Record<string, ImportChoice>>({});
  const started = useRef(false);
  const exporting = mode === "export";

  const cancelNative = useCallback(() => { if (!exporting) void invoke("package_import_cancel").catch(() => undefined); }, [exporting]);
  const close = useCallback(() => { if (busy) return; cancelNative(); onClose(); }, [busy, cancelNative, onClose]);

  const showPreview = useCallback((next: PackageImportPreview) => {
    setPreview(next);
    setChoices((previous) => Object.fromEntries(next.conflicts.map((conflict) => [conflict.key, previous[conflict.key] ?? "keep"])));
    setStage(next.vault === "missing" && next.needsVault ? "missing" : "review");
  }, []);

  useEffect(() => {
    if (started.current) return;
    started.current = true;
    void (async () => {
      try {
        if (exporting) {
          const vault = await invoke<VaultState>("package_vault_state");
          setStage(vault === "locked" ? "unlock" : "password");
        } else {
          const name = await invoke<string | null>("package_import_pick");
          if (name === null) { onClose(); return; }
          setFileName(name);
          setStage("password");
        }
      } catch (failure) {
        setError(errorText(failure));
        setStage("password");
      }
    })();
  }, [exporting, onClose]);

  const unlockVault = async (event: FormEvent) => {
    event.preventDefault();
    if (!vaultPassphrase || busy) return;
    setBusy(true); setError(null);
    try {
      await invoke("portable_vault_unlock", { payload: { passphrase: vaultPassphrase } });
      setVaultPassphrase("");
      if (exporting) setStage("password");
      else showPreview(await invoke<PackageImportPreview>("package_import_preview"));
    } catch (failure) {
      setError(`The vault could not be unlocked: ${errorText(failure)}`);
    } finally {
      setBusy(false);
    }
  };

  const submitExport = async (event: FormEvent) => {
    event.preventDefault();
    if (busy) return;
    const problem = validateExportPassword(password, confirmation);
    if (problem) { setError(problem); return; }
    setBusy(true); setError(null);
    try {
      const report = await invoke<PackageExportReport>("package_export", { password });
      setPassword(""); setConfirmation("");
      if (report.saved) { onFinished(exportResultMessage(report)); onClose(); }
    } catch (failure) {
      setError(vaultFollowUp(failure) === "locked" ? "The encrypted vault is locked. Close this window and unlock it first." : errorText(failure));
    } finally {
      setBusy(false);
    }
  };

  const submitOpen = async (event: FormEvent) => {
    event.preventDefault();
    if (busy || !password) return;
    setBusy(true); setError(null);
    try {
      const next = await invoke<PackageImportPreview>("package_import_open", { password });
      setPassword("");
      showPreview(next);
    } catch (failure) {
      setError(errorText(failure));
    } finally {
      setBusy(false);
    }
  };

  const apply = async () => {
    if (!preview || busy) return;
    setBusy(true); setError(null);
    try {
      const summary = await invoke<PackageImportSummary>("package_import_apply", { resolutions: buildResolutions(preview.conflicts, choices) });
      onFinished(importResultMessage(summary));
      onClose();
    } catch (failure) {
      const followUp = vaultFollowUp(failure);
      if (followUp === "locked") setStage("unlock");
      else if (followUp === "missing") setStage("missing");
      else setError(`Nothing was imported. ${errorText(failure)}`);
    } finally {
      setBusy(false);
    }
  };

  const title = exporting ? "Export a package" : "Import a package";
  const unlockForm = (
    <form onSubmit={(event) => void unlockVault(event)}>
      <p className="package-note">{exporting ? "The package includes the secrets of the encrypted vault, which is locked. Unlock it to continue." : "This package holds secrets for the encrypted vault, which is locked. Unlock it to continue."}</p>
      <label className="package-field">Vault passphrase<input data-initial-focus type="password" value={vaultPassphrase} onChange={(event) => setVaultPassphrase(event.target.value)} autoComplete="current-password" /></label>
      {error && <p role="alert" className="connection-error">{error}</p>}
      <div className="session-editor-footer"><span>The passphrase is never returned to the interface</span><div><button type="button" className="outline-button" disabled={busy} onClick={close}>Cancel</button><button type="submit" className="primary-button" disabled={busy || !vaultPassphrase}>{busy ? "Unlocking…" : "Unlock vault"}</button></div></div>
    </form>
  );

  let body;
  if (stage === "working") {
    body = <p className="package-note" role="status">{exporting ? "Checking the encrypted vault…" : "Waiting for the file choice…"}</p>;
  } else if (stage === "unlock") {
    body = unlockForm;
  } else if (stage === "missing") {
    body = <>
      <p className="package-note">This package holds secrets for the encrypted vault, which does not exist on this computer yet. Create it in Settings (Portable encrypted vault), then import the package again.</p>
      <div className="session-editor-footer"><span /><div><button type="button" className="primary-button" onClick={close}>Close</button></div></div>
    </>;
  } else if (stage === "password" && exporting) {
    body = <form onSubmit={(event) => void submitExport(event)}>
      <p className="package-note">Sessions, settings and secrets (passwords and SSH keys) are saved in one file, encrypted with a password chosen here. This password is not stored anywhere and cannot be recovered.</p>
      <div className="package-fields">
        <label className="package-field">Package password<input data-initial-focus type="password" value={password} onChange={(event) => setPassword(event.target.value)} autoComplete="new-password" /></label>
        <label className="package-field">Confirm password<input type="password" value={confirmation} onChange={(event) => setConfirmation(event.target.value)} autoComplete="new-password" /></label>
      </div>
      {error && <p role="alert" className="connection-error">{error}</p>}
      <div className="session-editor-footer"><span>Argon2id + AES-256-GCM</span><div><button type="button" className="outline-button" disabled={busy} onClick={close}>Cancel</button><button type="submit" className="primary-button" disabled={busy || !password}>{busy ? "Encrypting…" : "Choose location and export"}</button></div></div>
    </form>;
  } else if (stage === "password") {
    body = <form onSubmit={(event) => void submitOpen(event)}>
      <p className="package-note">{fileName ? `File: ${fileName}. ` : ""}Enter the password chosen when this package was exported. Nothing is changed until you confirm the import.</p>
      <label className="package-field">Package password<input data-initial-focus type="password" value={password} onChange={(event) => setPassword(event.target.value)} autoComplete="off" /></label>
      {error && <p role="alert" className="connection-error">{error}</p>}
      <div className="session-editor-footer"><span>The file is decrypted on this computer only</span><div><button type="button" className="outline-button" disabled={busy} onClick={close}>Cancel</button><button type="submit" className="primary-button" disabled={busy || !password}>{busy ? "Decrypting…" : "Open package"}</button></div></div>
    </form>;
  } else if (preview) {
    const groups = conflictGroups(preview.conflicts);
    const addedSessions = preview.summary.sessionsAdded;
    body = <div>
      <p className="package-note">{addedSessions > 0 ? `${addedSessions} new session${addedSessions === 1 ? "" : "s"} will be added.` : "No new session to add."} {preview.conflicts.length === 0 ? "Nothing conflicts with your current data." : `${preview.conflicts.length} item${preview.conflicts.length === 1 ? "" : "s"} already exist${preview.conflicts.length === 1 ? "s" : ""}: choose what to do with each.`}</p>
      {preview.conflicts.length > 0 && <>
        <div className="package-bulk"><span>For all:</span><button type="button" className="outline-button" onClick={() => setChoices(uniformChoices(preview.conflicts, "keep"))}>Keep current</button><button type="button" className="outline-button" onClick={() => setChoices(uniformChoices(preview.conflicts, "replace"))}>Replace with imported</button></div>
        <div className="package-conflicts">
          {groups.map((group) => <section key={group.kind}>
            <h3>{group.title}</h3>
            {group.items.map((conflict) => <div className="package-conflict" key={conflict.key}>
              <div className="package-conflict-copy"><strong>{conflict.label}</strong><small>{conflict.detail}</small></div>
              <select aria-label={`Choice for ${conflict.label}`} value={choices[conflict.key] ?? "keep"} onChange={(event) => setChoices((previous) => ({ ...previous, [conflict.key]: event.target.value as ImportChoice }))}>
                <option value="keep">Keep current</option>
                <option value="replace">Replace with imported</option>
              </select>
            </div>)}
          </section>)}
        </div>
      </>}
      {preview.needsVault && <p className="package-note package-warning">The encrypted vault is locked: unlock it before importing.</p>}
      {error && <p role="alert" className="connection-error">{error}</p>}
      <div className="session-editor-footer"><span>Imported atomically: all or nothing</span><div>
        <button type="button" className="outline-button" disabled={busy} onClick={close}>Cancel</button>
        {preview.needsVault && <button type="button" className="outline-button" disabled={busy} onClick={() => setStage("unlock")}>Unlock vault</button>}
        <button type="button" className="primary-button" disabled={busy || preview.needsVault} onClick={() => void apply()}>{busy ? "Importing…" : "Import"}</button>
      </div></div>
    </div>;
  } else {
    body = null;
  }

  return <Modal labelledBy="package-dialog-title" onClose={close}>
    <section className="quick-connect package-dialog">
      <div className="session-editor-heading"><div><span className="eyebrow">{exporting ? "EXPORT" : "IMPORT"} · .mcfpkg</span><h2 id="package-dialog-title">{title}</h2></div></div>
      {body}
    </section>
  </Modal>;
}

import { useCallback, useEffect, useRef, useState, type FormEvent } from "react";
import { t } from "./i18n.ts";
import { invoke } from "@tauri-apps/api/core";
import { Modal } from "./Modal";
import { nativeText } from "./native-messages.ts";
import {
  MIN_PACKAGE_PASSWORD_LENGTH, MIN_VAULT_PASSPHRASE_LENGTH, buildResolutions, conflictGroups, errorText, exportResultMessage, importResultMessage, uniformChoices, validateExportPassword, validateNewVaultPassphrase, vaultFollowUp,
  type ImportChoice, type PackageExportReport, type PackageImportPreview, type PackageImportResult, type VaultState,
} from "./package-flow";

type Stage = "working" | "unlock" | "password" | "review";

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
  const [creatingVault, setCreatingVault] = useState(false);
  const [newPassphrase, setNewPassphrase] = useState("");
  const [newConfirmation, setNewConfirmation] = useState("");
  const [preview, setPreview] = useState<PackageImportPreview | null>(null);
  const [choices, setChoices] = useState<Record<string, ImportChoice>>({});
  const started = useRef(false);
  const exporting = mode === "export";

  const cancelNative = useCallback(() => { if (!exporting) void invoke("package_import_cancel").catch(() => undefined); }, [exporting]);
  const close = useCallback(() => { if (busy) return; cancelNative(); onClose(); }, [busy, cancelNative, onClose]);

  const showPreview = useCallback((next: PackageImportPreview) => {
    setPreview(next);
    setChoices((previous) => Object.fromEntries(next.conflicts.map((conflict) => [conflict.key, previous[conflict.key] ?? "keep"])));
    setStage("review");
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
      setError(t("The vault could not be unlocked: {error}", { error: errorText(failure) }));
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
      setError(vaultFollowUp(failure) === "locked" ? t("The encrypted vault is locked. Close this window and unlock it first.") : errorText(failure));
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

  /** `skipSecrets`: import everything except the package's secrets. `createVault`: create the vault with the typed passphrase first. */
  const apply = async (options: { skipSecrets?: boolean; createVault?: boolean } = {}) => {
    if (!preview || busy) return;
    if (options.createVault) {
      const problem = validateNewVaultPassphrase(newPassphrase, newConfirmation);
      if (problem) { setError(problem); return; }
    }
    setBusy(true); setError(null);
    const resolutions = buildResolutions(preview.conflicts, choices);
    const payload = options.createVault
      ? { resolutions, vaultPassphrase: newPassphrase, vaultConfirmation: newConfirmation }
      : { resolutions, skipSecrets: options.skipSecrets === true };
    // The passphrase only lives in this state while the form is open.
    setNewPassphrase(""); setNewConfirmation("");
    try {
      const result = await invoke<PackageImportResult>("package_import_apply", payload);
      onFinished(importResultMessage(result));
      onClose();
    } catch (failure) {
      const followUp = vaultFollowUp(failure);
      if (followUp === "locked") { setCreatingVault(false); setStage("unlock"); }
      else if (followUp === "missing") setError(t("Nothing was imported. {error}", { error: t("The vault does not exist yet: create it or import without the secrets.") }));
      else setError(t("Nothing was imported. {error}", { error: errorText(failure) }));
    } finally {
      setBusy(false);
    }
  };

  const title = exporting ? t("Export a package") : t("Import a package");
  const unlockForm = (
    <form onSubmit={(event) => void unlockVault(event)}>
      <p className="package-note">{exporting ? t("The package includes the secrets of the encrypted vault, which is locked. Unlock it to continue.") : t("This package holds secrets for the encrypted vault, which is locked. Unlock it to continue.")}</p>
      <label className="package-field">{t("Vault passphrase")}<input data-initial-focus type="password" value={vaultPassphrase} onChange={(event) => setVaultPassphrase(event.target.value)} autoComplete="current-password" /></label>
      {error && <p role="alert" className="connection-error">{error}</p>}
      <div className="session-editor-footer"><span>{t("The passphrase is never returned to the interface")}</span><div><button type="button" className="outline-button" disabled={busy} onClick={close}>{t("Cancel")}</button>{!exporting && <button type="button" className="outline-button" disabled={busy} onClick={() => { setVaultPassphrase(""); setError(null); setStage("review"); }}>{t("Back")}</button>}<button type="submit" className="primary-button" disabled={busy || !vaultPassphrase}>{busy ? t("Unlocking…") : t("Unlock vault")}</button></div></div>
    </form>
  );

  let body;
  if (stage === "working") {
    body = <p className="package-note" role="status">{exporting ? t("Checking the encrypted vault…") : t("Waiting for the file choice…")}</p>;
  } else if (stage === "unlock") {
    body = unlockForm;
  } else if (stage === "password" && exporting) {
    body = <form onSubmit={(event) => void submitExport(event)}>
      <p className="package-note">{t("Sessions, settings and secrets (passwords and SSH keys) are saved in one file, encrypted with a password chosen here. This password is not stored anywhere and cannot be recovered.")}</p>
      <div className="package-fields">
        <label className="package-field">{t("Package password")}<input data-initial-focus type="password" value={password} onChange={(event) => setPassword(event.target.value)} autoComplete="new-password" /><small>{t("At least {min} characters.", { min: MIN_PACKAGE_PASSWORD_LENGTH })}</small></label>
        <label className="package-field">{t("Confirm password")}<input type="password" value={confirmation} onChange={(event) => setConfirmation(event.target.value)} autoComplete="new-password" /></label>
      </div>
      {error && <p role="alert" className="connection-error">{error}</p>}
      <div className="session-editor-footer"><span>Argon2id + AES-256-GCM</span><div><button type="button" className="outline-button" disabled={busy} onClick={close}>{t("Cancel")}</button><button type="submit" className="primary-button" disabled={busy || !password}>{busy ? t("Encrypting…") : t("Choose location and export")}</button></div></div>
    </form>;
  } else if (stage === "password") {
    body = <form onSubmit={(event) => void submitOpen(event)}>
      <p className="package-note">{fileName ? `${t("File: {fileName}.", { fileName })} ` : ""}{t("Enter the password chosen when this package was exported. Nothing is changed until you confirm the import.")}</p>
      <label className="package-field">{t("Package password")}<input data-initial-focus type="password" value={password} onChange={(event) => setPassword(event.target.value)} autoComplete="off" /></label>
      {error && <p role="alert" className="connection-error">{error}</p>}
      <div className="session-editor-footer"><span>{t("The file is decrypted on this computer only")}</span><div><button type="button" className="outline-button" disabled={busy} onClick={close}>{t("Cancel")}</button><button type="submit" className="primary-button" disabled={busy || !password}>{busy ? t("Decrypting…") : t("Open package")}</button></div></div>
    </form>;
  } else if (preview) {
    const groups = conflictGroups(preview.conflicts);
    const addedSessions = preview.summary.sessionsAdded;
    body = <div>
      <p className="package-note">{addedSessions > 0 ? t("{count, plural, one {# new session will be added.} other {# new sessions will be added.}}", { count: addedSessions }) : t("No new session to add.")} {preview.conflicts.length === 0 ? t("Nothing conflicts with your current data.") : t("{count, plural, one {# item already exists: choose what to do with it.} other {# items already exist: choose what to do with each.}}", { count: preview.conflicts.length })}</p>
      {preview.conflicts.length > 0 && <>
        <div className="package-bulk"><span>{t("For all:")}</span><button type="button" className="outline-button" onClick={() => setChoices(uniformChoices(preview.conflicts, "keep"))}>{t("Keep current")}</button><button type="button" className="outline-button" onClick={() => setChoices(uniformChoices(preview.conflicts, "replace"))}>{t("Replace with imported")}</button></div>
        <div className="package-conflicts">
          {groups.map((group) => <section key={group.kind}>
            <h3>{group.title}</h3>
            {group.items.map((conflict) => <div className="package-conflict" key={conflict.key}>
              <div className="package-conflict-copy"><strong>{nativeText(conflict.label)}</strong><small>{nativeText(conflict.detail)}</small></div>
              <select aria-label={t("Choice for {label}", { label: conflict.label })} value={choices[conflict.key] ?? "keep"} onChange={(event) => setChoices((previous) => ({ ...previous, [conflict.key]: event.target.value as ImportChoice }))}>
                <option value="keep">{t("Keep current")}</option>
                <option value="replace">{t("Replace with imported")}</option>
              </select>
            </div>)}
          </section>)}
        </div>
      </>}
      {preview.needsVault && <p className="package-note package-warning">{preview.vault === "missing" ? t("This package holds secrets for the encrypted vault, which does not exist on this computer yet. Create the vault now to import everything, or import without the secrets.") : t("The encrypted vault is locked: unlock it to import the secrets, or import without them.")}</p>}
      {preview.needsVault && <p className="package-note">{t("Without the secrets, the sessions, sections, settings, snippets and macros are imported but the package's secrets are not stored. Define them later in Credential vault, or import the package again once the vault exists. The package file is not modified.")}</p>}
      {creatingVault && preview.needsVault && preview.vault === "missing" && <form className="package-fields" onSubmit={(event) => { event.preventDefault(); void apply({ createVault: true }); }}>
        <label className="package-field">{t("Vault passphrase")}<input data-initial-focus type="password" value={newPassphrase} onChange={(event) => setNewPassphrase(event.target.value)} autoComplete="new-password" /><small>{t("At least {min} characters.", { min: MIN_VAULT_PASSPHRASE_LENGTH })}</small></label>
        <label className="package-field">{t("Confirm passphrase")}<input type="password" value={newConfirmation} onChange={(event) => setNewConfirmation(event.target.value)} autoComplete="new-password" /></label>
        <small>{t("The vault is created with this passphrase and unlocked, then the package is imported with its secrets. The passphrase cannot be recovered.")}</small>
        {error && <p role="alert" className="connection-error">{error}</p>}
        <div className="session-editor-footer"><span>{t("The passphrase is never returned to the interface")}</span><div>
          <button type="button" className="outline-button" disabled={busy} onClick={() => { setCreatingVault(false); setNewPassphrase(""); setNewConfirmation(""); setError(null); }}>{t("Back")}</button>
          <button type="submit" className="primary-button" disabled={busy || newPassphrase.length === 0 || validateNewVaultPassphrase(newPassphrase, newConfirmation) !== null}>{busy ? t("Importing…") : t("Create vault and import")}</button>
        </div></div>
      </form>}
      {!(creatingVault && preview.needsVault && preview.vault === "missing") && <>
        {error && <p role="alert" className="connection-error">{error}</p>}
        <div className="session-editor-footer"><span>{t("Imported atomically: all or nothing")}</span><div>
          <button type="button" className="outline-button" disabled={busy} onClick={close}>{t("Cancel")}</button>
          {preview.needsVault && <button type="button" className="outline-button" disabled={busy} onClick={() => void apply({ skipSecrets: true })}>{busy ? t("Importing…") : t("Import without secrets")}</button>}
          {preview.needsVault && preview.vault === "locked" && <button type="button" className="outline-button" disabled={busy} onClick={() => setStage("unlock")}>{t("Unlock vault")}</button>}
          {preview.needsVault && preview.vault === "missing" && <button type="button" className="primary-button" disabled={busy} onClick={() => { setError(null); setCreatingVault(true); }}>{t("Create vault and import")}</button>}
          {!preview.needsVault && <button type="button" className="primary-button" disabled={busy} onClick={() => void apply()}>{busy ? t("Importing…") : t("Import")}</button>}
        </div></div>
      </>}
    </div>;
  } else {
    body = null;
  }

  return <Modal labelledBy="package-dialog-title" onClose={close}>
    <section className="quick-connect package-dialog">
      <div className="session-editor-heading"><div><span className="eyebrow">{exporting ? t("EXPORT") : t("IMPORT")} · .mcfpkg</span><h2 id="package-dialog-title">{title}</h2></div></div>
      {body}
    </section>
  </Modal>;
}

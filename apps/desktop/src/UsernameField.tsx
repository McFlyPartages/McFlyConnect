// User name input that can also take its value from a credential vault (`vault:<reference>`).
import { useEffect, useState, type ReactNode } from "react";
import { invoke } from "@tauri-apps/api/core";
import { KeyRound } from "lucide-react";
import { t } from "./i18n.ts";
import { confirmAction, promptText } from "./text-prompt";
import { USERNAME_ENTRY_PREFIX, VAULT_PREFIX, isUsernameEntry, usernameRefs, vaultReference } from "./vault-gate";

const OTHER = "__other__";

type UsernameFieldProps = {
  label: ReactNode;
  value: string;
  onChange: (value: string) => void;
  catalog: Parameters<typeof usernameRefs>[0];
  /** Stores a value in the configured vault backend (offers to unlock it). */
  storeSecret: (reference: string, value: string) => Promise<void>;
  /** Offers to create or unlock the vault; false when the user declines. */
  ensureVault: () => Promise<boolean>;
  describeError: (error: unknown) => string;
  required?: boolean;
  placeholder?: string;
};

export function UsernameField({ label, value, onChange, catalog, storeSecret, ensureVault, describeError, required, placeholder }: UsernameFieldProps) {
  const [vaultIds, setVaultIds] = useState<string[]>([]);
  const [problem, setProblem] = useState("");
  const native = "__TAURI_INTERNALS__" in window;
  const reference = vaultReference(value);

  useEffect(() => {
    if (!native) return;
    void invoke<string[]>("portable_vault_list").then((ids) => setVaultIds(ids.filter(isUsernameEntry))).catch(() => setVaultIds([]));
  }, [native, value]);

  const known = [...new Set([...usernameRefs(catalog), ...vaultIds, ...(reference ? [reference] : [])])].filter(isUsernameEntry).sort();
  const reserved = () => t("Only vault entries whose name starts with “{prefix}” can hold a user name.", { prefix: USERNAME_ENTRY_PREFIX });

  const isStored = async (id: string) => (await invoke<Array<{ present: boolean }>>("vault_presence", { payload: { credentialIds: [id] } }))[0]?.present === true;

  const store = async () => {
    setProblem("");
    const typed = (await promptText(t("User name to store in the vault"), reference ? "" : value))?.trim();
    if (!typed) return;
    const id = (await promptText(t("Name of the vault entry"), reference && isUsernameEntry(reference) ? reference : `${USERNAME_ENTRY_PREFIX}${typed.replace(/[^A-Za-z0-9._-]+/g, "-").slice(0, 100)}`))?.trim();
    if (!id) return;
    if (!isUsernameEntry(id)) {
      setProblem(reserved());
      return;
    }
    try {
      if (!await ensureVault()) return;
      if (await isStored(id) && !await confirmAction(t("Replace what is stored under “{reference}”? Every profile that uses it changes too.", { reference: id }))) return;
      await storeSecret(id, typed);
      onChange(`${VAULT_PREFIX}${id}`);
    } catch (error) {
      setProblem(t("Could not store the user name: {error}", { error: describeError(error) }));
    }
  };

  const choose = async (choice: string) => {
    setProblem("");
    if (!choice) return;
    if (choice !== OTHER) {
      onChange(`${VAULT_PREFIX}${choice}`);
      return;
    }
    const id = (await promptText(t("Name of the vault entry"), ""))?.trim();
    if (!id) return;
    if (!isUsernameEntry(id)) {
      setProblem(reserved());
      return;
    }
    try {
      if (!await ensureVault()) return;
      if (!await isStored(id)) {
        setProblem(t("No vault entry is named “{reference}”.", { reference: id }));
        return;
      }
      onChange(`${VAULT_PREFIX}${id}`);
    } catch (error) {
      setProblem(describeError(error));
    }
  };

  return (
    <div className="quick-connect-wide username-field">
      <label>
        {label}
        <input required={required} value={value} onChange={(event) => onChange(event.target.value)} placeholder={placeholder} autoComplete="off" />
      </label>
      {native && <div className="username-vault-actions">
        <select aria-label={t("Use a vault entry…")} value="" onChange={(event) => void choose(event.target.value)}>
          <option value="">{t("Use a vault entry…")}</option>
          {known.map((id) => <option key={id} value={id}>{id}</option>)}
          <option value={OTHER}>{t("Other entry…")}</option>
        </select>
        <button type="button" className="outline-button" onClick={() => void store()}><KeyRound size={13} /> {t("Store a user name in the vault…")}</button>
      </div>}
      {reference !== null && (isUsernameEntry(reference)
        ? <small>{t("The user name is read from the vault entry “{reference}” when connecting.", { reference })}</small>
        : <small role="alert">{reserved()}</small>)}
      {problem && <small role="alert">{problem}</small>}
    </div>
  );
}

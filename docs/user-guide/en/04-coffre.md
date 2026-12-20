[English](04-coffre.md) · [Français](../fr/04-coffre.md)

# 4. The credential vault

The vault stores your passwords and SSH private keys so that you never type them in a session. A session only holds a **reference**, a name you chose such as `web-prod`. When it connects, the application reads the secret from the vault itself.

**Secrets are write-only.** Once saved, a secret is never shown again or sent back to the interface. You can replace it or delete it, not read it.

![The Credential vault dialog.](../images/vault-dialog.en.png)

At the top of the dialog, **Registered credential references** lists every reference known to the application: the references used by your saved sessions, even if nothing is stored for them yet, and those stored in the vault. Each row shows the reference, who uses it (**Used by** followed by the session names, or **Not used by any saved session**) and its state: **Stored · vault** or **Stored · keyring**, or **No stored secret** in red when a session points to a reference that has no secret yet. The **Set…** button of a row fills in the form below for that reference so you only have to type the secret. The list never shows a secret.

## The vault is the default

New secrets go to the **encrypted vault** by default: one file (`vault.bin`) in the application data folder, protected by a passphrase you choose (AES-256-GCM, key derived with Argon2id). Nothing else has to be enabled.

| Backend | How it works | Status |
| --- | --- | --- |
| **Encrypted vault** | You unlock it with your passphrase; it locks itself after a period of inactivity. You can move it to another computer by copying the file. | **Default, recommended.** |
| **Operating-system keyring** | Keychain on macOS, Credential Manager on Windows, Secret Service on Linux. No passphrase, but tied to your session on that computer, limits the size of an entry (SSH keys) and is not part of backup packages. | **Advanced, not recommended**; it will be removed in a later version. Choose it in **Settings → Where new secrets are stored**. |

Secrets already stored in the keyring keep working: when a session needs one, McFlyConnect reads the vault first, then the keyring. You can move them with [the migration](#migrate-your-secrets-from-the-keyring).

In **Settings**, the vault status shows the file name; hover over it to see the full path on your own computer. Avoid publishing that path in a screenshot, as it reveals your data folder.

## Create the vault

At the first launch (or whenever a secret has to be stored and no vault exists), McFlyConnect offers to create it:

1. Type a passphrase of **at least 12 characters** and confirm it.
2. Click **Create vault**. The vault is created and unlocked. **Later** leaves the application usable; the dialog comes back when a secret has to be stored. You can also click the padlock at the top.

**If you lose this passphrase, your secrets are lost: McFlyConnect cannot recover it.** Export a backup package regularly (see below).

## Unlock and lock

- If the vault exists and is locked, McFlyConnect offers to unlock it at start-up, and again when you open a session that uses a saved secret. **Later** dismisses the dialog.
- The padlock at the top shows the state (locked or unlocked); click it to lock the vault at once, or to unlock it. **Lock vault** in Settings does the same. Locking releases the key from memory; sessions that are already connected stay open.
- **Automatic lock:** after a period of inactivity in the application (**Settings → Lock the vault after inactivity**: 5, 15 by default, 30 or 60 minutes, or never), the vault locks itself.

## Migrate your secrets from the keyring

If saved sessions still point to secrets stored in the operating-system keyring, McFlyConnect offers to migrate them when the vault is unlocked; the button **Migrate my secrets from the keyring to the vault** in **Credential vault** does the same at any time.

- The dialog lists the **names** of the references concerned (never their values).
- Each secret is copied into the vault and **read back to verify the copy**. A secret already in the vault is never overwritten. A failure on one reference does not stop the others; the report shows how many were migrated, skipped and failed.
- The keyring is **left untouched** by default. Afterwards you can click **Remove from the keyring…** (after a confirmation) to delete the entries whose copy was verified.
- Secrets of an old installation under the previous name of the application (MobaRust) are looked for as well.

## Add a password

1. Open **Tools → Credential vault**.
2. In **Credential reference**, type a name made of letters, digits, dots, dashes and underscores, for example `admin-ssh-password`.
3. Type the password in **Secret**. **Show while typing** lets you check it.
4. **Storage backend** is the encrypted vault by default (the application asks you to create or unlock it if needed); **Operating-system keyring** is the advanced option.
5. Click **Save secret**. The fields are cleared.

To change a secret, enter the same reference with a new secret and save. To remove one, enter its reference and click **Delete reference**. The list **Registered credential references** shows the references, their state and whether a saved session uses them.

## Add an SSH key

1. In **Credential vault**, type a **Credential reference**, for example `deploy-key`, and choose the backend.
2. Under **SSH private key file**, enter the path of the key file (for example `~/.ssh/id_ed25519`), or click **Browse…** to choose it in the system file chooser (it opens in `~/.ssh` when that folder exists).
3. Click **Import key file into vault**. The file is read by the application and stored under the reference. The original file is not modified; delete or protect it yourself if you wish.

If the key itself has a passphrase, store that passphrase under another reference and give it in the session (see below), or leave it empty and McFlyConnect asks when you connect.

## Use the vault in a session

For a **password**: in the session editor, set **Method** to **Vault password reference** and type the reference (for example `admin-ssh-password`) in **Credential reference**. In Quick connect, choose **Password saved in the vault**. The **Set or replace this secret…** button of the editor stores a new secret for the reference in the backend chosen in Settings (the vault by default).

For an **SSH key**: set **Method** to **Private key path** and type `vault:` followed by the reference as the key path, for example:

```text
vault:deploy-key
```

If the key has a passphrase stored in the vault, put its reference in **Passphrase credential reference**.

## Back up the vault

- **Export a package** (**Settings → Export package…**) saves your sessions, settings and secrets in one encrypted file. See [Export and import a package](06-export-import-paquet.md). When you import a package that holds vault secrets on a computer with no vault yet, the import dialog can create the vault for you, or import everything except the secrets (you then define them in **Credential vault**).
- Or copy `vault.bin` (the path is shown in Settings under **Portable encrypted vault**). It stays protected by the same passphrase.

## Good practice

- Use a long, unique passphrase for the vault and another for each package.
- Lock the vault when you step away.
- Never put a password, token or private key in a session's notes, environment variables, startup command or macro text: these are not secret storage.
- Keep a copy of your package in a safe place, and remember that its password cannot be recovered.

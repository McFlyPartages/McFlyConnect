[English](04-coffre.md) · [Français](../fr/04-coffre.md)

# 4. The credential vault

The vault stores your passwords and SSH private keys so that you never type them in a session. A session only holds a **reference**, a name you chose such as `web-prod`. When it connects, the application reads the secret from the vault itself.

**Secrets are write-only.** Once saved, a secret is never shown again or sent back to the interface. You can replace it or delete it, not read it.

![The Credential vault dialog.](../images/vault-dialog.en.png)

At the top of the dialog, **Registered credential references** lists every reference known to the application: the references used by your saved sessions, even if nothing is stored for them yet, and those stored in the vault. Each row shows the reference, who uses it (**Used by** followed by the session names, or **Not used by any saved session**) and its state: **Stored · platform** or **Stored · portable**, or **No stored secret** in red when a session points to a reference that has no secret yet. The **Set…** button of a row fills in the form below for that reference so you only have to type the secret. The list never shows a secret.

## Two storage backends

| Backend | How it works | Good for |
| --- | --- | --- |
| **Encrypted portable vault** | One file (`vault.bin`) in the application data folder, protected by a passphrase you choose (AES-256-GCM, key derived with Argon2id). You must unlock it before use. | Keeping everything under your control, and moving the vault to another computer by copying the file. |
| **Platform secure store** | The system keyring: Keychain on macOS, Credential Manager on Windows, Secret Service on Linux. No passphrase to type; tied to your session on that computer. | Convenience on a single computer. System keyrings limit the size of an entry, which matters for SSH keys. |

For SSH keys, prefer the encrypted portable vault.

## Create the portable vault

1. Open **Settings** and go to **Portable encrypted vault**. The status shows **Not created**.
2. Type a passphrase in **Unlock passphrase**. It must have **at least 12 characters**. Choose a long, unique one.
3. Click **Create encrypted vault**. The vault is created and unlocked.

**Write your passphrase down somewhere safe: McFlyConnect cannot recover it.** If you forget it, the vault's contents are lost.

## Unlock and lock

- A vault that exists but is closed shows **Locked** in Settings. Type the passphrase in **Unlock passphrase** and click **Unlock**. The status becomes **Unlocked**.
- Click **Lock vault** to close it. The key is released from memory. Lock the vault whenever you leave the computer.
- While the vault is locked, sessions that depend on it cannot read their secret, and the portable backend cannot be chosen in the Credential vault dialog (**Encrypted portable vault (unlock in Settings)**).

## Add a password

1. Open **Tools → Credential vault**.
2. In **Credential reference**, type a name made of letters, digits, dots, dashes and underscores, for example `admin-ssh-password`.
3. Type the password in **Secret**. **Show while typing** lets you check it.
4. In **Storage backend**, choose **Encrypted portable vault** (unlocked first) or **Platform secure store**.
5. Click **Save secret**. The fields are cleared.

To change a secret, enter the same reference with a new secret and save. To remove one, enter its reference and click **Delete reference**. The list **Registered credential references** shows the references, their state and whether a saved session uses them.

## Add an SSH key

1. In **Credential vault**, type a **Credential reference**, for example `deploy-key`, and choose the backend.
2. Under **SSH private key file**, enter the path of the key file (for example `~/.ssh/id_ed25519`).
3. Click **Import key file into vault**. The file is read by the application and stored under the reference. The original file is not modified; delete or protect it yourself if you wish.

If the key itself has a passphrase, store that passphrase under another reference and give it in the session (see below), or leave it empty and McFlyConnect asks when you connect.

## Use the vault in a session

For a **password**: in the session editor, set **Method** to **Vault password reference** and type the reference (for example `admin-ssh-password`) in **Credential reference**. In Quick connect, choose **Password saved in the vault**. The **Set or replace this secret…** button of the editor stores a new secret for the reference in the platform secure store.

For an **SSH key**: set **Method** to **Private key path** and type `vault:` followed by the reference as the key path, for example:

```text
vault:deploy-key
```

If the key has a passphrase stored in the vault, put its reference in **Passphrase credential reference**.

## Back up the vault

- **Export a package** (**Settings → Export package…**) saves your sessions, settings and secrets in one encrypted file. See [Export and import a package](06-export-import-paquet.md).
- Or copy `vault.bin` (the path is shown in Settings under **Portable encrypted vault**). It stays protected by the same passphrase.

## Good practice

- Use a long, unique passphrase for the vault and another for each package.
- Lock the vault when you step away.
- Never put a password, token or private key in a session's notes, environment variables, startup command or macro text: these are not secret storage.
- Keep a copy of your package in a safe place, and remember that its password cannot be recovered.

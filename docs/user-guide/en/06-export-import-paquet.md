[English](06-export-import-paquet.md) · [Français](../fr/06-export-import-paquet.md)

# 6. Export and import a package

A **package** (`.mcfpkg` file) holds your whole setup in a single encrypted file. Use it to back up your work or to move to another computer.

## What a package contains

- your **sessions**,
- your **settings** (including the sections of the sidebar, the theme and the language),
- the **secrets** (passwords and SSH keys) that your sessions refer to, from the encrypted portable vault and from the system keyring,
- your **snippets** and **macros**.

The file is encrypted with a password you choose (Argon2id and AES-256-GCM). The password is not stored anywhere: **if you forget it, the package cannot be opened and the password cannot be recovered.**

## Export

![The Export a package dialog.](../images/export-package.en.png)

1. Open **Settings** and go to **Backup package**, then click **Export package…**.
2. If you use the portable vault and it is locked, the dialog first asks for the **Vault passphrase**: type it and click **Unlock vault**.
3. Enter a **Package password** (at least 12 characters) and confirm it in **Confirm password**.
4. Click **Choose location and export**, then choose where to save the file (the suggested name is `mcflyconnect.mcfpkg`).
5. McFlyConnect confirms with the number of sessions and secrets saved.

Store the file and its password separately, in a safe place.

## Import

1. Open **Settings → Backup package** and click **Import package…**, then choose the `.mcfpkg` file.
2. Type the **Package password** and click **Open package**. Nothing is changed yet.
3. The dialog summarises what the package brings: how many new sessions will be added, and how many items **already exist** on this computer.
4. For each existing item, choose **Keep current** or **Replace with imported**. The buttons next to **For all:** apply a choice to every item at once. Items are grouped as **Sessions**, **Settings**, **Secrets**, **Snippets** and **Macros**. By default everything is kept: nothing is overwritten unless you choose it.
5. Click **Import**.

![The conflicts screen of an import.](../images/import-conflicts.en.png)

The import is **all or nothing**: if something goes wrong, nothing is imported. New items are added; an item counts as a conflict when it has the same identifier, or (for sessions) the same name in the same section, as an existing one but is not identical.

### The vault and the import

If the package contains secrets of the portable vault:

- if the vault is **locked**, the import asks you to **Unlock vault** first;
- if the vault **does not exist yet** on this computer, the dialog offers three actions:
    - **Create vault and import** (main action): type a passphrase (at least 12 characters) and confirm it. The vault is created and unlocked, then the package is imported **with** its secrets in the same operation. If the import fails, nothing is kept: the vault that was just created is removed again, and your data is exactly as before.
    - **Import without secrets**: the sessions, sections, settings, snippets and macros are imported; the secrets of the package are **not** stored. The imported sessions keep their vault references (for example `vault:homelab_key`). At the end, a message lists the references that were left out (names only, never values): define them afterwards in **Credential vault**, or import the same package again once the vault exists.
    - **Cancel**.

A secret of the package that has the same name as a different secret you already hold elsewhere (for example in the system keyring, from before the vault) is also a conflict: nothing is overwritten or hidden unless you choose **Replace**. Importing never deletes anything from the system keyring. In every case the package file is not modified. When you import the same package a second time, sessions that are already present are not conflicts if identical, missing secrets are written, and a secret you defined by hand in the meantime is only replaced if you choose **Replace**.

## Back up and move to another computer

**Regular backup:** export a package from time to time and keep it with other backups. Test a restore once, so you know it works.

**Move to a new computer:**

1. On the old computer, export a package.
2. On the new computer, install McFlyConnect. If you use the portable vault, you can create it right from the import dialog (**Create vault and import**).
3. Copy the `.mcfpkg` file across and import it with its password.

Importing merges with the data already present and asks before replacing anything.

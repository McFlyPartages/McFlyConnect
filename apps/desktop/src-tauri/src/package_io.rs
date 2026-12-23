//! Export and import of a whole McFlyConnect setup as one encrypted file.
//!
//! The file format lives in `mcflyconnect_vault::sealed`; the content model and
//! merge rules in `mcflyconnect_store`. This module wires them to the live
//! stores and to the credential backends, and guarantees that an import is
//! all-or-nothing. Nothing here logs a password or a secret, and secrets never
//! reach the interface: it only sees names and counts.

use std::sync::Mutex;

use mcflyconnect_core::{AuthMethod, SessionRecord};
use mcflyconnect_store::{
    CredentialStoreKind, CredentialWrite, ImportConflict, ImportSummary, PackageContents, PackageCredential,
    MacroStore, Resolutions, SessionStore, SettingsStore, SnippetStore, merge_library, merge_package,
};
use mcflyconnect_vault::sealed::{open_package, seal_package, PACKAGE_MAX_BYTES};
use mcflyconnect_vault::{
    MIN_NEW_PASSPHRASE_CHARS, CredentialId, PlatformVault, PortableVault, SecretMaterial, VaultError,
};
use serde::Serialize;
use tauri::{Manager, State};
use zeroize::Zeroizing;

use crate::PortableVaultState;

/// Error strings the interface recognises to start a follow-up action.
pub const VAULT_LOCKED: &str = "VAULT_LOCKED";
pub const VAULT_MISSING: &str = "VAULT_MISSING";
pub const PASSPHRASES_DIFFER: &str = "The two passphrases do not match.";
pub const VAULT_EXISTS: &str = "A vault already exists on this computer: unlock it instead.";
const NO_PENDING: &str = "No package is open. Choose a package file first.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum VaultState {
    Unlocked,
    Locked,
    Missing,
}

/// Where credentials live, abstracted so the logic can be tested without a keyring.
pub trait CredentialBackend {
    fn get(&self, kind: CredentialStoreKind, id: &str) -> Option<Zeroizing<String>>;
    fn put(&mut self, kind: CredentialStoreKind, id: &str, secret: &str) -> Result<(), String>;
    fn remove(&mut self, kind: CredentialStoreKind, id: &str) -> Result<(), String>;
    fn portable_ids(&self) -> Vec<String>;
    fn vault_state(&self) -> VaultState;
    /// Creates and unlocks the portable vault (it must not exist yet), with the
    /// existing creation rules of the vault itself.
    fn create_vault(&mut self, passphrase: &str) -> Result<(), String>;
    /// Locks and removes a vault that [`create_vault`](Self::create_vault) just
    /// created, after a failed import. Only ever called on that new vault.
    fn discard_created_vault(&mut self) -> Result<(), String>;
}

fn push_auth_refs(auth: &AuthMethod, refs: &mut Vec<String>) {
    match auth {
        AuthMethod::Password { credential_ref }
        | AuthMethod::KeyboardInteractive { credential_ref } => {
            if !credential_ref.is_empty() {
                refs.push(credential_ref.clone());
            }
        }
        AuthMethod::PrivateKey {
            key_ref,
            credential_ref,
        } => {
            if let Some(reference) = key_ref.trim().strip_prefix("vault:") {
                refs.push(reference.to_owned());
            }
            if let Some(reference) = credential_ref {
                refs.push(reference.clone());
            }
        }
        AuthMethod::None | AuthMethod::Agent | AuthMethod::KeyboardInteractivePrompt => {}
    }
}

fn push_username_ref(username: &str, refs: &mut Vec<String>) {
    if let Ok(Some(id)) = mcflyconnect_vault::check_username_reference(username) {
        refs.push(id.to_string());
    }
}

fn referenced_credentials(sessions: &[SessionRecord]) -> Vec<String> {
    let mut refs = Vec::new();
    for session in sessions {
        push_auth_refs(&session.auth, &mut refs);
        push_username_ref(session.username.as_deref().unwrap_or_default(), &mut refs);
        for jump in &session.jump_host_profiles {
            push_auth_refs(&jump.auth, &mut refs);
            push_username_ref(&jump.username, &mut refs);
        }
        if let Some(gateway) = session
            .remote_desktop_profile
            .as_ref()
            .and_then(|profile| profile.gateway.as_ref())
        {
            if !gateway.credential_ref.is_empty() {
                refs.push(gateway.credential_ref.clone());
            }
            push_username_ref(&gateway.username, &mut refs);
        }
    }
    refs
}

/// Gathers sessions, settings and the secrets they need: every entry of the
/// encrypted vault, plus the keyring entries that sessions refer to.
pub fn build_package(
    sessions: &SessionStore,
    settings: &SettingsStore,
    snippets: &SnippetStore,
    macros: &MacroStore,
    credentials: &dyn CredentialBackend,
) -> Result<PackageContents, String> {
    if credentials.vault_state() == VaultState::Locked {
        return Err(VAULT_LOCKED.into());
    }
    let mut entries: Vec<PackageCredential> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for id in credentials.portable_ids() {
        if let Some(secret) = credentials.get(CredentialStoreKind::Portable, &id)
            && seen.insert((CredentialStoreKind::Portable, id.clone()))
        {
            entries.push(PackageCredential {
                store: CredentialStoreKind::Portable,
                id,
                secret,
            });
        }
    }
    for id in referenced_credentials(sessions.list()) {
        if seen.contains(&(CredentialStoreKind::Portable, id.clone())) {
            continue;
        }
        if let Some(secret) = credentials.get(CredentialStoreKind::Platform, &id)
            && seen.insert((CredentialStoreKind::Platform, id.clone()))
        {
            entries.push(PackageCredential {
                store: CredentialStoreKind::Platform,
                id,
                secret,
            });
        }
    }
    Ok(PackageContents::new(
        sessions.list().to_vec(),
        settings.get().clone(),
        entries,
    )
    .with_library(snippets.list().to_vec(), macros.list().to_vec()))
}

/// What the interface shows before the user settles conflicts. No secrets.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreview {
    pub conflicts: Vec<ImportConflict>,
    pub summary: ImportSummary,
    pub vault: VaultState,
    pub needs_vault: bool,
    /// How many secrets the package carries (a number only, never a value).
    pub secret_count: usize,
}

/// What an import changed. The secrets that were deliberately not stored are
/// listed by reference name only: a reference is not a secret.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    #[serde(flatten)]
    pub summary: ImportSummary,
    pub skipped_secrets: Vec<String>,
}

fn needs_portable(contents: &PackageContents) -> bool {
    contents
        .credentials
        .iter()
        .any(|credential| credential.store == CredentialStoreKind::Portable)
}

fn with_library_counts(
    mut summary: ImportSummary,
    library: &ImportSummary,
) -> ImportSummary {
    summary.snippets_added = library.snippets_added;
    summary.snippets_replaced = library.snippets_replaced;
    summary.snippets_kept = library.snippets_kept;
    summary.macros_added = library.macros_added;
    summary.macros_replaced = library.macros_replaced;
    summary.macros_kept = library.macros_kept;
    summary
}

pub fn preview_import(
    contents: &PackageContents,
    sessions: &SessionStore,
    settings: &SettingsStore,
    snippets: &SnippetStore,
    macros: &MacroStore,
    credentials: &dyn CredentialBackend,
) -> Result<ImportPreview, String> {
    let lookup = |kind, id: &str| credentials.get(kind, id);
    let mut outcome = merge_package(contents, sessions.list(), settings.get(), &lookup, None)
        .map_err(|error| error.to_string())?;
    let library = merge_library(contents, snippets.list(), macros.list(), None);
    outcome.conflicts.extend(library.conflicts);
    let vault = credentials.vault_state();
    Ok(ImportPreview {
        conflicts: outcome.conflicts,
        summary: with_library_counts(outcome.summary, &library.summary),
        vault,
        needs_vault: needs_portable(contents) && vault != VaultState::Unlocked,
        secret_count: contents.credentials.len(),
    })
}

/// Applies the merge all-or-nothing: everything is computed and validated
/// first, then written, and any failure puts the previous state back.
pub fn apply_import(
    contents: &PackageContents,
    resolutions: &Resolutions,
    sessions: &mut SessionStore,
    settings: &mut SettingsStore,
    snippets: &mut SnippetStore,
    macros: &mut MacroStore,
    credentials: &mut dyn CredentialBackend,
) -> Result<ImportSummary, String> {
    apply_import_with(contents, resolutions, false, sessions, settings, snippets, macros, credentials)
        .map(|result| result.summary)
}

/// Same as [`apply_import`], but with `skip_secrets` the user explicitly
/// chooses to import everything except the package's secrets: the vault is not
/// required, no secret is written, and the references that were left out are
/// reported. Sessions keep their vault references untouched.
#[allow(clippy::too_many_arguments)]
pub fn apply_import_with(
    contents: &PackageContents,
    resolutions: &Resolutions,
    skip_secrets: bool,
    sessions: &mut SessionStore,
    settings: &mut SettingsStore,
    snippets: &mut SnippetStore,
    macros: &mut MacroStore,
    credentials: &mut dyn CredentialBackend,
) -> Result<ImportResult, String> {
    if needs_portable(contents) && !skip_secrets {
        match credentials.vault_state() {
            VaultState::Unlocked => {}
            VaultState::Locked => return Err(VAULT_LOCKED.into()),
            VaultState::Missing => return Err(VAULT_MISSING.into()),
        }
    }
    let outcome = {
        let lookup = |kind, id: &str| credentials.get(kind, id);
        merge_package(
            contents,
            sessions.list(),
            settings.get(),
            &lookup,
            Some(resolutions),
        )
        .map_err(|error| error.to_string())?
    };
    let library = merge_library(contents, snippets.list(), macros.list(), Some(resolutions));
    // Reference names only; the secret values stay in `outcome` until dropped (zeroized).
    let skipped_secrets: Vec<String> = if skip_secrets {
        let mut ids: Vec<String> = outcome.credential_writes.iter().map(|write| write.id.clone()).collect();
        ids.sort();
        ids.dedup();
        ids
    } else {
        Vec::new()
    };
    let writes: &[CredentialWrite] = if skip_secrets { &[] } else { &outcome.credential_writes };
    for session in &outcome.sessions {
        session.validate().map_err(|error| error.to_string())?;
    }
    // A package must not put a password or key under a name read as a user name.
    let mut secret_refs = Vec::new();
    for session in &contents.sessions {
        push_auth_refs(&session.auth, &mut secret_refs);
        for jump in &session.jump_host_profiles {
            push_auth_refs(&jump.auth, &mut secret_refs);
        }
        if let Some(gateway) = session
            .remote_desktop_profile
            .as_ref()
            .and_then(|profile| profile.gateway.as_ref())
        {
            if !gateway.credential_ref.is_empty() {
                secret_refs.push(gateway.credential_ref.clone());
            }
        }
    }
    if let Some(write) = writes.iter().find(|write| {
        mcflyconnect_vault::is_reserved_username_entry(&write.id) && secret_refs.contains(&write.id)
    }) {
        return Err(format!(
            "this package uses \"{}\" for a password or key, but names starting with \"user-\" are reserved for user names",
            write.id
        ));
    }
    for snippet in &library.snippets {
        snippet.validate().map_err(|error| error.to_string())?;
    }
    for record in &library.macros {
        record.validate().map_err(|error| error.to_string())?;
    }
    outcome
        .settings
        .validate()
        .map_err(|error| error.to_string())?;

    let previous_sessions = sessions.list().to_vec();
    let previous_settings = settings.get().clone();
    let sessions_changed = outcome.sessions != previous_sessions;
    let settings_changed = outcome.settings != previous_settings;
    let previous_snippets = snippets.list().to_vec();
    let previous_macros = macros.list().to_vec();
    let snippets_changed = library.snippets != previous_snippets;
    let macros_changed = library.macros != previous_macros;

    if sessions_changed {
        sessions
            .replace_all(outcome.sessions)
            .map_err(|error| error.to_string())?;
    }
    if settings_changed && let Err(error) = settings.save(outcome.settings) {
        if sessions_changed {
            let _ = sessions.replace_all(previous_sessions);
        }
        return Err(error.to_string());
    }

    if snippets_changed && let Err(error) = snippets.replace_all(library.snippets) {
        if settings_changed {
            let _ = settings.save(previous_settings);
        }
        if sessions_changed {
            let _ = sessions.replace_all(previous_sessions);
        }
        return Err(error.to_string());
    }
    if macros_changed && let Err(error) = macros.replace_all(library.macros) {
        if snippets_changed {
            let _ = snippets.replace_all(previous_snippets);
        }
        if settings_changed {
            let _ = settings.save(previous_settings);
        }
        if sessions_changed {
            let _ = sessions.replace_all(previous_sessions);
        }
        return Err(error.to_string());
    }

    let mut written: Vec<(CredentialStoreKind, String, Option<Zeroizing<String>>)> = Vec::new();
    for write in writes {
        let before = credentials.get(write.store, &write.id);
        if let Err(error) = credentials.put(write.store, &write.id, &write.secret) {
            for (kind, id, before) in written.into_iter().rev() {
                let _ = match before {
                    Some(secret) => credentials.put(kind, &id, &secret),
                    None => credentials.remove(kind, &id),
                };
            }
            if macros_changed {
                let _ = macros.replace_all(previous_macros);
            }
            if snippets_changed {
                let _ = snippets.replace_all(previous_snippets);
            }
            if settings_changed {
                let _ = settings.save(previous_settings);
            }
            if sessions_changed {
                let _ = sessions.replace_all(previous_sessions);
            }
            return Err(error);
        }
        written.push((write.store, write.id.clone(), before));
    }
    let mut summary = with_library_counts(outcome.summary, &library.summary);
    if skip_secrets {
        summary.credentials_written = 0;
    }
    Ok(ImportResult { summary, skipped_secrets })
}

/// Import with the package's secrets into a vault created on the spot.
///
/// The passphrase and its confirmation are checked first. If the vault is
/// created but the import then fails, the new vault (empty: every write is
/// undone by the import itself) is locked and deleted, so a failed import
/// leaves exactly the state it found. If that cleanup itself fails, the
/// error says so and the vault stays, which is reported rather than hidden.
#[allow(clippy::too_many_arguments)]
pub fn import_creating_vault(
    contents: &PackageContents,
    resolutions: &Resolutions,
    passphrase: &str,
    confirmation: &str,
    sessions: &mut SessionStore,
    settings: &mut SettingsStore,
    snippets: &mut SnippetStore,
    macros: &mut MacroStore,
    credentials: &mut dyn CredentialBackend,
) -> Result<ImportResult, String> {
    if passphrase != confirmation {
        return Err(PASSPHRASES_DIFFER.into());
    }
    if passphrase.chars().count() < MIN_NEW_PASSPHRASE_CHARS {
        return Err(format!(
            "passphrase is too short: use at least {MIN_NEW_PASSPHRASE_CHARS} characters"
        ));
    }
    if credentials.vault_state() != VaultState::Missing {
        return Err(VAULT_EXISTS.into());
    }
    credentials.create_vault(passphrase)?;
    match apply_import_with(contents, resolutions, false, sessions, settings, snippets, macros, credentials) {
        Ok(result) => Ok(result),
        Err(error) => match credentials.discard_created_vault() {
            Ok(()) => Err(error),
            Err(cleanup) => Err(format!(
                "{error} The new vault could not be removed ({cleanup}); it exists and is empty."
            )),
        },
    }
}

pub fn friendly_open_error(error: &VaultError) -> String {
    match error {
        VaultError::PortableAuthenticationFailed => {
            "Wrong password, or the file was modified or is corrupted. Nothing was imported."
                .into()
        }
        VaultError::PackageFormat(_) => {
            "This file is not a valid McFlyConnect package. Nothing was imported.".into()
        }
        VaultError::PackageUnsupportedVersion(_) => {
            "This package was created by a newer version of McFlyConnect. Update the application to import it."
                .into()
        }
        VaultError::EmptyPassphrase => "Enter the package password.".into(),
        VaultError::PassphraseTooShort(min) => {
            format!("The password is too short: use at least {min} characters.")
        }
        VaultError::PortableFileTooLarge => "This file is too large to be a package.".into(),
        _ => "The package could not be opened.".into(),
    }
}

// ---- Live backend and Tauri commands -------------------------------------

struct LiveCredentials<'a> {
    platform: &'a PlatformVault,
    portable: &'a mut Option<PortableVault>,
    vault_file_exists: bool,
    vault_path: std::path::PathBuf,
    portable_enabled: bool,
}

impl CredentialBackend for LiveCredentials<'_> {
    fn get(&self, kind: CredentialStoreKind, id: &str) -> Option<Zeroizing<String>> {
        let id = CredentialId::new(id).ok()?;
        let secret = match kind {
            CredentialStoreKind::Portable => self.portable.as_ref()?.get(&id).ok()?,
            CredentialStoreKind::Platform => self.platform.get(&id).ok()?,
        };
        Some(Zeroizing::new(secret.as_str().to_owned()))
    }

    fn put(&mut self, kind: CredentialStoreKind, id: &str, secret: &str) -> Result<(), String> {
        let id = CredentialId::new(id).map_err(|error| error.to_string())?;
        let secret = SecretMaterial::new(secret);
        match kind {
            CredentialStoreKind::Portable => self
                .portable
                .as_mut()
                .ok_or_else(|| VAULT_LOCKED.to_owned())?
                .put(&id, secret)
                .map_err(|error| error.to_string()),
            CredentialStoreKind::Platform => self
                .platform
                .put(&id, &secret)
                .map_err(|error| error.to_string()),
        }
    }

    fn remove(&mut self, kind: CredentialStoreKind, id: &str) -> Result<(), String> {
        let id = CredentialId::new(id).map_err(|error| error.to_string())?;
        match kind {
            CredentialStoreKind::Portable => self
                .portable
                .as_mut()
                .ok_or_else(|| VAULT_LOCKED.to_owned())?
                .delete(&id)
                .map(|_| ())
                .map_err(|error| error.to_string()),
            CredentialStoreKind::Platform => self
                .platform
                .delete(&id)
                .map_err(|error| error.to_string()),
        }
    }

    fn portable_ids(&self) -> Vec<String> {
        self.portable
            .as_ref()
            .map(PortableVault::list_ids)
            .unwrap_or_default()
    }

    fn create_vault(&mut self, passphrase: &str) -> Result<(), String> {
        if !self.portable_enabled {
            return Err("portable mode is disabled; place portable.flag beside the executable".into());
        }
        let secret = SecretMaterial::new(passphrase);
        let vault = PortableVault::create(&self.vault_path, &secret).map_err(|error| error.to_string())?;
        *self.portable = Some(vault);
        self.vault_file_exists = true;
        Ok(())
    }

    fn discard_created_vault(&mut self) -> Result<(), String> {
        *self.portable = None;
        self.vault_file_exists = false;
        match std::fs::remove_file(&self.vault_path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err("file could not be deleted".into()),
        }
    }

    fn vault_state(&self) -> VaultState {
        if self.portable.is_some() {
            VaultState::Unlocked
        } else if self.vault_file_exists {
            VaultState::Locked
        } else {
            VaultState::Missing
        }
    }
}

/// A package waiting between the steps of an import. Secrets stay in native
/// memory (zeroized on drop); the interface never receives them.
enum Pending {
    Sealed(Vec<u8>),
    Opened(Box<PackageContents>),
}

#[derive(Default)]
pub struct PackageImportState(Mutex<Option<Pending>>);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackageExportReport {
    pub saved: bool,
    pub sessions: usize,
    pub credentials: usize,
}

/// Runs `action` with the session store, settings store and live credentials locked.
fn with_live<T>(
    app: &tauri::AppHandle,
    action: impl FnOnce(
        &mut SessionStore,
        &mut SettingsStore,
        &mut SnippetStore,
        &mut MacroStore,
        &mut LiveCredentials<'_>,
    ) -> Result<T, String>,
) -> Result<T, String> {
    let sessions_state = app.state::<Mutex<SessionStore>>();
    let settings_state = app.state::<Mutex<SettingsStore>>();
    let snippets_state = app.state::<Mutex<SnippetStore>>();
    let macros_state = app.state::<Mutex<MacroStore>>();
    let portable_state = app.state::<PortableVaultState>();
    let platform = app.state::<PlatformVault>();
    let mut sessions = sessions_state
        .lock()
        .map_err(|_| "session store lock poisoned".to_owned())?;
    let mut settings = settings_state
        .lock()
        .map_err(|_| "settings store lock poisoned".to_owned())?;
    let mut snippets = snippets_state
        .lock()
        .map_err(|_| "snippet store lock poisoned".to_owned())?;
    let mut macros = macros_state
        .lock()
        .map_err(|_| "macro store lock poisoned".to_owned())?;
    let mut portable = portable_state
        .vault
        .lock()
        .map_err(|_| "portable vault state lock poisoned".to_owned())?;
    let mut live = LiveCredentials {
        platform: platform.inner(),
        portable: &mut *portable,
        vault_file_exists: portable_state.path.is_file(),
        vault_path: portable_state.path.clone(),
        portable_enabled: portable_state.enabled,
    };
    action(&mut sessions, &mut settings, &mut snippets, &mut macros, &mut live)
}

fn write_package_file(path: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
    use std::io::Write;
    let parent = path
        .parent()
        .ok_or("Choose a local destination folder.")?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent).map_err(|_| {
        "Could not create a file in that folder. Check its permissions and free space."
    })?;
    temporary
        .write_all(bytes)
        .and_then(|()| temporary.as_file().sync_all())
        .map_err(|_| "Could not finish saving the package. Check available disk space.")?;
    temporary
        .persist(path)
        .map_err(|_| "Could not save the package at that location.")?;
    Ok(())
}

/// Exports the whole setup. The interface must have unlocked the vault first
/// when one exists (`VAULT_LOCKED` otherwise).
#[tauri::command]
pub async fn package_export(
    app: tauri::AppHandle,
    window: tauri::Window,
    password: Zeroizing<String>,
) -> Result<PackageExportReport, String> {
    if password.is_empty() {
        return Err("Enter a password for the package.".into());
    }
    // Check the vault and collect the content before asking where to save.
    let handle = app.clone();
    let contents = tauri::async_runtime::spawn_blocking(move || {
        with_live(&handle, |sessions, settings, snippets, macros, credentials| {
            build_package(sessions, settings, snippets, macros, credentials)
        })
    })
    .await
    .map_err(|_| "The export could not finish.".to_owned())??;
    let report_sessions = contents.sessions.len();
    let report_credentials = contents.credentials.len();

    let Some(file) = rfd::AsyncFileDialog::new()
        .set_parent(&window)
        .set_title("Save the McFlyConnect package")
        .set_file_name("mcflyconnect.mcfpkg")
        .add_filter("McFlyConnect package", &["mcfpkg"])
        .save_file()
        .await
    else {
        return Ok(PackageExportReport {
            saved: false,
            sessions: 0,
            credentials: 0,
        });
    };
    let path = file.path().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        let plaintext = contents.to_json_bytes().map_err(|error| error.to_string())?;
        let sealed = seal_package(&SecretMaterial::from_zeroizing(password), &plaintext)
            .map_err(|error| friendly_open_error(&error))?;
        write_package_file(&path, &sealed)
    })
    .await
    .map_err(|_| "The export could not finish.".to_owned())??;
    Ok(PackageExportReport {
        saved: true,
        sessions: report_sessions,
        credentials: report_credentials,
    })
}

/// Lets the user choose a package and holds its (still encrypted) bytes.
/// Returns the file name, or `None` when the dialog was cancelled.
#[tauri::command]
pub async fn package_import_pick(
    window: tauri::Window,
    state: State<'_, PackageImportState>,
) -> Result<Option<String>, String> {
    let Some(file) = rfd::AsyncFileDialog::new()
        .set_parent(&window)
        .set_title("Choose a McFlyConnect package")
        .add_filter("McFlyConnect package", &["mcfpkg"])
        .pick_file()
        .await
    else {
        return Ok(None);
    };
    let path = file.path().to_owned();
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let bytes = tauri::async_runtime::spawn_blocking(move || -> Result<Vec<u8>, String> {
        use std::io::Read;
        let reader = std::fs::File::open(&path)
            .map_err(|_| "The package file could not be read.".to_owned())?;
        let mut bytes = Vec::new();
        reader
            .take(PACKAGE_MAX_BYTES as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| "The package file could not be read.".to_owned())?;
        if bytes.len() > PACKAGE_MAX_BYTES {
            return Err("This file is too large to be a package.".into());
        }
        Ok(bytes)
    })
    .await
    .map_err(|_| "The package file could not be read.".to_owned())??;
    *state
        .0
        .lock()
        .map_err(|_| "package state lock poisoned".to_owned())? = Some(Pending::Sealed(bytes));
    Ok(Some(name))
}

/// Decrypts the chosen package. A wrong password keeps the file selected so
/// the user can retry; nothing is written.
#[tauri::command]
pub async fn package_import_open(
    app: tauri::AppHandle,
    password: Zeroizing<String>,
) -> Result<ImportPreview, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<PackageImportState>();
        let sealed = {
            let pending = state
                .0
                .lock()
                .map_err(|_| "package state lock poisoned".to_owned())?;
            match pending.as_ref() {
                Some(Pending::Sealed(bytes)) => bytes.clone(),
                Some(Pending::Opened(_)) => {
                    return Err("This package is already open.".to_owned());
                }
                None => return Err(NO_PENDING.to_owned()),
            }
        };
        let plaintext = open_package(&SecretMaterial::from_zeroizing(password), &sealed)
            .map_err(|error| friendly_open_error(&error))?;
        let contents = PackageContents::from_json_bytes(&plaintext)
            .map_err(|_| "The package content is not valid. Nothing was imported.".to_owned())?;
        let preview = with_live(&app, |sessions, settings, snippets, macros, credentials| {
            preview_import(&contents, sessions, settings, snippets, macros, credentials)
        })?;
        *state
            .0
            .lock()
            .map_err(|_| "package state lock poisoned".to_owned())? =
            Some(Pending::Opened(Box::new(contents)));
        Ok(preview)
    })
    .await
    .map_err(|_| "The package could not be opened.".to_owned())?
}

/// Recomputes the preview, for example after the vault was unlocked.
#[tauri::command]
pub async fn package_import_preview(app: tauri::AppHandle) -> Result<ImportPreview, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<PackageImportState>();
        let pending = state
            .0
            .lock()
            .map_err(|_| "package state lock poisoned".to_owned())?;
        let Some(Pending::Opened(contents)) = pending.as_ref() else {
            return Err(NO_PENDING.to_owned());
        };
        with_live(&app, |sessions, settings, snippets, macros, credentials| {
            preview_import(contents, sessions, settings, snippets, macros, credentials)
        })
    })
    .await
    .map_err(|_| "The package could not be read.".to_owned())?
}

#[tauri::command]
pub async fn package_import_apply(
    app: tauri::AppHandle,
    resolutions: Resolutions,
    skip_secrets: Option<bool>,
    vault_passphrase: Option<Zeroizing<String>>,
    vault_confirmation: Option<Zeroizing<String>>,
) -> Result<ImportResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<PackageImportState>();
        let mut pending = state
            .0
            .lock()
            .map_err(|_| "package state lock poisoned".to_owned())?;
        let Some(Pending::Opened(contents)) = pending.as_ref() else {
            return Err(NO_PENDING.to_owned());
        };
        let skip_secrets = skip_secrets.unwrap_or(false);
        let result = with_live(&app, |sessions, settings, snippets, macros, credentials| {
            match (&vault_passphrase, &vault_confirmation) {
                (Some(passphrase), Some(confirmation)) if !skip_secrets => import_creating_vault(
                    contents, &resolutions, passphrase, confirmation, sessions, settings, snippets, macros, credentials,
                ),
                (Some(_), None) | (None, Some(_)) => Err(PASSPHRASES_DIFFER.to_owned()),
                _ => apply_import_with(contents, &resolutions, skip_secrets, sessions, settings, snippets, macros, credentials),
            }
        })?;
        *pending = None;
        Ok(result)
    })
    .await
    .map_err(|_| "The import could not finish.".to_owned())?
}

#[tauri::command]
pub fn package_import_cancel(state: State<'_, PackageImportState>) -> Result<(), String> {
    *state
        .0
        .lock()
        .map_err(|_| "package state lock poisoned".to_owned())? = None;
    Ok(())
}

/// Used by the export dialog to decide whether to ask for the vault first.
#[tauri::command]
pub fn package_vault_state(app: tauri::AppHandle) -> Result<VaultState, String> {
    with_live(&app, |_, _, _, _, credentials| Ok(credentials.vault_state()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use mcflyconnect_store::Resolution;
    use std::collections::BTreeMap;

    #[derive(Default)]
    struct Fake {
        portable: BTreeMap<String, String>,
        platform: BTreeMap<String, String>,
        state: Option<VaultState>,
        fail_on: Option<String>,
        fail_create: bool,
        created: bool,
    }

    impl CredentialBackend for Fake {
        fn get(&self, kind: CredentialStoreKind, id: &str) -> Option<Zeroizing<String>> {
            let map = match kind {
                CredentialStoreKind::Portable => &self.portable,
                CredentialStoreKind::Platform => &self.platform,
            };
            map.get(id).map(|value| Zeroizing::new(value.clone()))
        }
        fn put(&mut self, kind: CredentialStoreKind, id: &str, secret: &str) -> Result<(), String> {
            if self.fail_on.as_deref() == Some(id) {
                return Err("keyring unavailable".into());
            }
            let map = match kind {
                CredentialStoreKind::Portable => &mut self.portable,
                CredentialStoreKind::Platform => &mut self.platform,
            };
            map.insert(id.into(), secret.into());
            Ok(())
        }
        fn remove(&mut self, kind: CredentialStoreKind, id: &str) -> Result<(), String> {
            let map = match kind {
                CredentialStoreKind::Portable => &mut self.portable,
                CredentialStoreKind::Platform => &mut self.platform,
            };
            map.remove(id);
            Ok(())
        }
        fn portable_ids(&self) -> Vec<String> {
            self.portable.keys().cloned().collect()
        }
        fn vault_state(&self) -> VaultState {
            self.state.unwrap_or(VaultState::Unlocked)
        }
        fn create_vault(&mut self, _passphrase: &str) -> Result<(), String> {
            if self.fail_create {
                return Err("disk full".into());
            }
            self.state = Some(VaultState::Unlocked);
            self.created = true;
            Ok(())
        }
        fn discard_created_vault(&mut self) -> Result<(), String> {
            self.state = Some(VaultState::Missing);
            self.created = false;
            self.portable.clear();
            Ok(())
        }
    }

    struct Lib {
        snippets: SnippetStore,
        macros: MacroStore,
    }

    fn lib_in(dir: &std::path::Path) -> Lib {
        Lib {
            snippets: SnippetStore::open(dir.join("snippets.json")).unwrap(),
            macros: MacroStore::open(dir.join("macros.json")).unwrap(),
        }
    }

    /// A throw-away library for tests that do not care about it.
    fn lib() -> Lib {
        lib_in(&tempfile::tempdir().unwrap().keep())
    }

    fn stores(dir: &std::path::Path) -> (SessionStore, SettingsStore) {
        (
            SessionStore::open(dir.join("sessions.json")).unwrap(),
            SettingsStore::open(dir.join("settings.json")).unwrap(),
        )
    }

    fn password_session(name: &str, reference: &str) -> SessionRecord {
        let mut session = SessionRecord::local_terminal(name);
        session.auth = AuthMethod::Password {
            credential_ref: reference.into(),
        };
        session
    }

    /// Exports `source` and returns the sealed package as the file would hold it.
    fn export_bytes(
        sessions: &SessionStore,
        settings: &SettingsStore,
        credentials: &Fake,
        password: &str,
    ) -> Vec<u8> {
        let contents = build_package(sessions, settings, &lib().snippets, &lib().macros, credentials).unwrap();
        seal_package(
            &SecretMaterial::new(password),
            &contents.to_json_bytes().unwrap(),
        )
        .unwrap()
    }

    fn open_bytes(bytes: &[u8], password: &str) -> Result<PackageContents, String> {
        let plaintext = open_package(&SecretMaterial::new(password), bytes)
            .map_err(|error| friendly_open_error(&error))?;
        PackageContents::from_json_bytes(&plaintext).map_err(|error| error.to_string())
    }

    #[test]
    fn export_then_import_round_trips_sessions_settings_and_secrets() {
        let source_dir = tempfile::tempdir().unwrap();
        let (mut sessions, mut settings) = stores(source_dir.path());
        sessions.save(password_session("web", "web-pw")).unwrap();
        let mut key_session = SessionRecord::local_terminal("db");
        key_session.auth = AuthMethod::PrivateKey {
            key_ref: "vault:db-key".into(),
            credential_ref: None,
        };
        sessions.save(key_session).unwrap();
        let mut changed = settings.get().clone();
        changed.general.sections = vec!["Lab".into(), "Lab/VMs".into()];
        changed.general.confirm_multiline_paste = false;
        settings.save(changed).unwrap();
        let mut credentials = Fake::default();
        credentials.platform.insert("web-pw".into(), "pw-secret".into());
        credentials.portable.insert("db-key".into(), "PRIVATE-KEY-TEXT".into());
        credentials.platform.insert("unrelated".into(), "not exported".into());

        let file = export_bytes(&sessions, &settings, &credentials, "export-password");
        assert!(!file.windows(9).any(|w| w == b"pw-secret"));
        assert!(!file.windows(7).any(|w| w == b"web-pw"), "references are encrypted too");

        let target_dir = tempfile::tempdir().unwrap();
        let (mut sessions2, mut settings2) = stores(target_dir.path());
        let mut credentials2 = Fake::default();
        let contents = open_bytes(&file, "export-password").unwrap();
        let summary = apply_import(
            &contents,
            &Resolutions::all(Resolution::Replace),
            &mut sessions2,
            &mut settings2,
            &mut lib().snippets, &mut lib().macros, &mut credentials2
        )
        .unwrap();
        assert_eq!(summary.sessions_added, 2);
        assert_eq!(sessions2.list(), sessions.list());
        assert_eq!(settings2.get(), settings.get());
        assert_eq!(credentials2.platform.get("web-pw").map(String::as_str), Some("pw-secret"));
        assert_eq!(credentials2.portable.get("db-key").map(String::as_str), Some("PRIVATE-KEY-TEXT"));
        assert!(!credentials2.platform.contains_key("unrelated"));

        // The result is on disk, not only in memory.
        let (reopened, reopened_settings) = stores(target_dir.path());
        assert_eq!(reopened.list(), sessions.list());
        assert_eq!(reopened_settings.get(), settings.get());
    }

    #[test]
    fn wrong_password_and_altered_file_import_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let (mut sessions, settings) = stores(dir.path());
        sessions.save(password_session("web", "web-pw")).unwrap();
        let mut credentials = Fake::default();
        credentials.platform.insert("web-pw".into(), "pw-secret".into());
        let file = export_bytes(&sessions, &settings, &credentials, "right-password-12");

        let wrong = open_bytes(&file, "wrong").unwrap_err();
        assert!(wrong.contains("Wrong password"), "{wrong}");
        let mut altered = file.clone();
        let last = altered.len() - 1;
        altered[last] ^= 1;
        let tampered = open_bytes(&altered, "right-password-12").unwrap_err();
        assert!(tampered.contains("Wrong password, or the file was modified"), "{tampered}");
        let foreign = open_bytes(b"just some text file, not a package at all", "right-password-12").unwrap_err();
        assert!(foreign.contains("not a valid McFlyConnect package"), "{foreign}");
    }

    #[test]
    fn snippets_and_macros_travel_merge_and_old_packages_leave_them_alone() {
        let source_dir = tempfile::tempdir().unwrap();
        let (sessions, settings) = stores(source_dir.path());
        let mut source = lib_in(source_dir.path());
        let shared = mcflyconnect_core::SnippetRecord::new("df", "df -h");
        source.snippets.save(shared.clone()).unwrap();
        source
            .snippets
            .save(mcflyconnect_core::SnippetRecord::new("only-imported", "uptime"))
            .unwrap();
        let macro_json = format!(
            r#"{{"id":"{}","title":"deploy","description":"","tags":[],"actions":[{{"kind":"sendText","text":"ls"}}]}}"#,
            uuid::Uuid::new_v4()
        );
        source.macros.save(serde_json::from_str(&macro_json).unwrap()).unwrap();
        let contents = build_package(&sessions, &settings, &source.snippets, &source.macros, &Fake::default()).unwrap();
        let sealed = seal_package(&SecretMaterial::new("test-password-12"), &contents.to_json_bytes().unwrap()).unwrap();
        let contents = open_bytes(&sealed, "test-password-12").unwrap();
        assert_eq!((contents.snippets.len(), contents.macros.len()), (2, 1));

        let make_target = |dir: &std::path::Path| {
            let (sessions, settings) = stores(dir);
            let mut target = lib_in(dir);
            let mut local = shared.clone();
            local.command = "df -h /local".into();
            target.snippets.save(local).unwrap();
            (sessions, settings, target)
        };

        let dir = tempfile::tempdir().unwrap();
        let (mut sessions, mut settings, mut target) = make_target(dir.path());
        let preview = preview_import(&contents, &sessions, &settings, &target.snippets, &target.macros, &Fake::default()).unwrap();
        assert_eq!(preview.conflicts.len(), 1, "only the df snippet clashes");
        apply_import(&contents, &Resolutions::all(Resolution::Keep), &mut sessions, &mut settings, &mut target.snippets, &mut target.macros, &mut Fake::default()).unwrap();
        assert_eq!(target.snippets.list().len(), 2);
        assert_eq!(target.snippets.list().iter().find(|s| s.title == "df").unwrap().command, "df -h /local");
        assert_eq!(target.macros.list().len(), 1);
        let reopened = lib_in(dir.path());
        assert_eq!((reopened.snippets.list().len(), reopened.macros.list().len()), (2, 1), "persisted");

        let dir2 = tempfile::tempdir().unwrap();
        let (mut sessions, mut settings, mut target) = make_target(dir2.path());
        let summary = apply_import(&contents, &Resolutions::all(Resolution::Replace), &mut sessions, &mut settings, &mut target.snippets, &mut target.macros, &mut Fake::default()).unwrap();
        assert_eq!(summary.snippets_replaced, 1);
        assert_eq!(target.snippets.list().iter().find(|s| s.title == "df").unwrap().command, "df -h");

        // A package made before snippets/macros existed imports fine and leaves them untouched.
        let old = PackageContents::new(Vec::new(), settings.get().clone(), Vec::new());
        let old_text = String::from_utf8(old.to_json_bytes().unwrap().to_vec()).unwrap();
        assert!(!old_text.contains("snippets"));
        let old = PackageContents::from_json_bytes(old_text.as_bytes()).unwrap();
        let dir3 = tempfile::tempdir().unwrap();
        let (mut sessions, mut settings, mut target) = make_target(dir3.path());
        apply_import(&old, &Resolutions::all(Resolution::Replace), &mut sessions, &mut settings, &mut target.snippets, &mut target.macros, &mut Fake::default()).unwrap();
        assert_eq!(target.snippets.list().len(), 1);
        assert_eq!(target.snippets.list()[0].command, "df -h /local");
    }

    #[test]
    fn a_newer_package_version_gets_a_clear_message() {
        let dir = tempfile::tempdir().unwrap();
        let (sessions, settings) = stores(dir.path());
        let mut file = export_bytes(&sessions, &settings, &Fake::default(), "test-password-12");
        file[9] = 7;
        let message = open_bytes(&file, "test-password-12").unwrap_err();
        assert!(message.contains("newer version"), "{message}");
    }

    #[test]
    fn conflicts_follow_the_user_choice_and_merge_with_existing_data() {
        let source_dir = tempfile::tempdir().unwrap();
        let (mut source, source_settings) = stores(source_dir.path());
        let shared = password_session("shared", "shared-pw");
        source.save(shared.clone()).unwrap();
        source.save(password_session("only-imported", "imp-pw")).unwrap();
        let mut source_credentials = Fake::default();
        source_credentials.platform.insert("shared-pw".into(), "imported-secret".into());
        source_credentials.platform.insert("imp-pw".into(), "imp-secret".into());
        let file = export_bytes(&source, &source_settings, &source_credentials, "test-password-12");

        let make_target = |dir: &std::path::Path| {
            let (mut sessions, settings) = stores(dir);
            let mut local = shared.clone();
            local.notes = Some("local version".into());
            sessions.save(local).unwrap();
            sessions.save(password_session("only-local", "loc-pw")).unwrap();
            let mut credentials = Fake::default();
            credentials.platform.insert("shared-pw".into(), "local-secret".into());
            (sessions, settings, credentials)
        };
        let contents = open_bytes(&file, "test-password-12").unwrap();

        let dir = tempfile::tempdir().unwrap();
        let (mut sessions, mut settings, mut credentials) = make_target(dir.path());
        let preview = preview_import(&contents, &sessions, &settings, &lib().snippets, &lib().macros, &credentials).unwrap();
        assert_eq!(preview.conflicts.len(), 2, "the session and its vault entry");
        apply_import(&contents, &Resolutions::all(Resolution::Keep), &mut sessions, &mut settings, &mut lib().snippets, &mut lib().macros, &mut credentials).unwrap();
        assert_eq!(sessions.list().len(), 3);
        assert_eq!(
            sessions.list().iter().find(|s| s.name == "shared").unwrap().notes.as_deref(),
            Some("local version")
        );
        assert_eq!(credentials.platform["shared-pw"], "local-secret");
        assert_eq!(credentials.platform["imp-pw"], "imp-secret");

        let dir2 = tempfile::tempdir().unwrap();
        let (mut sessions, mut settings, mut credentials) = make_target(dir2.path());
        apply_import(&contents, &Resolutions::all(Resolution::Replace), &mut sessions, &mut settings, &mut lib().snippets, &mut lib().macros, &mut credentials).unwrap();
        assert_eq!(sessions.list().len(), 3);
        assert_eq!(
            sessions.list().iter().find(|s| s.name == "shared").unwrap().notes,
            None
        );
        assert_eq!(credentials.platform["shared-pw"], "imported-secret");
    }

    #[test]
    fn a_failing_secret_write_rolls_back_sessions_settings_and_earlier_secrets() {
        let source_dir = tempfile::tempdir().unwrap();
        let (mut source, mut source_settings) = stores(source_dir.path());
        source.save(password_session("new", "a-pw")).unwrap();
        let mut changed = source_settings.get().clone();
        changed.general.sections = vec!["Imported".into()];
        source_settings.save(changed).unwrap();
        let mut source_credentials = Fake::default();
        source_credentials.platform.insert("a-pw".into(), "a".into());
        source_credentials.platform.insert("z-pw".into(), "z".into());
        let mut contents = open_bytes(
            &export_bytes(&source, &source_settings, &source_credentials, "test-password-12"),
            "test-password-12",
        )
        .unwrap();
        contents.sessions[0] = password_session("new", "z-pw");
        contents.credentials.push(PackageCredential {
            store: CredentialStoreKind::Platform,
            id: "z-pw".into(),
            secret: Zeroizing::new("z".into()),
        });

        let dir = tempfile::tempdir().unwrap();
        let (mut sessions, mut settings) = stores(dir.path());
        sessions.save(password_session("existing", "e-pw")).unwrap();
        let before_sessions = sessions.list().to_vec();
        let before_settings = settings.get().clone();
        let mut credentials = Fake {
            fail_on: Some("z-pw".into()),
            ..Fake::default()
        };
        let error = apply_import(&contents, &Resolutions::all(Resolution::Keep), &mut sessions, &mut settings, &mut lib().snippets, &mut lib().macros, &mut credentials).unwrap_err();
        assert!(error.contains("keyring unavailable"));
        assert_eq!(sessions.list(), before_sessions);
        assert_eq!(settings.get(), &before_settings);
        assert!(credentials.platform.is_empty(), "the first secret was removed again");
        let (reopened, reopened_settings) = stores(dir.path());
        assert_eq!(reopened.list(), before_sessions);
        assert_eq!(reopened_settings.get(), &before_settings);
    }

    #[test]
    fn export_requires_an_unlocked_vault_and_import_asks_for_it() {
        let dir = tempfile::tempdir().unwrap();
        let (sessions, settings) = stores(dir.path());
        let locked = Fake {
            state: Some(VaultState::Locked),
            ..Fake::default()
        };
        assert_eq!(build_package(&sessions, &settings, &lib().snippets, &lib().macros, &locked).unwrap_err(), VAULT_LOCKED);

        let mut unlocked = Fake::default();
        unlocked.portable.insert("k".into(), "secret".into());
        let contents = open_bytes(&export_bytes(&sessions, &settings, &unlocked, "test-password-12"), "test-password-12").unwrap();

        let target = tempfile::tempdir().unwrap();
        let (mut sessions2, mut settings2) = stores(target.path());
        for (state, code) in [(VaultState::Locked, VAULT_LOCKED), (VaultState::Missing, VAULT_MISSING)] {
            let mut backend = Fake { state: Some(state), ..Fake::default() };
            let preview = preview_import(&contents, &sessions2, &settings2, &lib().snippets, &lib().macros, &backend).unwrap();
            assert!(preview.needs_vault);
            let error = apply_import(&contents, &Resolutions::all(Resolution::Keep), &mut sessions2, &mut settings2, &mut lib().snippets, &mut lib().macros, &mut backend).unwrap_err();
            assert_eq!(error, code);
            assert!(backend.portable.is_empty());
        }
    }

    #[test]
    fn referenced_credentials_cover_keys_jump_hosts_and_gateways() {
        let mut session = SessionRecord::local_terminal("x");
        session.auth = AuthMethod::PrivateKey {
            key_ref: "vault:k1".into(),
            credential_ref: Some("k1-pass".into()),
        };
        let refs = referenced_credentials(&[session]);
        assert_eq!(refs, vec!["k1".to_owned(), "k1-pass".to_owned()]);
    }

    /// A package as a fresh export would hold it: two sessions, sections, a
    /// platform (keyring) secret and a portable (vault) secret.
    fn homelab_contents() -> PackageContents {
        let source_dir = tempfile::tempdir().unwrap();
        let (mut sessions, mut settings) = stores(source_dir.path());
        sessions.save(password_session("web", "web-pw")).unwrap();
        let mut key_session = SessionRecord::local_terminal("db");
        key_session.auth = AuthMethod::PrivateKey {
            key_ref: "vault:db-key".into(),
            credential_ref: None,
        };
        sessions.save(key_session).unwrap();
        let mut changed = settings.get().clone();
        changed.general.sections = vec!["Lab".into()];
        settings.save(changed).unwrap();
        let mut credentials = Fake::default();
        credentials.platform.insert("web-pw".into(), "SENTINEL-pw".into());
        credentials.portable.insert("db-key".into(), "SENTINEL-key".into());
        open_bytes(&export_bytes(&sessions, &settings, &credentials, "export-password"), "export-password").unwrap()
    }

    fn missing_vault() -> Fake {
        Fake {
            state: Some(VaultState::Missing),
            ..Fake::default()
        }
    }

    #[test]
    fn import_without_secrets_works_without_a_vault_and_reports_the_references_left_out() {
        let contents = homelab_contents();
        let dir = tempfile::tempdir().unwrap();
        let (mut sessions, mut settings) = stores(dir.path());
        let mut backend = missing_vault();
        let mut library = lib_in(dir.path());

        // Without the explicit choice the refusal stays.
        let refused = apply_import(&contents, &Resolutions::all(Resolution::Keep), &mut sessions, &mut settings, &mut library.snippets, &mut library.macros, &mut backend).unwrap_err();
        assert_eq!(refused, VAULT_MISSING);
        assert!(sessions.list().is_empty());

        let result = apply_import_with(&contents, &Resolutions::all(Resolution::Keep), true, &mut sessions, &mut settings, &mut library.snippets, &mut library.macros, &mut backend).unwrap();
        assert_eq!(result.summary.sessions_added, 2);
        assert_eq!(result.summary.credentials_written, 0);
        assert_eq!(settings.get().general.sections, vec!["Lab".to_owned()]);
        assert_eq!(result.skipped_secrets, vec!["db-key".to_owned(), "web-pw".to_owned()]);
        assert!(backend.portable.is_empty() && backend.platform.is_empty(), "no secret was written anywhere");
        // Sessions keep their references untouched.
        let db = sessions.list().iter().find(|s| s.name == "db").unwrap();
        assert!(matches!(&db.auth, AuthMethod::PrivateKey { key_ref, .. } if key_ref == "vault:db-key"));
        // The report and the stores on disk hold references, never values.
        let report = serde_json::to_string(&result).unwrap();
        assert!(!report.contains("SENTINEL"));
        let on_disk = std::fs::read_to_string(dir.path().join("sessions.json")).unwrap();
        assert!(!on_disk.contains("SENTINEL"));
    }

    #[test]
    fn import_without_secrets_is_all_or_nothing() {
        let mut contents = homelab_contents();
        contents.sessions[1].name = String::new(); // fails validation
        let dir = tempfile::tempdir().unwrap();
        let (mut sessions, mut settings) = stores(dir.path());
        sessions.save(password_session("existing", "e-pw")).unwrap();
        let before = sessions.list().to_vec();
        let mut backend = missing_vault();
        let mut library = lib_in(dir.path());
        let error = apply_import_with(&contents, &Resolutions::all(Resolution::Keep), true, &mut sessions, &mut settings, &mut library.snippets, &mut library.macros, &mut backend);
        assert!(error.is_err());
        assert_eq!(sessions.list(), before);
        assert!(settings.get().general.sections.is_empty());
        let (reopened, _) = stores(dir.path());
        assert_eq!(reopened.list(), before);
    }

    #[test]
    fn a_second_import_after_the_vault_exists_writes_missing_secrets_and_asks_before_overwriting() {
        let contents = homelab_contents();
        let dir = tempfile::tempdir().unwrap();
        let (mut sessions, mut settings) = stores(dir.path());
        let mut library = lib_in(dir.path());
        let mut backend = missing_vault();
        apply_import_with(&contents, &Resolutions::all(Resolution::Keep), true, &mut sessions, &mut settings, &mut library.snippets, &mut library.macros, &mut backend).unwrap();

        // The user creates the vault and defines one secret by hand, with another value.
        backend.state = Some(VaultState::Unlocked);
        backend.portable.insert("db-key".into(), "MINE".into());

        let preview = preview_import(&contents, &sessions, &settings, &library.snippets, &library.macros, &backend).unwrap();
        assert_eq!(preview.summary.sessions_added, 0, "identical sessions are not conflicts");
        assert!(preview.conflicts.iter().any(|c| c.kind == mcflyconnect_store::ConflictKind::Credential), "the differing secret is a conflict");

        // Keep: the hand-made secret survives, the missing one is written.
        apply_import(&contents, &Resolutions::all(Resolution::Keep), &mut sessions, &mut settings, &mut library.snippets, &mut library.macros, &mut backend).unwrap();
        assert_eq!(backend.portable.get("db-key").map(String::as_str), Some("MINE"));
        assert_eq!(backend.platform.get("web-pw").map(String::as_str), Some("SENTINEL-pw"));

        // Replace: only when the user says so.
        apply_import(&contents, &Resolutions::all(Resolution::Replace), &mut sessions, &mut settings, &mut library.snippets, &mut library.macros, &mut backend).unwrap();
        assert_eq!(backend.portable.get("db-key").map(String::as_str), Some("SENTINEL-key"));
    }

    #[test]
    fn creating_the_vault_then_importing_stores_the_secrets_in_the_new_vault() {
        let contents = homelab_contents();
        let dir = tempfile::tempdir().unwrap();
        let (mut sessions, mut settings) = stores(dir.path());
        let mut library = lib_in(dir.path());
        let mut backend = missing_vault();
        let result = import_creating_vault(&contents, &Resolutions::all(Resolution::Keep), "a-long-enough-phrase", "a-long-enough-phrase", &mut sessions, &mut settings, &mut library.snippets, &mut library.macros, &mut backend).unwrap();
        assert!(backend.created);
        assert_eq!(result.summary.credentials_written, 2);
        assert!(result.skipped_secrets.is_empty());
        assert_eq!(backend.portable.get("db-key").map(String::as_str), Some("SENTINEL-key"));
        assert_eq!(sessions.list().len(), 2);
    }

    /// What `CredentialResolver` does at connection time: the vault first, then the keyring.
    fn resolve(backend: &Fake, id: &str) -> Option<String> {
        backend.portable.get(id).or_else(|| backend.platform.get(id)).cloned()
    }

    /// A package whose only secret is a vault entry named like one already in the user's keyring.
    fn package_with_vault_secret(id: &str, secret: &str) -> PackageContents {
        let source_dir = tempfile::tempdir().unwrap();
        let (mut sessions, settings) = stores(source_dir.path());
        sessions.save(password_session("homelab", id)).unwrap();
        let mut credentials = Fake::default();
        credentials.portable.insert(id.into(), secret.into());
        open_bytes(&export_bytes(&sessions, &settings, &credentials, "export-password"), "export-password").unwrap()
    }

    /// A secret stored in the keyring before the vault existed (session `test`, reference `test-pw`).
    fn user_with_keyring_secret(dir: &std::path::Path) -> (SessionStore, SettingsStore, Fake) {
        let (mut sessions, settings) = stores(dir);
        sessions.save(password_session("test", "test-pw")).unwrap();
        let mut backend = missing_vault();
        backend.platform.insert("test-pw".into(), "MY-KEYRING-SECRET".into());
        (sessions, settings, backend)
    }

    #[test]
    fn an_import_never_shadows_a_keyring_secret_with_a_vault_entry_of_the_same_name_unless_asked() {
        let contents = package_with_vault_secret("test-pw", "PACKAGE-VALUE");
        let dir = tempfile::tempdir().unwrap();
        let (mut sessions, mut settings, mut backend) = user_with_keyring_secret(dir.path());
        let mut library = lib_in(dir.path());

        // The conflict is shown even though the vault does not hold `test-pw` yet.
        backend.state = Some(VaultState::Unlocked);
        let preview = preview_import(&contents, &sessions, &settings, &library.snippets, &library.macros, &backend).unwrap();
        assert!(preview.conflicts.iter().any(|c| c.kind == mcflyconnect_store::ConflictKind::Credential && c.label == "test-pw"), "{:?}", preview.conflicts);
        backend.state = Some(VaultState::Missing);

        // Keep: the vault is created, the application still reads the keyring secret.
        import_creating_vault(&contents, &Resolutions::all(Resolution::Keep), "a-long-enough-phrase", "a-long-enough-phrase", &mut sessions, &mut settings, &mut library.snippets, &mut library.macros, &mut backend).unwrap();
        assert_eq!(resolve(&backend, "test-pw").as_deref(), Some("MY-KEYRING-SECRET"));
        assert_eq!(backend.platform.get("test-pw").map(String::as_str), Some("MY-KEYRING-SECRET"), "the keyring entry is never removed");

        // Replace: only when the user says so.
        apply_import(&contents, &Resolutions::all(Resolution::Replace), &mut sessions, &mut settings, &mut library.snippets, &mut library.macros, &mut backend).unwrap();
        assert_eq!(resolve(&backend, "test-pw").as_deref(), Some("PACKAGE-VALUE"));
        assert_eq!(backend.platform.get("test-pw").map(String::as_str), Some("MY-KEYRING-SECRET"), "even then the keyring is untouched");
    }

    #[test]
    fn keyring_secrets_survive_every_kind_of_import() {
        let contents = homelab_contents(); // does not contain `test-pw`
        // (a)+(b) create the vault and import a package without the secret.
        let dir = tempfile::tempdir().unwrap();
        let (mut sessions, mut settings, mut backend) = user_with_keyring_secret(dir.path());
        let mut library = lib_in(dir.path());
        import_creating_vault(&contents, &Resolutions::all(Resolution::Replace), "a-long-enough-phrase", "a-long-enough-phrase", &mut sessions, &mut settings, &mut library.snippets, &mut library.macros, &mut backend).unwrap();
        assert_eq!(resolve(&backend, "test-pw").as_deref(), Some("MY-KEYRING-SECRET"));
        assert!(sessions.list().iter().any(|s| s.name == "test"), "the user's session is still there");

        // (c) import without the secrets.
        let dir = tempfile::tempdir().unwrap();
        let (mut sessions, mut settings, mut backend) = user_with_keyring_secret(dir.path());
        let mut library = lib_in(dir.path());
        apply_import_with(&contents, &Resolutions::all(Resolution::Replace), true, &mut sessions, &mut settings, &mut library.snippets, &mut library.macros, &mut backend).unwrap();
        assert_eq!(resolve(&backend, "test-pw").as_deref(), Some("MY-KEYRING-SECRET"));

        // (d) a package session of the same name as the user's, kept or replaced: the keyring is untouched.
        for choice in [Resolution::Keep, Resolution::Replace] {
            let dir = tempfile::tempdir().unwrap();
            let (mut sessions, mut settings, mut backend) = user_with_keyring_secret(dir.path());
            let mut library = lib_in(dir.path());
            let mut contents = homelab_contents();
            contents.sessions[0].name = "test".into();
            import_creating_vault(&contents, &Resolutions::all(choice), "a-long-enough-phrase", "a-long-enough-phrase", &mut sessions, &mut settings, &mut library.snippets, &mut library.macros, &mut backend).unwrap();
            assert_eq!(backend.platform.get("test-pw").map(String::as_str), Some("MY-KEYRING-SECRET"), "{choice:?}");
        }

        // (e) a failing import restores everything and leaves the keyring alone.
        let dir = tempfile::tempdir().unwrap();
        let (mut sessions, mut settings, mut backend) = user_with_keyring_secret(dir.path());
        let mut library = lib_in(dir.path());
        backend.fail_on = Some("db-key".into());
        let error = import_creating_vault(&contents, &Resolutions::all(Resolution::Keep), "a-long-enough-phrase", "a-long-enough-phrase", &mut sessions, &mut settings, &mut library.snippets, &mut library.macros, &mut backend);
        assert!(error.is_err());
        assert_eq!(backend.platform.get("test-pw").map(String::as_str), Some("MY-KEYRING-SECRET"));
        assert_eq!(sessions.list().len(), 1);
    }

    #[test]
    fn a_bad_new_passphrase_creates_nothing() {
        let contents = homelab_contents();
        for (passphrase, confirmation, expected) in [
            ("short", "short", "too short"),
            ("a-long-enough-phrase", "another-long-phrase", "do not match"),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let (mut sessions, mut settings) = stores(dir.path());
            let mut library = lib_in(dir.path());
            let mut backend = missing_vault();
            let error = import_creating_vault(&contents, &Resolutions::all(Resolution::Keep), passphrase, confirmation, &mut sessions, &mut settings, &mut library.snippets, &mut library.macros, &mut backend).unwrap_err();
            assert!(error.contains(expected), "{error}");
            assert!(!backend.created);
            assert!(sessions.list().is_empty());
        }
    }

    #[test]
    fn a_failed_import_after_creating_the_vault_removes_the_new_vault() {
        let contents = homelab_contents();
        let dir = tempfile::tempdir().unwrap();
        let (mut sessions, mut settings) = stores(dir.path());
        sessions.save(password_session("existing", "e-pw")).unwrap();
        let before = sessions.list().to_vec();
        let mut library = lib_in(dir.path());
        let mut backend = Fake {
            state: Some(VaultState::Missing),
            fail_on: Some("web-pw".into()),
            ..Fake::default()
        };
        let error = import_creating_vault(&contents, &Resolutions::all(Resolution::Keep), "a-long-enough-phrase", "a-long-enough-phrase", &mut sessions, &mut settings, &mut library.snippets, &mut library.macros, &mut backend).unwrap_err();
        assert!(error.contains("keyring unavailable"));
        assert!(!backend.created, "the vault created for this import was removed again");
        assert_eq!(backend.vault_state(), VaultState::Missing);
        assert!(backend.portable.is_empty());
        assert_eq!(sessions.list(), before, "sessions rolled back");

        // A vault creation failure leaves everything untouched too.
        let mut failing = Fake { state: Some(VaultState::Missing), fail_create: true, ..Fake::default() };
        let error = import_creating_vault(&contents, &Resolutions::all(Resolution::Keep), "a-long-enough-phrase", "a-long-enough-phrase", &mut sessions, &mut settings, &mut library.snippets, &mut library.macros, &mut failing).unwrap_err();
        assert!(error.contains("disk full"));
        assert_eq!(sessions.list(), before);

        // An existing vault is never replaced by this path.
        let mut existing = Fake { state: Some(VaultState::Locked), ..Fake::default() };
        let error = import_creating_vault(&contents, &Resolutions::all(Resolution::Keep), "a-long-enough-phrase", "a-long-enough-phrase", &mut sessions, &mut settings, &mut library.snippets, &mut library.macros, &mut existing).unwrap_err();
        assert_eq!(error, VAULT_EXISTS);
    }

    #[test]
    fn the_live_backend_creates_a_real_vault_file_and_discards_only_that_one() {
        let dir = tempfile::tempdir().unwrap();
        let platform = PlatformVault::new("mcflyconnect-package-io-test");
        let mut portable: Option<PortableVault> = None;
        let path = dir.path().join("vault.bin");
        let mut live = LiveCredentials {
            platform: &platform,
            portable: &mut portable,
            vault_file_exists: false,
            vault_path: path.clone(),
            portable_enabled: true,
        };
        assert_eq!(live.vault_state(), VaultState::Missing);
        live.create_vault("a-long-enough-phrase").unwrap();
        assert_eq!(live.vault_state(), VaultState::Unlocked);
        assert!(path.is_file());
        // A normal installation has no portable.flag and creating the vault must not add one
        // (that flag relocates the whole data directory on the next start).
        assert!(!dir.path().join("portable.flag").exists());
        assert!(live.create_vault("a-long-enough-phrase").is_err(), "never overwrites an existing vault");
        live.discard_created_vault().unwrap();
        assert!(!path.exists());
        assert!(!dir.path().join("portable.flag").exists(), "nothing but the vault file was ever created");
        assert_eq!(live.vault_state(), VaultState::Missing);
        // Portable mode disabled: refused with the usual message.
        live.portable_enabled = false;
        assert!(live.create_vault("a-long-enough-phrase").unwrap_err().contains("portable mode is disabled"));
    }
}

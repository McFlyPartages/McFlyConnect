//! Where secrets go and when the vault locks itself.
//!
//! The encrypted vault is the default backend for new secrets; the operating-system
//! keyring stays an advanced option, and secrets already there keep being read (see
//! `CredentialResolver`). Everything here is plain functions over the vault handle so
//! that it can be tested with a fake keyring and an injected clock. No secret value is
//! returned or logged.

use mcflyconnect_core::SecretBackend;
use mcflyconnect_vault::{CredentialId, CredentialStore, PortableVault, SecretMaterial};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Messages the interface recognises to open the create / unlock dialog.
pub const VAULT_LOCKED: &str = "portable vault is locked";
pub const VAULT_NOT_CREATED: &str = "portable vault has not been created";

/// Stores a new secret in the chosen backend. With the vault backend, a missing or locked
/// vault is an explicit, recognisable error: the interface then offers to create or unlock it.
pub fn store_secret(
    backend: SecretBackend,
    keyring: &dyn CredentialStore,
    vault: &Mutex<Option<PortableVault>>,
    vault_file_exists: bool,
    id: &CredentialId,
    secret: SecretMaterial,
) -> Result<(), String> {
    match backend {
        SecretBackend::Platform => keyring.put(id, &secret).map_err(|error| error.to_string()),
        SecretBackend::Portable => {
            let mut guard = vault.lock().map_err(|_| "portable vault state lock poisoned".to_owned())?;
            let unlocked = guard.as_mut().ok_or_else(|| {
                if vault_file_exists { VAULT_LOCKED } else { VAULT_NOT_CREATED }.to_owned()
            })?;
            unlocked.put(id, secret).map_err(|error| error.to_string())
        }
    }
}

/// True when a secret exists for the reference in the unlocked vault or in the keyring.
/// Read inside Rust only to prove it exists; only the boolean leaves.
pub fn secret_present(
    keyring: &dyn CredentialStore,
    vault: &Mutex<Option<PortableVault>>,
    id: &CredentialId,
) -> bool {
    let in_vault = vault
        .lock()
        .ok()
        .and_then(|guard| guard.as_ref().map(|unlocked| unlocked.get(id).is_ok()))
        .unwrap_or(false);
    in_vault || keyring.get(id).is_ok()
}

/// Removes the reference from the keyring and, when unlocked, from the vault.
pub fn delete_secret(
    keyring: &dyn CredentialStore,
    vault: &Mutex<Option<PortableVault>>,
    id: &CredentialId,
) -> Result<(), String> {
    keyring.delete(id).map_err(|error| error.to_string())?;
    let mut guard = vault.lock().map_err(|_| "portable vault state lock poisoned".to_owned())?;
    if let Some(unlocked) = guard.as_mut() {
        unlocked.delete(id).map_err(|error| error.to_string())?;
    }
    Ok(())
}

/// Inactivity delay elapsed? `minutes == 0` means never.
pub fn idle_expired(last_activity: Instant, now: Instant, minutes: u32) -> bool {
    minutes > 0 && now.saturating_duration_since(last_activity) >= Duration::from_secs(u64::from(minutes) * 60)
}

/// Locks the vault when idle for too long. Dropping the vault zeroizes the derived key and
/// every secret held in memory; sessions already connected keep their own connection.
/// Returns true when the vault was locked by this call.
pub fn lock_if_idle(
    vault: &Mutex<Option<PortableVault>>,
    last_activity: &Mutex<Instant>,
    now: Instant,
    minutes: u32,
) -> bool {
    let Ok(last) = last_activity.lock().map(|guard| *guard) else {
        return false;
    };
    if !idle_expired(last, now, minutes) {
        return false;
    }
    match vault.lock() {
        Ok(mut guard) => guard.take().is_some(),
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mcflyconnect_vault::VaultError;
    use std::collections::BTreeMap;

    #[derive(Default)]
    struct FakeKeyring(Mutex<BTreeMap<String, String>>);

    impl CredentialStore for FakeKeyring {
        fn put(&self, id: &CredentialId, secret: &SecretMaterial) -> Result<(), VaultError> {
            self.0.lock().unwrap().insert(id.as_str().into(), secret.as_str().into());
            Ok(())
        }
        fn get(&self, id: &CredentialId) -> Result<SecretMaterial, VaultError> {
            self.0
                .lock()
                .unwrap()
                .get(id.as_str())
                .map(|value| SecretMaterial::new(value.clone()))
                .ok_or_else(|| VaultError::PortableCredentialMissing(id.to_string()))
        }
        fn delete(&self, id: &CredentialId) -> Result<(), VaultError> {
            self.0.lock().unwrap().remove(id.as_str());
            Ok(())
        }
    }

    fn id(name: &str) -> CredentialId {
        CredentialId::new(name).unwrap()
    }

    fn new_vault(dir: &tempfile::TempDir) -> (std::path::PathBuf, PortableVault) {
        let path = dir.path().join("vault.bin");
        let vault = PortableVault::create(&path, &SecretMaterial::new("a long enough passphrase")).unwrap();
        (path, vault)
    }

    #[test]
    fn new_secrets_go_to_the_vault_by_default_and_never_to_the_keyring() {
        assert_eq!(SecretBackend::default(), SecretBackend::Portable);
        let dir = tempfile::tempdir().unwrap();
        let (_path, vault) = new_vault(&dir);
        let vault = Mutex::new(Some(vault));
        let keyring = FakeKeyring::default();
        store_secret(SecretBackend::default(), &keyring, &vault, true, &id("web"), SecretMaterial::new("pw")).unwrap();
        assert!(keyring.get(&id("web")).is_err(), "nothing written to the keyring");
        assert_eq!(vault.lock().unwrap().as_ref().unwrap().get(&id("web")).unwrap().as_str(), "pw");
    }

    #[test]
    fn the_keyring_is_used_only_when_chosen_explicitly() {
        let vault = Mutex::new(None);
        let keyring = FakeKeyring::default();
        store_secret(SecretBackend::Platform, &keyring, &vault, false, &id("legacy"), SecretMaterial::new("pw")).unwrap();
        assert_eq!(keyring.get(&id("legacy")).unwrap().as_str(), "pw");
    }

    #[test]
    fn a_missing_or_locked_vault_gives_a_recognisable_error_and_stores_nothing() {
        let keyring = FakeKeyring::default();
        let none = Mutex::new(None);
        let first = store_secret(SecretBackend::Portable, &keyring, &none, false, &id("a"), SecretMaterial::new("x"));
        assert_eq!(first, Err(VAULT_NOT_CREATED.to_owned()));
        let locked = store_secret(SecretBackend::Portable, &keyring, &none, true, &id("a"), SecretMaterial::new("x"));
        assert_eq!(locked, Err(VAULT_LOCKED.to_owned()));
        assert!(keyring.get(&id("a")).is_err());
    }

    #[test]
    fn creation_then_unlock_round_trip_and_wrong_passphrase_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let (path, mut vault) = new_vault(&dir);
        vault.put(&id("k"), SecretMaterial::new("kept")).unwrap();
        drop(vault);
        assert!(PortableVault::open(&path, &SecretMaterial::new("not the passphrase")).is_err());
        let reopened = PortableVault::open(&path, &SecretMaterial::new("a long enough passphrase")).unwrap();
        assert_eq!(reopened.get(&id("k")).unwrap().as_str(), "kept");
        assert!(PortableVault::create(dir.path().join("short.bin"), &SecretMaterial::new("too short")).is_err());
    }

    #[test]
    fn lookups_read_the_vault_first_then_fall_back_to_the_keyring() {
        let dir = tempfile::tempdir().unwrap();
        let (_path, mut vault) = new_vault(&dir);
        vault.put(&id("in-vault"), SecretMaterial::new("v")).unwrap();
        let vault = Mutex::new(Some(vault));
        let keyring = FakeKeyring::default();
        keyring.put(&id("in-keyring"), &SecretMaterial::new("k")).unwrap();
        assert!(secret_present(&keyring, &vault, &id("in-vault")));
        assert!(secret_present(&keyring, &vault, &id("in-keyring")));
        assert!(!secret_present(&keyring, &vault, &id("nowhere")));
        // Locked: only the keyring answers.
        vault.lock().unwrap().take();
        assert!(!secret_present(&keyring, &vault, &id("in-vault")));
        assert!(secret_present(&keyring, &vault, &id("in-keyring")));
    }

    #[test]
    fn deleting_a_reference_clears_both_places() {
        let dir = tempfile::tempdir().unwrap();
        let (_path, mut vault) = new_vault(&dir);
        vault.put(&id("both"), SecretMaterial::new("v")).unwrap();
        let vault = Mutex::new(Some(vault));
        let keyring = FakeKeyring::default();
        keyring.put(&id("both"), &SecretMaterial::new("k")).unwrap();
        delete_secret(&keyring, &vault, &id("both")).unwrap();
        assert!(!secret_present(&keyring, &vault, &id("both")));
    }

    #[test]
    fn the_idle_delay_follows_the_setting_and_zero_means_never() {
        let start = Instant::now();
        assert!(!idle_expired(start, start + Duration::from_secs(14 * 60 + 59), 15));
        assert!(idle_expired(start, start + Duration::from_secs(15 * 60), 15));
        assert!(!idle_expired(start, start + Duration::from_secs(365 * 24 * 3600), 0));
        assert!(!idle_expired(start + Duration::from_secs(10), start, 5), "a clock going back never locks");
    }

    #[test]
    fn an_idle_vault_locks_and_activity_postpones_it() {
        let dir = tempfile::tempdir().unwrap();
        let (_path, mut vault) = new_vault(&dir);
        vault.put(&id("secret-ref"), SecretMaterial::new("s")).unwrap();
        let vault = Mutex::new(Some(vault));
        let start = Instant::now();
        let activity = Mutex::new(start);
        // 10 minutes in, with a 15-minute delay: still unlocked.
        assert!(!lock_if_idle(&vault, &activity, start + Duration::from_secs(600), 15));
        assert!(vault.lock().unwrap().is_some());
        // The user acts at minute 10: the delay restarts.
        *activity.lock().unwrap() = start + Duration::from_secs(600);
        assert!(!lock_if_idle(&vault, &activity, start + Duration::from_secs(1200), 15));
        // Idle for the whole delay: locked, the in-memory vault (key and secrets) is dropped.
        assert!(lock_if_idle(&vault, &activity, start + Duration::from_secs(600 + 900), 15));
        assert!(vault.lock().unwrap().is_none());
        let keyring = FakeKeyring::default();
        assert!(!secret_present(&keyring, &vault, &id("secret-ref")), "no secret is readable once locked");
        // Already locked: nothing to do; "never" never locks.
        assert!(!lock_if_idle(&vault, &activity, start + Duration::from_secs(99_999), 15));
    }

    #[test]
    fn never_means_the_vault_stays_unlocked() {
        let dir = tempfile::tempdir().unwrap();
        let (_path, vault) = new_vault(&dir);
        let vault = Mutex::new(Some(vault));
        let start = Instant::now();
        assert!(!lock_if_idle(&vault, &Mutex::new(start), start + Duration::from_secs(86_400), 0));
        assert!(vault.lock().unwrap().is_some());
    }
}

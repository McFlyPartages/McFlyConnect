//! Migration of secrets from the operating-system keyring to the encrypted vault.
//!
//! Each secret is copied, read back from the vault and compared before it counts as
//! migrated; the keyring entry is only removed by a separate, explicit call that checks
//! the vault copy again. Only reference names appear in reports: never a secret value.

use crate::{CredentialId, CredentialStore, PortableVault, SecretMaterial};
use serde::Serialize;

/// Keyring service name used before the project was renamed (`refactor: renommer tous
/// les noms internes en mcflyconnect`): secrets of an old MobaRust installation still
/// live under it.
pub const LEGACY_KEYRING_SERVICE: &str = "com.othmane.mobarust";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationReport {
    /// Copied and verified (or, for a cleanup, removed from the keyring).
    pub migrated: Vec<String>,
    /// Left alone: not in the keyring, or already present in the vault.
    pub skipped: Vec<String>,
    pub failed: Vec<MigrationFailure>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationFailure {
    pub id: String,
    /// `invalidReference`, `readFailed`, `writeFailed` or `verifyFailed`.
    pub reason: &'static str,
}

fn read_first(sources: &[&dyn CredentialStore], id: &CredentialId) -> Option<SecretMaterial> {
    sources.iter().find_map(|source| source.get(id).ok())
}

fn same(left: &SecretMaterial, right: &SecretMaterial) -> bool {
    left.as_str() == right.as_str()
}

/// References that have a secret in a keyring source and none in the vault: what the
/// interface offers to migrate. Names only.
pub fn pending(
    sources: &[&dyn CredentialStore],
    vault: &PortableVault,
    ids: &[String],
) -> Vec<String> {
    let mut found = Vec::new();
    for raw in ids {
        let Ok(id) = CredentialId::new(raw.clone()) else {
            continue;
        };
        if found.contains(raw) || vault.get(&id).is_ok() {
            continue;
        }
        if read_first(sources, &id).is_some() {
            found.push(raw.clone());
        }
    }
    found
}

/// Copies each secret into the vault and verifies the copy. A secret already in the vault
/// is never overwritten. One failure does not stop the others.
pub fn migrate(
    sources: &[&dyn CredentialStore],
    vault: &mut PortableVault,
    ids: &[String],
) -> MigrationReport {
    let mut report = MigrationReport::default();
    let mut seen: Vec<&String> = Vec::new();
    for raw in ids {
        if seen.contains(&raw) {
            continue;
        }
        seen.push(raw);
        let Ok(id) = CredentialId::new(raw.clone()) else {
            report.failed.push(MigrationFailure { id: raw.clone(), reason: "invalidReference" });
            continue;
        };
        if vault.get(&id).is_ok() {
            report.skipped.push(raw.clone());
            continue;
        }
        let Some(secret) = read_first(sources, &id) else {
            report.skipped.push(raw.clone());
            continue;
        };
        if vault.put(&id, SecretMaterial::new(secret.as_str())).is_err() {
            report.failed.push(MigrationFailure { id: raw.clone(), reason: "writeFailed" });
            continue;
        }
        match vault.get(&id) {
            Ok(copy) if same(&copy, &secret) => report.migrated.push(raw.clone()),
            _ => {
                // The copy cannot be trusted: take it out again and keep the keyring entry.
                let _ = vault.delete(&id);
                report.failed.push(MigrationFailure { id: raw.clone(), reason: "verifyFailed" });
            }
        }
    }
    report
}

/// Removes keyring entries whose vault copy is present and identical. Anything else is
/// kept and reported. Every source holding the reference (current and legacy service) is
/// cleaned; a copy that differs from the vault is never deleted.
pub fn remove_migrated(
    sources: &[&dyn CredentialStore],
    vault: &PortableVault,
    ids: &[String],
) -> MigrationReport {
    let mut report = MigrationReport::default();
    for raw in ids {
        let Ok(id) = CredentialId::new(raw.clone()) else {
            report.failed.push(MigrationFailure { id: raw.clone(), reason: "invalidReference" });
            continue;
        };
        let Ok(copy) = vault.get(&id) else {
            report.failed.push(MigrationFailure { id: raw.clone(), reason: "verifyFailed" });
            continue;
        };
        let mut removed = false;
        let mut failed = false;
        for source in sources {
            match source.get(&id) {
                Ok(original) if same(&original, &copy) => {
                    if source.delete(&id).is_ok() {
                        removed = true;
                    } else {
                        failed = true;
                    }
                }
                Ok(_) => failed = true,
                Err(_) => {}
            }
        }
        if failed {
            report.failed.push(MigrationFailure { id: raw.clone(), reason: "verifyFailed" });
        } else if removed {
            report.migrated.push(raw.clone());
        } else {
            report.skipped.push(raw.clone());
        }
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::VaultError;
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    /// In-memory stand-in for a keyring, able to fail on demand.
    #[derive(Default)]
    struct FakeKeyring {
        entries: Mutex<BTreeMap<String, String>>,
        fail_get: Vec<String>,
        fail_delete: Vec<String>,
    }

    impl FakeKeyring {
        fn with(items: &[(&str, &str)]) -> Self {
            let keyring = Self::default();
            for (id, value) in items {
                keyring.entries.lock().unwrap().insert((*id).into(), (*value).into());
            }
            keyring
        }
        fn has(&self, id: &str) -> bool {
            self.entries.lock().unwrap().contains_key(id)
        }
    }

    impl CredentialStore for FakeKeyring {
        fn put(&self, id: &CredentialId, secret: &SecretMaterial) -> Result<(), VaultError> {
            self.entries.lock().unwrap().insert(id.as_str().into(), secret.as_str().into());
            Ok(())
        }
        fn get(&self, id: &CredentialId) -> Result<SecretMaterial, VaultError> {
            if self.fail_get.iter().any(|name| name == id.as_str()) {
                return Err(VaultError::PortableStateUnavailable("fake read failure".into()));
            }
            self.entries
                .lock()
                .unwrap()
                .get(id.as_str())
                .map(|value| SecretMaterial::new(value.clone()))
                .ok_or_else(|| VaultError::PortableCredentialMissing(id.to_string()))
        }
        fn delete(&self, id: &CredentialId) -> Result<(), VaultError> {
            if self.fail_delete.iter().any(|name| name == id.as_str()) {
                return Err(VaultError::PortableStateUnavailable("fake delete failure".into()));
            }
            self.entries.lock().unwrap().remove(id.as_str());
            Ok(())
        }
    }

    fn vault(dir: &tempfile::TempDir) -> PortableVault {
        PortableVault::create(dir.path().join("vault.bin"), &SecretMaterial::new("a long enough passphrase"))
            .unwrap()
    }

    fn ids(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn secrets_are_copied_verified_and_the_keyring_is_kept_by_default() {
        let dir = tempfile::tempdir().unwrap();
        let mut vault = vault(&dir);
        let keyring = FakeKeyring::with(&[("web-password", "s3cret-one"), ("db-password", "s3cret-two")]);
        let wanted = ids(&["web-password", "db-password"]);
        assert_eq!(pending(&[&keyring], &vault, &wanted), wanted);

        let report = migrate(&[&keyring], &mut vault, &wanted);
        assert_eq!(report.migrated, wanted);
        assert!(report.failed.is_empty() && report.skipped.is_empty());
        assert_eq!(vault.get(&CredentialId::new("web-password").unwrap()).unwrap().as_str(), "s3cret-one");
        assert!(keyring.has("web-password") && keyring.has("db-password"), "keyring untouched");
        assert!(pending(&[&keyring], &vault, &wanted).is_empty(), "nothing left to offer");
        // The report carries names only.
        let json = serde_json::to_string(&report).unwrap();
        assert!(!json.contains("s3cret"), "{json}");
    }

    #[test]
    fn the_keyring_entry_is_removed_only_on_request_and_only_if_identical() {
        let dir = tempfile::tempdir().unwrap();
        let mut vault = vault(&dir);
        let keyring = FakeKeyring::with(&[("a", "one"), ("b", "two")]);
        migrate(&[&keyring], &mut vault, &ids(&["a", "b"]));
        // `b` changed in the keyring after the copy: it must not be deleted.
        keyring.put(&CredentialId::new("b").unwrap(), &SecretMaterial::new("changed")).unwrap();
        let report = remove_migrated(&[&keyring], &vault, &ids(&["a", "b", "never-copied"]));
        assert_eq!(report.migrated, ids(&["a"]));
        assert_eq!(report.failed.len(), 2, "{report:?}");
        assert!(!keyring.has("a") && keyring.has("b"));
        assert!(vault.get(&CredentialId::new("a").unwrap()).is_ok(), "the vault copy stays");
    }

    #[test]
    fn a_partial_failure_does_not_stop_the_others_or_lose_anything() {
        let dir = tempfile::tempdir().unwrap();
        let mut vault = vault(&dir);
        let mut keyring = FakeKeyring::with(&[("ok", "fine"), ("locked", "x"), ("gone-after", "y")]);
        keyring.fail_get.push("locked".into());
        let report = migrate(&[&keyring], &mut vault, &ids(&["ok", "locked", "bad id!", "not-there"]));
        assert_eq!(report.migrated, ids(&["ok"]));
        assert_eq!(report.skipped, ids(&["locked", "not-there"]), "unreadable and absent are left alone");
        assert_eq!(report.failed, vec![MigrationFailure { id: "bad id!".into(), reason: "invalidReference" }]);
        assert!(keyring.has("ok") && keyring.has("locked"));
    }

    #[test]
    fn a_secret_already_in_the_vault_is_never_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        let mut vault = vault(&dir);
        vault.put(&CredentialId::new("same").unwrap(), SecretMaterial::new("vault value")).unwrap();
        let keyring = FakeKeyring::with(&[("same", "keyring value")]);
        let report = migrate(&[&keyring], &mut vault, &ids(&["same", "same"]));
        assert_eq!(report.skipped, ids(&["same"]));
        assert_eq!(vault.get(&CredentialId::new("same").unwrap()).unwrap().as_str(), "vault value");
    }

    #[test]
    fn secrets_of_an_old_installation_are_found_under_the_legacy_service_too() {
        let dir = tempfile::tempdir().unwrap();
        let mut vault = vault(&dir);
        let current = FakeKeyring::with(&[("recent", "r")]);
        let legacy = FakeKeyring::with(&[("old-server", "o"), ("recent", "stale")]);
        let wanted = ids(&["recent", "old-server"]);
        assert_eq!(pending(&[&current, &legacy], &vault, &wanted), wanted);
        let report = migrate(&[&current, &legacy], &mut vault, &wanted);
        assert_eq!(report.migrated, wanted);
        // The current service wins when both hold the reference.
        assert_eq!(vault.get(&CredentialId::new("recent").unwrap()).unwrap().as_str(), "r");
        assert_eq!(vault.get(&CredentialId::new("old-server").unwrap()).unwrap().as_str(), "o");
        assert_eq!(LEGACY_KEYRING_SERVICE, "com.othmane.mobarust");
    }

    #[test]
    fn cleanup_failure_keeps_the_entry_and_reports_it() {
        let dir = tempfile::tempdir().unwrap();
        let mut vault = vault(&dir);
        let mut keyring = FakeKeyring::with(&[("sticky", "v")]);
        migrate(&[&keyring], &mut vault, &ids(&["sticky"]));
        keyring.fail_delete.push("sticky".into());
        let report = remove_migrated(&[&keyring], &vault, &ids(&["sticky"]));
        assert!(report.migrated.is_empty());
        assert_eq!(report.failed.len(), 1);
        assert!(keyring.has("sticky"));
    }
}

//! Release-check scenario: vault and package files hold no plaintext secret,
//! are owner-only, refuse short passwords and reject wrong/altered input.
use mcflyconnect_vault::sealed::{open_package, seal_package};
use mcflyconnect_vault::{CredentialId, PortableVault, SecretMaterial};
use std::fs;

const SENTINEL_SECRET: &str = "SENTINEL-secret-7f3a91c2-do-not-leak";
const SENTINEL_PASSWORD: &str = "SENTINEL-passphrase-5b8e04d1";

fn contains(haystack: &[u8], needle: &str) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle.as_bytes())
}

#[test]
fn release_scenario_vault_and_package_hide_secrets_and_enforce_password_rules() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("vault.bin");
    let password = SecretMaterial::new(SENTINEL_PASSWORD);

    // Creation refuses a password shorter than 12 characters.
    assert!(
        PortableVault::create(
            directory.path().join("short.bin"),
            &SecretMaterial::new("short-1")
        )
        .is_err()
    );
    assert!(!directory.path().join("short.bin").exists());

    let mut vault = PortableVault::create(&path, &password).unwrap();
    let id = CredentialId::new("release-check-credential").unwrap();
    vault
        .put(&id, SecretMaterial::new(SENTINEL_SECRET))
        .unwrap();
    drop(vault);

    let vault_bytes = fs::read(&path).unwrap();
    assert!(
        !contains(&vault_bytes, SENTINEL_SECRET),
        "secret stored in clear"
    );
    assert!(
        !contains(&vault_bytes, SENTINEL_PASSWORD),
        "password stored in clear"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
    assert!(PortableVault::open(&path, &SecretMaterial::new("wrong-password-123")).is_err());
    assert!(PortableVault::open(&path, &password).is_ok());

    // Export refuses a short password, and a good package has no plaintext.
    let plaintext = format!("{{\"secret\":\"{SENTINEL_SECRET}\"}}");
    assert!(seal_package(&SecretMaterial::new("short-1"), plaintext.as_bytes()).is_err());
    let package = seal_package(&password, plaintext.as_bytes()).unwrap();
    assert!(
        !contains(&package, SENTINEL_SECRET),
        "package holds plaintext"
    );
    assert_eq!(
        &*open_package(&password, &package).unwrap(),
        plaintext.as_bytes()
    );
    assert!(open_package(&SecretMaterial::new("wrong-password-123"), &package).is_err());
    let mut altered = package.clone();
    let last = altered.len() - 1;
    altered[last] ^= 0x01;
    assert!(open_package(&password, &altered).is_err());

    // Debug output of secrets stays redacted.
    let debug = format!("{:?} {:?}", password, SecretMaterial::new(SENTINEL_SECRET));
    assert!(!debug.contains("SENTINEL"));
}

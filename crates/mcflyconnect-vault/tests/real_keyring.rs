//! Real system keyring scenario, run by `cargo xtask release-check` with
//! `--ignored` inside a private D-Bus session and a throw-away
//! gnome-keyring-daemon (see tools/release-check-keyring.sh). It refuses to run
//! unless that isolation is announced, so it can never touch a user's keyring.
use mcflyconnect_vault::migration::{migrate, pending, remove_migrated};
use mcflyconnect_vault::{CredentialId, CredentialStore, PlatformVault, PortableVault, SecretMaterial};
use std::process::Command;

const SECRET: &str = "SENTINEL-keyring-secret-2c41d9";

fn secret_tool(arguments: &[&str]) -> String {
    let output = Command::new("secret-tool")
        .args(arguments)
        .output()
        .expect("secret-tool must be installed (libsecret-tools)");
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

#[test]
#[ignore = "needs an isolated gnome-keyring session; run by cargo xtask release-check"]
fn platform_vault_round_trips_through_a_real_secret_service_keyring() {
    assert_eq!(
        std::env::var("MCFLYCONNECT_ISOLATED_KEYRING").as_deref(),
        Ok("1"),
        "refusing to run outside the throw-away keyring session"
    );
    let service = format!("mcflyconnect-release-check-{}", std::process::id());
    let vault = PlatformVault::new(service.clone());
    let id = CredentialId::new("release-check-entry").unwrap();

    vault
        .put(&id, &SecretMaterial::new(SECRET))
        .expect("write to the keyring");
    assert_eq!(
        vault.get(&id).expect("read from the keyring").as_str(),
        SECRET
    );

    // Independent check through libsecret's own client.
    let found = secret_tool(&["search", "--all", "service", &service]);
    assert!(
        found.contains(&format!("secret = {SECRET}")),
        "secret-tool does not see the secret written by the application: {found}"
    );

    vault.delete(&id).expect("delete from the keyring");
    assert!(
        vault.get(&id).is_err(),
        "secret still readable after deletion"
    );
    let after = secret_tool(&["search", "--all", "service", &service]);
    assert!(
        !after.contains(SECRET),
        "secret-tool still sees the deleted secret: {after}"
    );
}

#[test]
#[ignore = "needs an isolated gnome-keyring session; run by cargo xtask release-check"]
fn keyring_secrets_migrate_into_the_vault_and_are_removed_only_when_asked() {
    assert_eq!(
        std::env::var("MCFLYCONNECT_ISOLATED_KEYRING").as_deref(),
        Ok("1"),
        "refusing to run outside the throw-away keyring session"
    );
    // A secret of an old installation sits under the pre-rename service name, a recent one under the
    // current name (here: a throw-away service, so nothing but this session's keyring is involved).
    let current = PlatformVault::new(format!("mcflyconnect-release-check-migrate-{}", std::process::id()));
    let legacy = PlatformVault::legacy();
    let recent = CredentialId::new("migrate-recent").unwrap();
    let old = CredentialId::new("migrate-old").unwrap();
    current.put(&recent, &SecretMaterial::new(SECRET)).expect("write recent");
    legacy.put(&old, &SecretMaterial::new("SENTINEL-legacy-secret-77aa")).expect("write legacy");

    let dir = std::env::temp_dir().join(format!("mcflyconnect-migrate-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut vault = PortableVault::create(dir.join("vault.bin"), &SecretMaterial::new("a long enough passphrase")).unwrap();
    let ids = vec!["migrate-recent".to_owned(), "migrate-old".to_owned()];
    let sources: [&dyn CredentialStore; 2] = [&current, &legacy];

    assert_eq!(pending(&sources, &vault, &ids), ids);
    let report = migrate(&sources, &mut vault, &ids);
    assert_eq!(report.migrated, ids, "{report:?}");
    assert_eq!(vault.get(&recent).unwrap().as_str(), SECRET);
    assert_eq!(vault.get(&old).unwrap().as_str(), "SENTINEL-legacy-secret-77aa");
    assert!(current.get(&recent).is_ok() && legacy.get(&old).is_ok(), "keyring kept by default");

    let removed = remove_migrated(&sources, &vault, &ids);
    assert_eq!(removed.migrated, ids, "{removed:?}");
    assert!(current.get(&recent).is_err() && legacy.get(&old).is_err());
    assert!(vault.get(&recent).is_ok() && vault.get(&old).is_ok(), "the vault keeps its copies");
    let _ = std::fs::remove_dir_all(&dir);
}

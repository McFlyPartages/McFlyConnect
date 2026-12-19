//! Real system keyring scenario, run by `cargo xtask release-check` with
//! `--ignored` inside a private D-Bus session and a throw-away
//! gnome-keyring-daemon (see tools/release-check-keyring.sh). It refuses to run
//! unless that isolation is announced, so it can never touch a user's keyring.
use mcflyconnect_vault::{CredentialId, PlatformVault, SecretMaterial};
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

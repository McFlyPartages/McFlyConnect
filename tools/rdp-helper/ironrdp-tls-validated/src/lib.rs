//! Local TLS surface for the isolated IronRDP experiment.
//!
//! The published IronRDP TLS crate lets the caller choose whether to accept every
//! server certificate (and historically did so by default). This small
//! compatibility crate keeps the API consumed by `ironrdp-client` 0.3 but always
//! validates with `rustls-platform-verifier` (plus an optional exact-certificate
//! pin), whatever policy the caller requests. It is deliberately scoped to the
//! helper workspace and is not a claim that RDP is production-ready.

#![forbid(unsafe_code)]

#[cfg(feature = "rustls")]
#[path = "rustls.rs"]
mod implementation;

#[cfg(feature = "stub")]
#[path = "stub.rs"]
mod implementation;

#[cfg(any(
    not(any(feature = "stub", feature = "rustls")),
    all(feature = "stub", feature = "rustls"),
))]
compile_error!("select exactly one TLS backend: `rustls` or `stub`");

#[cfg(feature = "rustls")]
pub use implementation::rustls_client_config;
#[cfg(any(feature = "stub", feature = "rustls"))]
pub use implementation::{
    TlsStream, negotiated, set_pinned_sha256, take_rejection, upgrade,
    upgrade_with_certificate_validation, upgrade_with_certificate_validation_callback,
    upgrade_with_certificate_validation_callback_for_endpoint,
};

/// Called by upstream when a certificate cannot be validated, to let the caller
/// accept it. This adapter does not support it (see
/// [`upgrade_with_certificate_validation_callback`]); the type exists only so
/// `ironrdp-client` compiles against this crate.
pub type CertificateValidationCallback =
    std::sync::Arc<dyn Fn(&[u8], &str, &str) -> bool + Send + Sync>;

/// Policy requested by the caller. Upstream offers an "accept anything" variant;
/// this adapter treats **both** variants as strict validation (platform trust
/// store, server name, optional pin), so a caller can never weaken it.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CertificateValidation {
    Strict,
    #[default]
    DangerouslyAcceptInvalidCertificate,
}

/// Install the ring provider for the isolated local RDP fixture process.
///
/// This is compiled only with `fixture-ca`; packaged/helper production builds
/// never expose or call it.
#[cfg(feature = "fixture-ca")]
pub fn install_fixture_crypto_provider() {
    implementation::install_fixture_crypto_provider();
}

/// Validate a destination using the same native TLS server-name parser used by
/// [`upgrade`]. This is intentionally a pure pre-connect check so callers can
/// reject malformed metadata before opening a socket.
#[cfg(any(feature = "stub", feature = "rustls"))]
pub fn validate_server_name(value: &str) -> std::io::Result<()> {
    implementation::validate_server_name(value)
}

/// Why the last server certificate was refused: its SHA-256 fingerprint
/// (uppercase hex, colon separated) and whether a pinned fingerprint was set
/// and did not match (certificate changed) rather than simply being untrusted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CertificateRejection {
    pub sha256: String,
    pub pin_mismatch: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NegotiatedTls {
    pub version: Option<String>,
    pub cipher_suite: Option<String>,
}

#[cfg(feature = "rustls")]
pub fn extract_tls_server_public_key(cert: &x509_cert::Certificate) -> Option<&[u8]> {
    cert.tbs_certificate()
        .subject_public_key_info()
        .subject_public_key
        .as_bytes()
}

#[cfg(feature = "stub")]
pub fn extract_tls_server_public_key(_cert: &()) -> Option<&[u8]> {
    None
}

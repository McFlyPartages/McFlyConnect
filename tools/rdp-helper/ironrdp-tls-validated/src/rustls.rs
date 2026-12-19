use std::io;
#[cfg(feature = "fixture-ca")]
use std::io::BufReader;
#[cfg(feature = "fixture-ca")]
use std::path::Path;

use std::sync::{Arc, Mutex};

use sha2::{Digest as _, Sha256};
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt as _};
use tokio_rustls::rustls;
use tokio_rustls::rustls::client::danger::{
    HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier,
};
use tokio_rustls::rustls::pki_types::ServerName;
#[cfg(feature = "fixture-ca")]
use tokio_rustls::rustls::pki_types::pem::PemObject as _;
use tokio_rustls::rustls::pki_types::{CertificateDer, UnixTime};
use tokio_rustls::rustls::{DigitallySignedStruct, SignatureScheme};

pub type TlsStream<S> = tokio_rustls::client::TlsStream<S>;

fn server_name_from_target(value: &str) -> io::Result<ServerName<'static>> {
    ServerName::try_from(value.to_owned())
        .map_err(|error| io::Error::other(format!("invalid RDP server name: {error}")))
}

pub fn validate_server_name(value: &str) -> io::Result<()> {
    server_name_from_target(value).map(|_| ())
}

#[cfg(feature = "fixture-ca")]
fn fixture_root_store() -> io::Result<Option<rustls::RootCertStore>> {
    let Some(path) = std::env::var_os("MCFLYCONNECT_RDP_FIXTURE_CA") else {
        return Ok(None);
    };
    let path = Path::new(&path);
    let metadata = std::fs::symlink_metadata(path)
        .map_err(|error| io::Error::other(format!("inspect test-only RDP fixture CA: {error}")))?;
    if !metadata.file_type().is_file() {
        return Err(io::Error::other(
            "test-only RDP fixture CA must be a regular file",
        ));
    }
    let temporary_root = std::env::temp_dir()
        .canonicalize()
        .map_err(|error| io::Error::other(format!("resolve test temporary directory: {error}")))?;
    let path = path
        .canonicalize()
        .map_err(|error| io::Error::other(format!("resolve test-only RDP fixture CA: {error}")))?;
    if !path.starts_with(&temporary_root) {
        return Err(io::Error::other(
            "test-only RDP fixture CA must be inside the temporary directory",
        ));
    }
    let file = std::fs::File::open(&path)
        .map_err(|error| io::Error::other(format!("open test-only RDP fixture CA: {error}")))?;
    let mut reader = BufReader::new(file);
    let mut roots = rustls::RootCertStore::empty();
    let mut count = 0usize;
    for certificate in CertificateDer::pem_reader_iter(&mut reader) {
        let certificate = certificate
            .map_err(|error| io::Error::other(format!("read test-only RDP fixture CA: {error}")))?;
        roots
            .add(certificate)
            .map_err(|error| io::Error::other(format!("add test-only RDP fixture CA: {error}")))?;
        count += 1;
    }
    if count == 0 {
        return Err(io::Error::other(
            "test-only RDP fixture CA contains no certificates",
        ));
    }
    Ok(Some(roots))
}

#[cfg(feature = "fixture-ca")]
fn client_config() -> io::Result<rustls::ClientConfig> {
    if let Some(roots) = fixture_root_store()? {
        // This branch is compiled only for the explicit local RDP fixture
        // feature. It is never enabled by the packaged helper and is only
        // selected when the test supplies a CA file in its private temp dir.
        return Ok(rustls::ClientConfig::builder()
            .with_root_certificates(roots)
            .with_no_client_auth());
    }
    platform_client_config()
}

#[cfg(not(feature = "fixture-ca"))]
fn client_config() -> io::Result<rustls::ClientConfig> {
    platform_client_config()
}

static PINNED_SHA256: Mutex<Option<[u8; 32]>> = Mutex::new(None);
static LAST_REJECTION: Mutex<Option<super::CertificateRejection>> = Mutex::new(None);

/// Pin the exact server certificate (SHA-256 of its DER encoding). When set,
/// only that certificate is accepted, whatever its issuer or name; the TLS
/// handshake signature is still verified against its key. Accepts colons.
pub fn set_pinned_sha256(value: &str) -> io::Result<()> {
    let hex: String = value.chars().filter(|c| *c != ':').collect();
    if hex.len() != 64 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(io::Error::other(
            "pinned certificate fingerprint must be 64 hexadecimal digits (SHA-256)",
        ));
    }
    let mut bytes = [0u8; 32];
    for (index, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[index * 2..index * 2 + 2], 16)
            .map_err(|_| io::Error::other("invalid pinned certificate fingerprint"))?;
    }
    *PINNED_SHA256
        .lock()
        .unwrap_or_else(|error| error.into_inner()) = Some(bytes);
    Ok(())
}

/// Takes the details of the last refused certificate, if any.
pub fn take_rejection() -> Option<super::CertificateRejection> {
    LAST_REJECTION
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .take()
}

fn format_fingerprint(digest: &[u8]) -> String {
    digest
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(":")
}

fn constant_time_equal(left: &[u8; 32], right: &[u8; 32]) -> bool {
    left.iter()
        .zip(right.iter())
        .fold(0u8, |accumulator, (a, b)| accumulator | (a ^ b))
        == 0
}

fn record_rejection(digest: &[u8; 32], pin_mismatch: bool) {
    *LAST_REJECTION
        .lock()
        .unwrap_or_else(|error| error.into_inner()) = Some(super::CertificateRejection {
        sha256: format_fingerprint(digest),
        pin_mismatch,
    });
}

/// Platform verification, unless the exact certificate was pinned beforehand.
/// A refused certificate records its fingerprint so the caller can show it.
#[derive(Debug)]
struct PinningVerifier {
    platform: Arc<dyn ServerCertVerifier>,
}

impl ServerCertVerifier for PinningVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let digest: [u8; 32] = Sha256::digest(end_entity.as_ref()).into();
        let pin = *PINNED_SHA256
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if let Some(pin) = pin {
            if constant_time_equal(&pin, &digest) {
                return Ok(ServerCertVerified::assertion());
            }
            record_rejection(&digest, true);
            return Err(rustls::Error::General(
                "server certificate does not match the pinned fingerprint".into(),
            ));
        }
        match self.platform.verify_server_cert(
            end_entity,
            intermediates,
            server_name,
            ocsp_response,
            now,
        ) {
            Ok(verified) => Ok(verified),
            Err(error) => {
                record_rejection(&digest, false);
                Err(error)
            }
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.platform.verify_tls12_signature(message, cert, dss)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.platform.verify_tls13_signature(message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.platform.supported_verify_schemes()
    }
}

// `ring` stays the provider used before pinning existed (no behaviour change).
#[allow(deprecated)]
fn platform_client_config() -> io::Result<rustls::ClientConfig> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let platform = rustls_platform_verifier::Verifier::new(provider.clone())
        .map_err(|error| io::Error::other(format!("platform certificate verifier: {error}")))?;
    Ok(rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|error| io::Error::other(format!("TLS protocol versions: {error}")))?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(PinningVerifier {
            platform: Arc::new(platform),
        }))
        .with_no_client_auth())
}

#[cfg(feature = "fixture-ca")]
pub fn install_fixture_crypto_provider() {
    let _ = rustls::crypto::ring::default_provider().install_default();
}

/// Client configuration for other IronRDP transports (UDP). Same rules as
/// [`upgrade`]: platform validation plus the optional pin; the requested policy
/// is ignored and a callback is refused.
pub fn rustls_client_config(
    _requested: super::CertificateValidation,
    _endpoint: &str,
    callback: Option<super::CertificateValidationCallback>,
) -> io::Result<rustls::ClientConfig> {
    if callback.is_some() {
        return Err(io::Error::other(
            "certificate validation callbacks are not supported by the validated RDP TLS adapter",
        ));
    }
    let mut config = client_config()?;
    config.resumption = rustls::client::Resumption::disabled();
    Ok(config)
}

/// Same as [`upgrade`]: the requested policy is deliberately ignored (always strict + pin).
pub async fn upgrade_with_certificate_validation<S>(
    stream: S,
    server_name: &str,
    _requested: super::CertificateValidation,
) -> io::Result<(TlsStream<S>, x509_cert::Certificate)>
where
    S: Unpin + AsyncRead + AsyncWrite,
{
    upgrade(stream, server_name).await
}

/// Not supported: accepting a certificate through a callback would bypass the
/// pin and the platform validation. The helper never configures one; refusing
/// here keeps that true if a future IronRDP release starts to.
pub async fn upgrade_with_certificate_validation_callback<S>(
    stream: S,
    server_name: &str,
    callback: super::CertificateValidationCallback,
) -> io::Result<(TlsStream<S>, x509_cert::Certificate)>
where
    S: Unpin + AsyncRead + AsyncWrite,
{
    upgrade_with_certificate_validation_callback_for_endpoint(
        stream,
        server_name,
        server_name,
        callback,
    )
    .await
}

/// See [`upgrade_with_certificate_validation_callback`].
pub async fn upgrade_with_certificate_validation_callback_for_endpoint<S>(
    _stream: S,
    _server_name: &str,
    _endpoint: &str,
    _callback: super::CertificateValidationCallback,
) -> io::Result<(TlsStream<S>, x509_cert::Certificate)>
where
    S: Unpin + AsyncRead + AsyncWrite,
{
    Err(io::Error::other(
        "certificate validation callbacks are not supported by the validated RDP TLS adapter",
    ))
}

pub async fn upgrade<S>(
    stream: S,
    server_name: &str,
) -> io::Result<(TlsStream<S>, x509_cert::Certificate)>
where
    S: Unpin + AsyncRead + AsyncWrite,
{
    let mut config = client_config()?;
    config.resumption = rustls::client::Resumption::disabled();

    let server_name = server_name_from_target(server_name)?;
    let mut tls_stream = tokio_rustls::TlsConnector::from(std::sync::Arc::new(config))
        .connect(server_name, stream)
        .await?;
    tls_stream.flush().await?;

    let certificate = {
        use x509_cert::der::Decode as _;

        let der = tls_stream
            .get_ref()
            .1
            .peer_certificates()
            .and_then(|certificates| certificates.first())
            .ok_or_else(|| io::Error::other("peer certificate is missing"))?;
        x509_cert::Certificate::from_der(der).map_err(io::Error::other)?
    };

    Ok((tls_stream, certificate))
}

pub fn negotiated<S>(stream: &TlsStream<S>) -> super::NegotiatedTls {
    let (_, connection) = stream.get_ref();
    super::NegotiatedTls {
        version: connection
            .protocol_version()
            .map(|version| format!("{version:?}")),
        cipher_suite: connection
            .negotiated_cipher_suite()
            .map(|suite| format!("{:?}", suite.suite())),
    }
}

#[cfg(test)]
mod pinning_tests {
    use super::*;

    #[test]
    fn fingerprint_is_formatted_as_uppercase_colon_hex() {
        assert_eq!(format_fingerprint(&[0x0a, 0xff, 0x00]), "0A:FF:00");
    }

    #[test]
    fn constant_time_equal_detects_a_single_changed_byte() {
        let left = [7u8; 32];
        let mut right = left;
        assert!(constant_time_equal(&left, &right));
        right[31] ^= 1;
        assert!(!constant_time_equal(&left, &right));
    }

    #[test]
    fn invalid_pins_are_rejected() {
        for value in ["", "abc", &"g".repeat(64), &"a".repeat(63), &"a".repeat(65)] {
            assert!(set_pinned_sha256(value).is_err(), "{value}");
        }
    }
}

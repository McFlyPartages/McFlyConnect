//! Single-file encrypted package container (export/import of a whole setup).
//!
//! Layout, all integers big-endian:
//! `MCFPKG01` | version u16 | Argon2 memory KiB u32 | iterations u32 |
//! parallelism u32 | salt 16 | nonce 12 | AES-256-GCM ciphertext+tag.
//! The complete header is authenticated as associated data, so changing any
//! parameter (or the version) makes decryption fail. The password is only used
//! to derive the key and is never stored or logged.

use aes_gcm::aead::consts::U12;
use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use argon2::{Algorithm, Argon2, Params, Version};
use zeroize::Zeroizing;

use crate::{
    PORTABLE_ARGON_ITERATIONS, PORTABLE_ARGON_MEMORY_KIB, PORTABLE_ARGON_PARALLELISM,
    PORTABLE_KEY_BYTES, PORTABLE_NONCE_BYTES, PORTABLE_SALT_BYTES, SecretMaterial, VaultError,
    random_bytes, validate_new_passphrase, validate_secret_size,
};

pub const PACKAGE_MAGIC: &[u8; 8] = b"MCFPKG01";
pub const PACKAGE_VERSION: u16 = 1;
const HEADER_BYTES: usize = 8 + 2 + 12 + PORTABLE_SALT_BYTES + PORTABLE_NONCE_BYTES;
/// Largest package accepted or produced (ciphertext included).
pub const PACKAGE_MAX_BYTES: usize = 128 * 1024 * 1024;
const MAX_MEMORY_KIB: u32 = 256 * 1024;
/// Lower bound accepted when reading a package (OWASP minimum for Argon2id);
/// packages written by this application use 64 MiB.
const MIN_MEMORY_KIB: u32 = 19 * 1024;
const MAX_ITERATIONS: u32 = 10;
const MAX_PARALLELISM: u32 = 4;

#[derive(Clone, Copy)]
struct KdfParams {
    memory_kib: u32,
    iterations: u32,
    parallelism: u32,
}

impl KdfParams {
    const DEFAULT: Self = Self {
        memory_kib: PORTABLE_ARGON_MEMORY_KIB,
        iterations: PORTABLE_ARGON_ITERATIONS,
        parallelism: PORTABLE_ARGON_PARALLELISM,
    };
}

fn derive(
    password: &SecretMaterial,
    salt: &[u8],
    kdf: KdfParams,
) -> Result<Zeroizing<[u8; PORTABLE_KEY_BYTES]>, VaultError> {
    if password.as_str().is_empty() {
        return Err(VaultError::EmptyPassphrase);
    }
    validate_secret_size(password)?;
    let params = Params::new(
        kdf.memory_kib,
        kdf.iterations,
        kdf.parallelism,
        Some(PORTABLE_KEY_BYTES),
    )
    .map_err(VaultError::PortableKeyDerivation)?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = Zeroizing::new([0_u8; PORTABLE_KEY_BYTES]);
    argon
        .hash_password_into(password.as_str().as_bytes(), salt, key.as_mut())
        .map_err(VaultError::PortableKeyDerivation)?;
    Ok(key)
}

fn cipher(key: &[u8; PORTABLE_KEY_BYTES]) -> Result<Aes256Gcm, VaultError> {
    let key = Key::<Aes256Gcm>::try_from(key.as_slice())
        .map_err(|_| VaultError::PackageFormat("key length is invalid".into()))?;
    Ok(Aes256Gcm::new(&key))
}

/// Encrypt `plaintext` into a self-describing package. The password must be
/// at least `MIN_NEW_PASSPHRASE_CHARS` long; opening has no such rule so older
/// packages stay readable.
pub fn seal_package(password: &SecretMaterial, plaintext: &[u8]) -> Result<Vec<u8>, VaultError> {
    validate_new_passphrase(password)?;
    seal_with(password, plaintext, KdfParams::DEFAULT)
}

fn seal_with(
    password: &SecretMaterial,
    plaintext: &[u8],
    kdf: KdfParams,
) -> Result<Vec<u8>, VaultError> {
    if plaintext.len() + HEADER_BYTES + 16 > PACKAGE_MAX_BYTES {
        return Err(VaultError::PortableFileTooLarge);
    }
    let salt = random_bytes::<PORTABLE_SALT_BYTES>()?;
    let nonce_bytes = random_bytes::<PORTABLE_NONCE_BYTES>()?;
    let mut out = Vec::with_capacity(HEADER_BYTES + plaintext.len() + 16);
    out.extend_from_slice(PACKAGE_MAGIC);
    out.extend_from_slice(&PACKAGE_VERSION.to_be_bytes());
    out.extend_from_slice(&kdf.memory_kib.to_be_bytes());
    out.extend_from_slice(&kdf.iterations.to_be_bytes());
    out.extend_from_slice(&kdf.parallelism.to_be_bytes());
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce_bytes);
    let key = derive(password, &salt, kdf)?;
    let nonce = Nonce::<U12>::try_from(nonce_bytes.as_slice())
        .map_err(|_| VaultError::PortableEncryption)?;
    let ciphertext = cipher(&key)?
        .encrypt(
            &nonce,
            Payload {
                msg: plaintext,
                aad: &out,
            },
        )
        .map_err(|_| VaultError::PortableEncryption)?;
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

/// Decrypt a package. A wrong password and a modified file are deliberately
/// indistinguishable ([`VaultError::PortableAuthenticationFailed`]); other
/// errors describe a file that is not a package, truncated, or from a newer
/// version.
pub fn open_package(
    password: &SecretMaterial,
    bytes: &[u8],
) -> Result<Zeroizing<Vec<u8>>, VaultError> {
    if bytes.len() > PACKAGE_MAX_BYTES {
        return Err(VaultError::PortableFileTooLarge);
    }
    if bytes.len() < PACKAGE_MAGIC.len() || &bytes[..PACKAGE_MAGIC.len()] != PACKAGE_MAGIC {
        return Err(VaultError::PackageFormat("not a McFlyConnect package".into()));
    }
    if bytes.len() < 10 {
        return Err(VaultError::PackageFormat("file is truncated".into()));
    }
    let version = u16::from_be_bytes([bytes[8], bytes[9]]);
    if version != PACKAGE_VERSION {
        return Err(VaultError::PackageUnsupportedVersion(version));
    }
    if bytes.len() < HEADER_BYTES + 16 {
        return Err(VaultError::PackageFormat("file is truncated".into()));
    }
    let read_u32 = |at: usize| u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    let kdf = KdfParams {
        memory_kib: read_u32(10),
        iterations: read_u32(14),
        parallelism: read_u32(18),
    };
    if kdf.memory_kib > MAX_MEMORY_KIB
        || kdf.memory_kib < MIN_MEMORY_KIB
        || kdf.iterations == 0
        || kdf.iterations > MAX_ITERATIONS
        || kdf.parallelism == 0
        || kdf.parallelism > MAX_PARALLELISM
    {
        return Err(VaultError::PackageFormat(
            "key derivation parameters are out of range".into(),
        ));
    }
    let salt = &bytes[22..22 + PORTABLE_SALT_BYTES];
    let nonce = Nonce::<U12>::try_from(&bytes[22 + PORTABLE_SALT_BYTES..HEADER_BYTES])
        .map_err(|_| VaultError::PackageFormat("nonce is invalid".into()))?;
    let key = derive(password, salt, kdf)?;
    cipher(&key)?
        .decrypt(
            &nonce,
            Payload {
                msg: &bytes[HEADER_BYTES..],
                aad: &bytes[..HEADER_BYTES],
            },
        )
        .map(Zeroizing::new)
        .map_err(|_| VaultError::PortableAuthenticationFailed)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAST: KdfParams = KdfParams {
        memory_kib: MIN_MEMORY_KIB,
        iterations: 1,
        parallelism: 1,
    };

    fn pw(value: &str) -> SecretMaterial {
        SecretMaterial::new(value)
    }

    #[test]
    fn package_round_trips_and_contains_no_plaintext() {
        let secret = b"{\"token\":\"very-secret-marker\"}";
        let sealed = seal_with(&pw("export-pass"), secret, FAST).unwrap();
        assert!(!sealed.windows(11).any(|w| w == b"very-secret"));
        assert_eq!(&sealed[..8], PACKAGE_MAGIC);
        let opened = open_package(&pw("export-pass"), &sealed).unwrap();
        assert_eq!(opened.as_slice(), secret);
    }

    #[test]
    fn default_parameters_round_trip() {
        let sealed = seal_package(&pw("long-enough-pw"), b"data").unwrap();
        assert_eq!(open_package(&pw("long-enough-pw"), &sealed).unwrap().as_slice(), b"data");
    }

    #[test]
    fn wrong_password_is_rejected() {
        let sealed = seal_with(&pw("right"), b"data", FAST).unwrap();
        assert!(matches!(
            open_package(&pw("wrong"), &sealed),
            Err(VaultError::PortableAuthenticationFailed)
        ));
    }

    #[test]
    fn empty_password_is_refused() {
        assert!(matches!(
            seal_with(&pw(""), b"data", FAST),
            Err(VaultError::EmptyPassphrase)
        ));
    }

    #[test]
    fn any_modified_byte_is_detected() {
        let sealed = seal_with(&pw("pass"), b"some package content", FAST).unwrap();
        // Skip magic and version (reported as format errors); everything else
        // (parameters, salt, nonce, ciphertext, tag) must fail authentication.
        for index in 10..sealed.len() {
            let mut altered = sealed.clone();
            altered[index] ^= 0x01;
            let result = open_package(&pw("pass"), &altered);
            assert!(result.is_err(), "byte {index} change was not detected");
        }
    }

    #[test]
    fn unknown_version_and_foreign_files_are_reported() {
        let mut sealed = seal_with(&pw("pass"), b"x", FAST).unwrap();
        sealed[9] = 2;
        assert!(matches!(
            open_package(&pw("pass"), &sealed),
            Err(VaultError::PackageUnsupportedVersion(2))
        ));
        assert!(matches!(
            open_package(&pw("pass"), b"MRPVLT01-not-a-package-at-all-........"),
            Err(VaultError::PackageFormat(_))
        ));
        assert!(matches!(
            open_package(&pw("pass"), b"MCFPKG01\x00\x01"),
            Err(VaultError::PackageFormat(_))
        ));
    }

    #[test]
    fn excessive_kdf_parameters_are_refused_before_deriving() {
        let mut sealed = seal_with(&pw("pass"), b"x", FAST).unwrap();
        sealed[10..14].copy_from_slice(&u32::MAX.to_be_bytes());
        assert!(matches!(
            open_package(&pw("pass"), &sealed),
            Err(VaultError::PackageFormat(_))
        ));
    }

    #[test]
    fn exporting_requires_a_long_enough_password() {
        assert!(matches!(
            seal_package(&pw("eleven-char"), b"data"),
            Err(VaultError::PassphraseTooShort(12))
        ));
        assert!(matches!(seal_package(&pw(""), b"data"), Err(VaultError::EmptyPassphrase)));
        assert!(seal_package(&pw("twelve-chars"), b"data").is_ok());
    }

    #[test]
    fn a_package_made_with_a_short_password_still_opens() {
        // Older versions accepted short passwords; reading must not apply the new rule.
        let sealed = seal_with(&pw("short"), b"data", FAST).unwrap();
        assert_eq!(open_package(&pw("short"), &sealed).unwrap().as_slice(), b"data");
    }

    #[test]
    fn too_small_kdf_memory_is_refused_before_deriving() {
        let mut sealed = seal_with(&pw("pass"), b"x", FAST).unwrap();
        sealed[10..14].copy_from_slice(&(MIN_MEMORY_KIB - 1).to_be_bytes());
        assert!(matches!(
            open_package(&pw("pass"), &sealed),
            Err(VaultError::PackageFormat(_))
        ));
        sealed[10..14].copy_from_slice(&8_u32.to_be_bytes());
        assert!(matches!(
            open_package(&pw("pass"), &sealed),
            Err(VaultError::PackageFormat(_))
        ));
    }

    #[test]
    fn two_exports_of_the_same_data_differ() {
        let a = seal_with(&pw("pass"), b"same", FAST).unwrap();
        let b = seal_with(&pw("pass"), b"same", FAST).unwrap();
        assert_ne!(a, b);
    }
}

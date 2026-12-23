//! Contents of an exported McFlyConnect package and the rules for merging it
//! into an existing installation.
//!
//! This module is pure data: it never touches the file system and never
//! encrypts. The desktop layer seals the JSON produced by
//! [`PackageContents::to_json_bytes`] with `mcflyconnect_vault::sealed`, and
//! applies the outcome of [`merge`] to the stores. Credential secrets live in
//! [`Zeroizing`] strings and are redacted from `Debug` output.

use std::collections::{HashMap, HashSet};
use std::fmt;

use mcflyconnect_core::{AppSettings, MacroRecord, SessionId, SessionRecord, SnippetRecord};
use uuid::Uuid;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use zeroize::Zeroizing;

pub const PACKAGE_SCHEMA_VERSION: u32 = 1;
const MAX_PACKAGE_SESSIONS: usize = 20_000;
const MAX_PACKAGE_CREDENTIALS: usize = 4_096;
const MAX_PACKAGE_LIBRARY: usize = 10_000;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PackageError {
    #[error("the package content is not valid: {0}")]
    Invalid(String),
    #[error("the package uses an unsupported content version ({0})")]
    UnsupportedSchema(u32),
    #[error("the merged settings are not valid: {0}")]
    InvalidSettings(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CredentialStoreKind {
    /// The encrypted `vault.bin` file.
    Portable,
    /// The operating-system keyring.
    Platform,
}

impl CredentialStoreKind {
    fn tag(self) -> &'static str {
        match self {
            Self::Portable => "portable",
            Self::Platform => "platform",
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PackageCredential {
    pub store: CredentialStoreKind,
    pub id: String,
    pub secret: Zeroizing<String>,
}

impl fmt::Debug for PackageCredential {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PackageCredential")
            .field("store", &self.store)
            .field("id", &self.id)
            .field("secret", &"<redacted>")
            .finish()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PackageContents {
    pub schema_version: u32,
    pub sessions: Vec<SessionRecord>,
    pub settings: AppSettings,
    #[serde(default)]
    pub credentials: Vec<PackageCredential>,
    /// Absent in packages written before snippets and macros were included.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub snippets: Vec<SnippetRecord>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub macros: Vec<MacroRecord>,
}

fn valid_credential_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

impl PackageContents {
    pub fn new(
        sessions: Vec<SessionRecord>,
        settings: AppSettings,
        credentials: Vec<PackageCredential>,
    ) -> Self {
        Self {
            schema_version: PACKAGE_SCHEMA_VERSION,
            sessions,
            settings,
            credentials,
            snippets: Vec::new(),
            macros: Vec::new(),
        }
    }

    pub fn with_library(mut self, snippets: Vec<SnippetRecord>, macros: Vec<MacroRecord>) -> Self {
        self.snippets = snippets;
        self.macros = macros;
        self
    }

    /// JSON bytes to be sealed. They contain secrets, hence the zeroizing buffer.
    pub fn to_json_bytes(&self) -> Result<Zeroizing<Vec<u8>>, PackageError> {
        serde_json::to_vec(self)
            .map(Zeroizing::new)
            .map_err(|error| PackageError::Invalid(error.to_string()))
    }

    /// Decodes and fully validates decrypted content before anything is merged.
    pub fn from_json_bytes(bytes: &[u8]) -> Result<Self, PackageError> {
        let contents: Self = serde_json::from_slice(bytes)
            .map_err(|error| PackageError::Invalid(error.to_string()))?;
        if contents.schema_version != PACKAGE_SCHEMA_VERSION {
            return Err(PackageError::UnsupportedSchema(contents.schema_version));
        }
        if contents.sessions.len() > MAX_PACKAGE_SESSIONS
            || contents.credentials.len() > MAX_PACKAGE_CREDENTIALS
        {
            return Err(PackageError::Invalid("too many entries".into()));
        }
        let mut ids = HashSet::new();
        for session in &contents.sessions {
            session
                .validate()
                .map_err(|error| PackageError::Invalid(format!("{}: {error}", session.name)))?;
            if !ids.insert(session.id) {
                return Err(PackageError::Invalid("duplicate session identifier".into()));
            }
        }
        contents
            .settings
            .validate()
            .map_err(|error| PackageError::Invalid(error.to_string()))?;
        if contents.snippets.len() > MAX_PACKAGE_LIBRARY || contents.macros.len() > MAX_PACKAGE_LIBRARY {
            return Err(PackageError::Invalid("too many entries".into()));
        }
        let mut snippet_ids = HashSet::new();
        for snippet in &contents.snippets {
            snippet
                .validate()
                .map_err(|error| PackageError::Invalid(format!("{}: {error}", snippet.title)))?;
            if !snippet_ids.insert(snippet.id) {
                return Err(PackageError::Invalid("duplicate snippet identifier".into()));
            }
        }
        let mut macro_ids = HashSet::new();
        for record in &contents.macros {
            record
                .validate()
                .map_err(|error| PackageError::Invalid(format!("{}: {error}", record.title)))?;
            if !macro_ids.insert(record.id) {
                return Err(PackageError::Invalid("duplicate macro identifier".into()));
            }
        }
        let mut credential_keys = HashSet::new();
        for credential in &contents.credentials {
            if !valid_credential_id(&credential.id) {
                return Err(PackageError::Invalid("invalid credential reference".into()));
            }
            if !credential_keys.insert((credential.store, credential.id.clone())) {
                return Err(PackageError::Invalid("duplicate credential".into()));
            }
        }
        Ok(contents)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ConflictKind {
    Session,
    Settings,
    Credential,
    Snippet,
    Macro,
}

/// A difference the user must settle. Carries names only, never secrets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportConflict {
    pub key: String,
    pub kind: ConflictKind,
    pub label: String,
    pub detail: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Resolution {
    Keep,
    Replace,
}

/// How each conflict is settled; keys missing from `overrides` use `default`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Resolutions {
    pub default: Resolution,
    #[serde(default)]
    pub overrides: HashMap<String, Resolution>,
}

impl Resolutions {
    pub fn all(resolution: Resolution) -> Self {
        Self {
            default: resolution,
            overrides: HashMap::new(),
        }
    }

    fn get(&self, key: &str) -> Resolution {
        self.overrides.get(key).copied().unwrap_or(self.default)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportSummary {
    pub sessions_added: usize,
    pub sessions_replaced: usize,
    pub sessions_kept: usize,
    pub sections_added: usize,
    pub settings_replaced: bool,
    pub credentials_written: usize,
    pub credentials_kept: usize,
    pub snippets_added: usize,
    pub snippets_replaced: usize,
    pub snippets_kept: usize,
    pub macros_added: usize,
    pub macros_replaced: usize,
    pub macros_kept: usize,
}

/// A secret to write after the sessions and settings were saved.
pub struct CredentialWrite {
    pub store: CredentialStoreKind,
    pub id: String,
    pub secret: Zeroizing<String>,
}

impl fmt::Debug for CredentialWrite {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "CredentialWrite({}:{})", self.store.tag(), self.id)
    }
}

#[derive(Debug)]
pub struct MergeOutcome {
    pub sessions: Vec<SessionRecord>,
    pub settings: AppSettings,
    pub credential_writes: Vec<CredentialWrite>,
    pub conflicts: Vec<ImportConflict>,
    pub summary: ImportSummary,
}

fn folder_name(session: &SessionRecord) -> (Option<&str>, &str) {
    (session.folder.as_deref(), session.name.as_str())
}

fn same_ignoring_usage(a: &SessionRecord, b: &SessionRecord) -> bool {
    let mut a = a.clone();
    a.last_used_at = b.last_used_at;
    &a == b
}

fn settings_differ_beyond_sections(a: &AppSettings, b: &AppSettings) -> bool {
    let mut a = a.clone();
    a.general.sections = b.general.sections.clone();
    a.general.section_colors = b.general.section_colors.clone();
    &a != b
}

fn session_key(id: SessionId) -> String {
    format!("session:{id}")
}

/// Merges `contents` into the existing state. With `resolutions == None` it
/// only reports the conflicts (the outcome then equals "keep everything" plus
/// the non-conflicting additions); nothing is written either way.
///
/// `existing_secret` returns the current secret of a credential, if any.
pub fn merge(
    contents: &PackageContents,
    existing_sessions: &[SessionRecord],
    existing_settings: &AppSettings,
    existing_secret: &dyn Fn(CredentialStoreKind, &str) -> Option<Zeroizing<String>>,
    resolutions: Option<&Resolutions>,
) -> Result<MergeOutcome, PackageError> {
    let keep_all = Resolutions::all(Resolution::Keep);
    let resolutions = resolutions.unwrap_or(&keep_all);
    let mut conflicts = Vec::new();
    let mut summary = ImportSummary::default();

    // Sessions.
    let mut sessions: Vec<SessionRecord> = existing_sessions.to_vec();
    for incoming in &contents.sessions {
        let by_id = sessions.iter().position(|item| item.id == incoming.id);
        let by_name: Vec<usize> = sessions
            .iter()
            .enumerate()
            .filter(|(_, item)| item.id != incoming.id && folder_name(item) == folder_name(incoming))
            .map(|(index, _)| index)
            .collect();
        if by_id.is_none() && by_name.is_empty() {
            sessions.push(incoming.clone());
            summary.sessions_added += 1;
            continue;
        }
        if let Some(index) = by_id
            && by_name.is_empty()
            && same_ignoring_usage(incoming, &sessions[index])
        {
            summary.sessions_kept += 1;
            continue;
        }
        let key = session_key(incoming.id);
        let detail = if by_id.is_some() {
            "A session with the same identifier already exists"
        } else {
            "A different session with the same name already exists in this folder"
        };
        conflicts.push(ImportConflict {
            key: key.clone(),
            kind: ConflictKind::Session,
            label: match &incoming.folder {
                Some(folder) => format!("{folder}/{}", incoming.name),
                None => incoming.name.clone(),
            },
            detail: detail.into(),
        });
        if resolutions.get(&key) == Resolution::Replace {
            let mut doomed: HashSet<SessionId> = by_name.iter().map(|&i| sessions[i].id).collect();
            doomed.insert(incoming.id);
            let position = by_id.unwrap_or_else(|| by_name[0]);
            let mut replacement = incoming.clone();
            replacement.last_used_at = sessions[position].last_used_at;
            let mut next = Vec::with_capacity(sessions.len());
            let mut placed = false;
            for item in sessions.drain(..) {
                if doomed.contains(&item.id) {
                    if !placed {
                        next.push(replacement.clone());
                        placed = true;
                    }
                } else {
                    next.push(item);
                }
            }
            sessions = next;
            summary.sessions_replaced += 1;
        } else {
            summary.sessions_kept += 1;
        }
    }

    // Settings: sections are always unioned; other preferences only on request.
    let mut settings = existing_settings.clone();
    if settings_differ_beyond_sections(&contents.settings, existing_settings) {
        conflicts.push(ImportConflict {
            key: "settings".into(),
            kind: ConflictKind::Settings,
            label: "Application settings".into(),
            detail: "The imported settings differ from the current ones".into(),
        });
        if resolutions.get("settings") == Resolution::Replace {
            let sections = settings.general.sections.clone();
            let colors = settings.general.section_colors.clone();
            settings = contents.settings.clone();
            settings.general.sections = sections;
            settings.general.section_colors = colors;
            summary.settings_replaced = true;
        }
    }
    for section in &contents.settings.general.sections {
        if !settings.general.sections.contains(section) {
            settings.general.sections.push(section.clone());
            summary.sections_added += 1;
        }
    }
    // Group colours are unioned like sections: the local choice wins.
    for (path, color) in &contents.settings.general.section_colors {
        settings
            .general
            .section_colors
            .entry(path.clone())
            .or_insert_with(|| color.clone());
    }
    settings
        .validate()
        .map_err(|error| PackageError::InvalidSettings(error.to_string()))?;

    // Credentials.
    let mut credential_writes = Vec::new();
    for credential in &contents.credentials {
        // The application reads the vault first, then the keyring: a package entry written to one
        // store would silently shadow a different secret of the same name already held by the
        // other one (typically a keyring entry from before the vault). So the other store counts
        // as "existing" too, and a difference is a conflict the user settles.
        let other_store = match credential.store {
            CredentialStoreKind::Portable => CredentialStoreKind::Platform,
            CredentialStoreKind::Platform => CredentialStoreKind::Portable,
        };
        let (existing, existing_store) = match existing_secret(credential.store, &credential.id) {
            Some(secret) => (Some(secret), credential.store),
            None => (existing_secret(other_store, &credential.id), other_store),
        };
        match existing {
            None => {
                credential_writes.push(CredentialWrite {
                    store: credential.store,
                    id: credential.id.clone(),
                    secret: credential.secret.clone(),
                });
                summary.credentials_written += 1;
            }
            Some(current) if *current == *credential.secret => summary.credentials_kept += 1,
            Some(_) => {
                let key = format!("credential:{}:{}", credential.store.tag(), credential.id);
                conflicts.push(ImportConflict {
                    key: key.clone(),
                    kind: ConflictKind::Credential,
                    label: credential.id.clone(),
                    detail: match existing_store {
                        CredentialStoreKind::Portable => "Entry of the encrypted vault".into(),
                        CredentialStoreKind::Platform => "Entry of the system keyring".into(),
                    },
                });
                if resolutions.get(&key) == Resolution::Replace {
                    credential_writes.push(CredentialWrite {
                        store: credential.store,
                        id: credential.id.clone(),
                        secret: credential.secret.clone(),
                    });
                    summary.credentials_written += 1;
                } else {
                    summary.credentials_kept += 1;
                }
            }
        }
    }

    Ok(MergeOutcome {
        sessions,
        settings,
        credential_writes,
        conflicts,
        summary,
    })
}

#[derive(Debug)]
pub struct LibraryOutcome {
    pub snippets: Vec<SnippetRecord>,
    pub macros: Vec<MacroRecord>,
    pub conflicts: Vec<ImportConflict>,
    /// Only the snippet and macro counters of this summary are filled in.
    pub summary: ImportSummary,
}

/// Same rules as sessions: an identical record is a no-op; the same identifier
/// or the same title under another identifier is a conflict.
fn merge_records<T: Clone + PartialEq>(
    existing: &[T],
    incoming: &[T],
    id_of: fn(&T) -> Uuid,
    title_of: fn(&T) -> &str,
    prefix: &str,
    kind: ConflictKind,
    resolutions: &Resolutions,
    conflicts: &mut Vec<ImportConflict>,
) -> (Vec<T>, [usize; 3]) {
    let mut items = existing.to_vec();
    let mut counts = [0_usize; 3]; // added, replaced, kept
    for record in incoming {
        let by_id = items.iter().position(|item| id_of(item) == id_of(record));
        let by_title: Vec<usize> = items
            .iter()
            .enumerate()
            .filter(|(_, item)| id_of(item) != id_of(record) && title_of(item) == title_of(record))
            .map(|(index, _)| index)
            .collect();
        if by_id.is_none() && by_title.is_empty() {
            items.push(record.clone());
            counts[0] += 1;
            continue;
        }
        if let Some(index) = by_id
            && by_title.is_empty()
            && items[index] == *record
        {
            counts[2] += 1;
            continue;
        }
        let key = format!("{prefix}:{}", id_of(record));
        conflicts.push(ImportConflict {
            key: key.clone(),
            kind,
            label: title_of(record).to_owned(),
            detail: if by_id.is_some() {
                "An entry with the same identifier already exists".into()
            } else {
                "A different entry with the same name already exists".into()
            },
        });
        if resolutions.get(&key) == Resolution::Replace {
            let mut doomed: HashSet<Uuid> = by_title.iter().map(|&i| id_of(&items[i])).collect();
            doomed.insert(id_of(record));
            let mut next = Vec::with_capacity(items.len());
            let mut placed = false;
            for item in items.drain(..) {
                if doomed.contains(&id_of(&item)) {
                    if !placed {
                        next.push(record.clone());
                        placed = true;
                    }
                } else {
                    next.push(item);
                }
            }
            items = next;
            counts[1] += 1;
        } else {
            counts[2] += 1;
        }
    }
    (items, counts)
}

/// Merges the snippets and macros of a package (see [`merge`] for sessions).
pub fn merge_library(
    contents: &PackageContents,
    existing_snippets: &[SnippetRecord],
    existing_macros: &[MacroRecord],
    resolutions: Option<&Resolutions>,
) -> LibraryOutcome {
    let keep_all = Resolutions::all(Resolution::Keep);
    let resolutions = resolutions.unwrap_or(&keep_all);
    let mut conflicts = Vec::new();
    let (snippets, s) = merge_records(
        existing_snippets,
        &contents.snippets,
        |item| item.id,
        |item| item.title.as_str(),
        "snippet",
        ConflictKind::Snippet,
        resolutions,
        &mut conflicts,
    );
    let (macros, m) = merge_records(
        existing_macros,
        &contents.macros,
        |item| item.id,
        |item| item.title.as_str(),
        "macro",
        ConflictKind::Macro,
        resolutions,
        &mut conflicts,
    );
    LibraryOutcome {
        snippets,
        macros,
        conflicts,
        summary: ImportSummary {
            snippets_added: s[0],
            snippets_replaced: s[1],
            snippets_kept: s[2],
            macros_added: m[0],
            macros_replaced: m[1],
            macros_kept: m[2],
            ..ImportSummary::default()
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(name: &str, folder: Option<&str>) -> SessionRecord {
        let mut session = SessionRecord::local_terminal(name);
        session.folder = folder.map(str::to_owned);
        session
    }

    fn secret(value: &str) -> Zeroizing<String> {
        Zeroizing::new(value.to_owned())
    }

    fn no_secret(_: CredentialStoreKind, _: &str) -> Option<Zeroizing<String>> {
        None
    }

    fn package(sessions: Vec<SessionRecord>) -> PackageContents {
        PackageContents::new(sessions, AppSettings::default(), Vec::new())
    }

    fn run(
        incoming: &PackageContents,
        existing: &[SessionRecord],
        settings: &AppSettings,
        resolutions: Option<&Resolutions>,
    ) -> MergeOutcome {
        merge(incoming, existing, settings, &no_secret, resolutions).unwrap()
    }

    fn snippet(title: &str, command: &str) -> SnippetRecord {
        SnippetRecord::new(title, command)
    }

    fn macro_record(title: &str) -> MacroRecord {
        let mut record: MacroRecord = serde_json::from_str(&format!(
            r#"{{"id":"{}","title":"{title}","description":"","tags":[],"actions":[{{"kind":"sendText","text":"ls"}}]}}"#,
            Uuid::new_v4()
        ))
        .unwrap();
        record.description = "d".into();
        record
    }

    #[test]
    fn snippets_and_macros_round_trip_and_old_packages_still_decode() {
        let original = package(Vec::new())
            .with_library(vec![snippet("df", "df -h")], vec![macro_record("deploy")]);
        let bytes = original.to_json_bytes().unwrap();
        let decoded = PackageContents::from_json_bytes(&bytes).unwrap();
        assert_eq!(decoded.snippets, original.snippets);
        assert_eq!(decoded.macros, original.macros);

        // A package written before this feature has neither field, same version.
        let old = package(Vec::new()).to_json_bytes().unwrap();
        let text = String::from_utf8(old.to_vec()).unwrap();
        assert!(!text.contains("snippets") && !text.contains("macros"));
        let decoded = PackageContents::from_json_bytes(text.as_bytes()).unwrap();
        assert!(decoded.snippets.is_empty() && decoded.macros.is_empty());
        assert_eq!(decoded.schema_version, PACKAGE_SCHEMA_VERSION);
    }

    #[test]
    fn invalid_or_duplicated_library_entries_are_rejected() {
        let one = snippet("dup", "ls");
        let duplicated = package(Vec::new()).with_library(vec![one.clone(), one], Vec::new());
        assert!(PackageContents::from_json_bytes(&duplicated.to_json_bytes().unwrap()).is_err());
        let empty = package(Vec::new()).with_library(vec![snippet("", "ls")], Vec::new());
        assert!(PackageContents::from_json_bytes(&empty.to_json_bytes().unwrap()).is_err());
    }

    #[test]
    fn snippet_and_macro_conflicts_follow_the_choice() {
        let local_snippet = snippet("df", "df -h");
        let mut imported_same_id = local_snippet.clone();
        imported_same_id.command = "df -h /".into();
        let local_macro = macro_record("deploy");
        let mut imported_macro = macro_record("deploy"); // same title, other id
        imported_macro.description = "imported".into();
        let incoming = package(Vec::new()).with_library(
            vec![imported_same_id.clone(), snippet("new", "uptime")],
            vec![imported_macro.clone()],
        );

        let plan = merge_library(&incoming, &[local_snippet.clone()], &[local_macro.clone()], None);
        assert_eq!(plan.conflicts.len(), 2);
        assert_eq!(plan.snippets.len(), 2, "kept + the new one");
        assert_eq!(plan.snippets[0], local_snippet);
        assert_eq!(plan.macros, vec![local_macro.clone()]);
        assert_eq!((plan.summary.snippets_added, plan.summary.snippets_kept), (1, 1));

        let replaced = merge_library(
            &incoming,
            &[local_snippet],
            &[local_macro],
            Some(&Resolutions::all(Resolution::Replace)),
        );
        assert_eq!(replaced.snippets[0], imported_same_id);
        assert_eq!(replaced.macros, vec![imported_macro]);
        assert_eq!((replaced.summary.snippets_replaced, replaced.summary.macros_replaced), (1, 1));
    }

    #[test]
    fn identical_library_entries_are_not_conflicts() {
        let same = snippet("df", "df -h");
        let incoming = package(Vec::new()).with_library(vec![same.clone()], Vec::new());
        let outcome = merge_library(&incoming, &[same], &[], None);
        assert!(outcome.conflicts.is_empty());
        assert_eq!(outcome.summary.snippets_kept, 1);
    }

    #[test]
    fn json_round_trip_keeps_everything() {
        let mut settings = AppSettings::default();
        settings.general.sections = vec!["Lab".into(), "Lab/VMs".into()];
        let original = PackageContents::new(
            vec![session("web", Some("Lab"))],
            settings.clone(),
            vec![PackageCredential {
                store: CredentialStoreKind::Portable,
                id: "key-1".into(),
                secret: secret("-----BEGIN OPENSSH PRIVATE KEY-----"),
            }],
        );
        let bytes = original.to_json_bytes().unwrap();
        let decoded = PackageContents::from_json_bytes(&bytes).unwrap();
        assert_eq!(decoded.sessions, original.sessions);
        assert_eq!(decoded.settings, settings);
        assert_eq!(decoded.credentials.len(), 1);
        assert_eq!(*decoded.credentials[0].secret, "-----BEGIN OPENSSH PRIVATE KEY-----");
    }

    #[test]
    fn debug_output_never_shows_secrets() {
        let content = PackageContents::new(
            Vec::new(),
            AppSettings::default(),
            vec![PackageCredential {
                store: CredentialStoreKind::Platform,
                id: "pw".into(),
                secret: secret("hunter2-marker"),
            }],
        );
        assert!(!format!("{content:?}").contains("hunter2-marker"));
        let write = CredentialWrite {
            store: CredentialStoreKind::Platform,
            id: "pw".into(),
            secret: secret("hunter2-marker"),
        };
        assert!(!format!("{write:?}").contains("hunter2-marker"));
    }

    #[test]
    fn unknown_content_version_and_invalid_content_are_rejected() {
        let mut content = package(Vec::new());
        content.schema_version = 99;
        let bytes = content.to_json_bytes().unwrap();
        assert!(matches!(
            PackageContents::from_json_bytes(&bytes),
            Err(PackageError::UnsupportedSchema(99))
        ));

        let one = session("dup", None);
        let duplicated = package(vec![one.clone(), one]);
        assert!(PackageContents::from_json_bytes(&duplicated.to_json_bytes().unwrap()).is_err());

        let mut bad_credential = package(Vec::new());
        bad_credential.credentials.push(PackageCredential {
            store: CredentialStoreKind::Portable,
            id: "../escape".into(),
            secret: secret("x"),
        });
        assert!(PackageContents::from_json_bytes(&bad_credential.to_json_bytes().unwrap()).is_err());
        assert!(PackageContents::from_json_bytes(b"{not json").is_err());
    }

    #[test]
    fn new_sessions_are_added_without_conflict() {
        let existing = vec![session("old", None)];
        let incoming = package(vec![session("new", Some("Lab"))]);
        let outcome = run(&incoming, &existing, &AppSettings::default(), None);
        assert!(outcome.conflicts.is_empty());
        assert_eq!(outcome.sessions.len(), 2);
        assert_eq!(outcome.summary.sessions_added, 1);
    }

    #[test]
    fn an_identical_session_is_not_a_conflict() {
        let existing = vec![session("same", None)];
        let incoming = package(existing.clone());
        let outcome = run(&incoming, &existing, &AppSettings::default(), None);
        assert!(outcome.conflicts.is_empty());
        assert_eq!(outcome.sessions, existing);
        assert_eq!(outcome.summary.sessions_kept, 1);
    }

    #[test]
    fn same_identifier_conflict_keeps_or_replaces() {
        let existing = vec![session("srv", None)];
        let mut changed = existing[0].clone();
        changed.notes = Some("imported".into());
        let incoming = package(vec![changed]);

        let kept = run(&incoming, &existing, &AppSettings::default(), Some(&Resolutions::all(Resolution::Keep)));
        assert_eq!(kept.conflicts.len(), 1);
        assert_eq!(kept.sessions, existing);

        let replaced = run(&incoming, &existing, &AppSettings::default(), Some(&Resolutions::all(Resolution::Replace)));
        assert_eq!(replaced.sessions.len(), 1);
        assert_eq!(replaced.sessions[0].notes.as_deref(), Some("imported"));
        assert_eq!(replaced.summary.sessions_replaced, 1);
    }

    #[test]
    fn same_name_in_same_folder_conflicts_and_replace_removes_the_old_one() {
        let existing = vec![session("srv", Some("Lab")), session("other", Some("Lab"))];
        let incoming = package(vec![session("srv", Some("Lab")), session("srv", Some("Prod"))]);

        let plan = run(&incoming, &existing, &AppSettings::default(), None);
        assert_eq!(plan.conflicts.len(), 1, "only the Lab/srv one clashes");
        assert_eq!(plan.sessions.len(), 3, "the Prod one is added, the clash is kept");

        let replaced = run(&incoming, &existing, &AppSettings::default(), Some(&Resolutions::all(Resolution::Replace)));
        assert_eq!(replaced.sessions.len(), 3);
        assert!(replaced.sessions.iter().any(|s| s.id == incoming.sessions[0].id));
        assert!(!replaced.sessions.iter().any(|s| s.id == existing[0].id));
        assert!(replaced.sessions.iter().any(|s| s.id == existing[1].id));
    }

    #[test]
    fn a_per_conflict_choice_beats_the_default() {
        let a = session("a", None);
        let b = session("b", None);
        let mut a2 = a.clone();
        a2.notes = Some("new a".into());
        let mut b2 = b.clone();
        b2.notes = Some("new b".into());
        let incoming = package(vec![a2.clone(), b2.clone()]);
        let mut resolutions = Resolutions::all(Resolution::Keep);
        resolutions.overrides.insert(session_key(b2.id), Resolution::Replace);
        let outcome = run(&incoming, &[a.clone(), b], &AppSettings::default(), Some(&resolutions));
        assert_eq!(outcome.conflicts.len(), 2);
        assert_eq!(outcome.sessions[0], a);
        assert_eq!(outcome.sessions[1].notes.as_deref(), Some("new b"));
    }

    #[test]
    fn sections_are_merged_and_other_settings_conflict() {
        let mut current = AppSettings::default();
        current.general.sections = vec!["Lab".into()];
        let mut imported = AppSettings::default();
        imported.general.sections = vec!["Lab".into(), "Prod/Web".into()];
        imported.general.confirm_multiline_paste = false;
        let incoming = PackageContents::new(Vec::new(), imported, Vec::new());

        let kept = run(&incoming, &[], &current, Some(&Resolutions::all(Resolution::Keep)));
        assert_eq!(kept.conflicts.len(), 1);
        assert_eq!(kept.settings.general.sections, vec!["Lab".to_owned(), "Prod/Web".to_owned()]);
        assert!(kept.settings.general.confirm_multiline_paste);
        assert_eq!(kept.summary.sections_added, 1);

        let replaced = run(&incoming, &[], &current, Some(&Resolutions::all(Resolution::Replace)));
        assert!(!replaced.settings.general.confirm_multiline_paste);
        assert_eq!(replaced.settings.general.sections.len(), 2);
        assert!(replaced.summary.settings_replaced);
    }

    #[test]
    fn identical_settings_apart_from_sections_do_not_conflict() {
        let mut imported = AppSettings::default();
        imported.general.sections = vec!["Only/Imported".into()];
        let incoming = PackageContents::new(Vec::new(), imported, Vec::new());
        let outcome = run(&incoming, &[], &AppSettings::default(), None);
        assert!(outcome.conflicts.is_empty());
        assert_eq!(outcome.settings.general.sections, vec!["Only/Imported".to_owned()]);
    }

    #[test]
    fn too_many_merged_sections_fail_the_whole_merge() {
        let mut current = AppSettings::default();
        current.general.sections = (0..150).map(|n| format!("A{n}")).collect();
        let mut imported = AppSettings::default();
        imported.general.sections = (0..150).map(|n| format!("B{n}")).collect();
        let incoming = PackageContents::new(Vec::new(), imported, Vec::new());
        assert!(matches!(
            merge(&incoming, &[], &current, &no_secret, None),
            Err(PackageError::InvalidSettings(_))
        ));
    }

    #[test]
    fn credentials_are_written_when_new_and_conflict_when_different() {
        let incoming = PackageContents::new(
            Vec::new(),
            AppSettings::default(),
            vec![
                PackageCredential { store: CredentialStoreKind::Portable, id: "new".into(), secret: secret("n") },
                PackageCredential { store: CredentialStoreKind::Portable, id: "same".into(), secret: secret("s") },
                PackageCredential { store: CredentialStoreKind::Platform, id: "diff".into(), secret: secret("imported") },
            ],
        );
        let lookup = |store: CredentialStoreKind, id: &str| match (store, id) {
            (CredentialStoreKind::Portable, "same") => Some(secret("s")),
            (CredentialStoreKind::Platform, "diff") => Some(secret("current")),
            _ => None,
        };
        let kept = merge(&incoming, &[], &AppSettings::default(), &lookup, Some(&Resolutions::all(Resolution::Keep))).unwrap();
        assert_eq!(kept.conflicts.len(), 1);
        assert_eq!(kept.conflicts[0].key, "credential:platform:diff");
        assert_eq!(kept.credential_writes.len(), 1);
        assert_eq!(kept.credential_writes[0].id, "new");
        assert_eq!(kept.summary.credentials_kept, 2);

        let replaced = merge(&incoming, &[], &AppSettings::default(), &lookup, Some(&Resolutions::all(Resolution::Replace))).unwrap();
        assert_eq!(replaced.credential_writes.len(), 2);
        assert_eq!(replaced.summary.credentials_written, 2);
        assert!(!format!("{:?}", replaced.conflicts).contains("imported"));
    }
}

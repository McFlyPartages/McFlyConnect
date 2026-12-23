use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemePreference {
    #[default]
    Dark,
    Light,
    System,
}

/// Where new secrets are stored. The encrypted vault (`vault.bin`, Argon2id + AES-256-GCM) is the
/// default; the operating-system keyring stays available as an advanced, not recommended option.
/// Secrets already stored in the other backend keep being read.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SecretBackend {
    #[default]
    Portable,
    Platform,
}

/// Minutes of inactivity before the vault locks itself; 0 means never.
pub const VAULT_AUTO_LOCK_CHOICES: [u32; 5] = [0, 5, 15, 30, 60];
pub const DEFAULT_VAULT_AUTO_LOCK_MINUTES: u32 = 15;

fn default_vault_auto_lock() -> u32 {
    DEFAULT_VAULT_AUTO_LOCK_MINUTES
}

/// Interface language chosen by the user. `System` follows the operating system language
/// (English when it is not supported); the setting is optional so older files stay valid.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LanguagePreference {
    #[default]
    System,
    En,
    Fr,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GeneralSettings {
    #[serde(default)]
    pub theme: ThemePreference,
    #[serde(default = "default_true")]
    pub confirm_multiline_paste: bool,
    /// Sections (session folders) declared by the user, so that empty ones survive.
    /// Sub-sections use `/`, for example `Production/Web`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sections: Vec<String>,
    /// Colour chosen for a group of the session tree (path -> colour name).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub section_colors: std::collections::BTreeMap<String, String>,
    /// Interface language; absent means "follow the system".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<LanguagePreference>,
    /// Ask GitHub, at launch and at most once a day, whether a newer release exists
    /// (notification only: nothing is downloaded). Absent in older files means "on".
    #[serde(default = "default_true")]
    pub check_updates: bool,
    /// Also propose pre-releases (beta) in the update notification. Off by default; absent = off.
    #[serde(default)]
    pub update_include_prereleases: bool,
    /// Backend for new secrets (`portable` = encrypted vault, the default).
    #[serde(default)]
    pub secret_backend: SecretBackend,
    /// Idle minutes before the vault locks (0, 5, 15, 30 or 60; 0 = never). Absent = 15.
    #[serde(default = "default_vault_auto_lock")]
    pub vault_auto_lock_minutes: u32,
}

/// Upper bound on declared sections.
pub const MAX_SECTIONS: usize = 200;

/// A section path is 1 to 8 non-empty segments of at most 64 characters, joined by `/`,
/// without control characters or surrounding spaces (the normalised form of a folder).
pub const SECTION_COLORS: [&str; 5] = ["red", "amber", "green", "blue", "violet"];

pub fn is_valid_section_path(value: &str) -> bool {
    let segments: Vec<&str> = value.split('/').collect();
    !segments.is_empty()
        && segments.len() <= 8
        && segments.iter().all(|segment| {
            !segment.is_empty()
                && segment.chars().count() <= 64
                && *segment == segment.trim()
                && !segment.chars().any(char::is_control)
        })
}

impl Default for GeneralSettings {
    fn default() -> Self {
        Self {
            theme: ThemePreference::default(),
            confirm_multiline_paste: true,
            sections: Vec::new(),
            section_colors: Default::default(),
            language: None,
            check_updates: true,
            update_include_prereleases: false,
            secret_backend: SecretBackend::Portable,
            vault_auto_lock_minutes: DEFAULT_VAULT_AUTO_LOCK_MINUTES,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AppearanceSettings {
    #[serde(default = "default_font_size")]
    pub font_size: u16,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            font_size: default_font_size(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TerminalSettings {
    #[serde(default = "default_scrollback")]
    pub scrollback_lines: u32,
    #[serde(default = "default_true")]
    pub cursor_blink: bool,
    /// Copy selected terminal text to the clipboard as soon as it is selected.
    #[serde(default)]
    pub copy_on_select: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeyboardSettings {
    #[serde(default = "default_shortcut_new_terminal")]
    pub new_terminal: String,
    #[serde(default = "default_shortcut_quick_connect")]
    pub quick_connect: String,
    #[serde(default = "default_shortcut_command_palette")]
    pub command_palette: String,
    #[serde(default = "default_shortcut_close_tab")]
    pub close_tab: String,
    #[serde(default = "default_shortcut_next_tab")]
    pub next_tab: String,
    #[serde(default = "default_shortcut_previous_tab")]
    pub previous_tab: String,
    #[serde(default = "default_shortcut_split_right")]
    pub split_right: String,
    #[serde(default = "default_shortcut_split_down")]
    pub split_down: String,
    #[serde(default = "default_shortcut_focus_pane")]
    pub focus_pane: String,
    #[serde(default = "default_shortcut_search_terminal")]
    pub search_terminal: String,
    #[serde(default = "default_shortcut_toggle_sidebar")]
    pub toggle_sidebar: String,
    #[serde(default = "default_shortcut_open_macros")]
    pub open_macros: String,
    #[serde(default = "default_shortcut_emergency_broadcast_disable")]
    pub emergency_broadcast_disable: String,
}

impl Default for KeyboardSettings {
    fn default() -> Self {
        Self {
            new_terminal: default_shortcut_new_terminal(),
            quick_connect: default_shortcut_quick_connect(),
            command_palette: default_shortcut_command_palette(),
            close_tab: default_shortcut_close_tab(),
            next_tab: default_shortcut_next_tab(),
            previous_tab: default_shortcut_previous_tab(),
            split_right: default_shortcut_split_right(),
            split_down: default_shortcut_split_down(),
            focus_pane: default_shortcut_focus_pane(),
            search_terminal: default_shortcut_search_terminal(),
            toggle_sidebar: default_shortcut_toggle_sidebar(),
            open_macros: default_shortcut_open_macros(),
            emergency_broadcast_disable: default_shortcut_emergency_broadcast_disable(),
        }
    }
}

impl Default for TerminalSettings {
    fn default() -> Self {
        Self {
            scrollback_lines: default_scrollback(),
            cursor_blink: true,
            copy_on_select: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SshSettings {
    #[serde(default = "default_true")]
    pub reconnect_enabled: bool,
    #[serde(default = "default_reconnect_attempts")]
    pub reconnect_attempts: u8,
    #[serde(default = "default_connect_timeout")]
    pub connect_timeout_ms: u64,
}

impl Default for SshSettings {
    fn default() -> Self {
        Self {
            reconnect_enabled: true,
            reconnect_attempts: default_reconnect_attempts(),
            connect_timeout_ms: default_connect_timeout(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NetworkSettings {
    #[serde(default = "default_diagnostic_timeout")]
    pub diagnostic_timeout_ms: u64,
    #[serde(default = "default_scan_concurrency")]
    pub scan_concurrency: u16,
}

impl Default for NetworkSettings {
    fn default() -> Self {
        Self {
            diagnostic_timeout_ms: default_diagnostic_timeout(),
            scan_concurrency: default_scan_concurrency(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AppSettings {
    #[serde(default)]
    pub general: GeneralSettings,
    #[serde(default)]
    pub appearance: AppearanceSettings,
    #[serde(default)]
    pub terminal: TerminalSettings,
    #[serde(default)]
    pub keyboard: KeyboardSettings,
    #[serde(default)]
    pub ssh: SshSettings,
    #[serde(default)]
    pub network: NetworkSettings,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SettingsValidationError {
    #[error("the declared sections are invalid")]
    InvalidSections,
    #[error("the vault auto-lock delay must be 0 (never), 5, 15, 30 or 60 minutes")]
    InvalidVaultAutoLock,
    #[error("terminal font size must be between 8 and 32")]
    InvalidFontSize,
    #[error("terminal scrollback must be between 100 and 100000 lines")]
    InvalidScrollback,
    #[error("SSH reconnect attempts must be between 0 and 10")]
    InvalidReconnectAttempts,
    #[error("SSH connect timeout must be between 100 and 60000 milliseconds")]
    InvalidConnectTimeout,
    #[error("diagnostic timeout must be between 50 and 60000 milliseconds")]
    InvalidDiagnosticTimeout,
    #[error("scan concurrency must be between 1 and 128")]
    InvalidScanConcurrency,
    #[error("keyboard shortcut is invalid")]
    InvalidShortcut,
    #[error("keyboard shortcuts must not collide")]
    DuplicateShortcut,
}

impl AppSettings {
    pub fn validate(&self) -> Result<(), SettingsValidationError> {
        if self.general.sections.len() > MAX_SECTIONS
            || !self.general.sections.iter().all(|section| is_valid_section_path(section))
        {
            return Err(SettingsValidationError::InvalidSections);
        }
        if self.general.section_colors.len() > MAX_SECTIONS
            || !self.general.section_colors.iter().all(|(path, color)| {
                is_valid_section_path(path) && SECTION_COLORS.contains(&color.as_str())
            })
        {
            return Err(SettingsValidationError::InvalidSections);
        }
        if !VAULT_AUTO_LOCK_CHOICES.contains(&self.general.vault_auto_lock_minutes) {
            return Err(SettingsValidationError::InvalidVaultAutoLock);
        }
        if !(8..=32).contains(&self.appearance.font_size) {
            return Err(SettingsValidationError::InvalidFontSize);
        }
        if !(100..=100_000).contains(&self.terminal.scrollback_lines) {
            return Err(SettingsValidationError::InvalidScrollback);
        }
        if self.ssh.reconnect_attempts > 10 {
            return Err(SettingsValidationError::InvalidReconnectAttempts);
        }
        if !(100..=60_000).contains(&self.ssh.connect_timeout_ms) {
            return Err(SettingsValidationError::InvalidConnectTimeout);
        }
        if !(50..=60_000).contains(&self.network.diagnostic_timeout_ms) {
            return Err(SettingsValidationError::InvalidDiagnosticTimeout);
        }
        if !(1..=128).contains(&self.network.scan_concurrency) {
            return Err(SettingsValidationError::InvalidScanConcurrency);
        }
        let shortcuts = [
            &self.keyboard.new_terminal,
            &self.keyboard.quick_connect,
            &self.keyboard.command_palette,
            &self.keyboard.close_tab,
            &self.keyboard.next_tab,
            &self.keyboard.previous_tab,
            &self.keyboard.split_right,
            &self.keyboard.split_down,
            &self.keyboard.focus_pane,
            &self.keyboard.search_terminal,
            &self.keyboard.toggle_sidebar,
            &self.keyboard.open_macros,
            &self.keyboard.emergency_broadcast_disable,
        ];
        let mut signatures = HashSet::new();
        for shortcut in shortcuts {
            if !valid_shortcut(shortcut) {
                return Err(SettingsValidationError::InvalidShortcut);
            }
            if !signatures.insert(shortcut_signature(shortcut)) {
                return Err(SettingsValidationError::DuplicateShortcut);
            }
        }
        Ok(())
    }
}

fn default_true() -> bool {
    true
}

fn default_font_size() -> u16 {
    13
}

fn default_scrollback() -> u32 {
    5_000
}

fn default_reconnect_attempts() -> u8 {
    3
}

fn default_connect_timeout() -> u64 {
    12_000
}

fn default_diagnostic_timeout() -> u64 {
    1_500
}

fn default_scan_concurrency() -> u16 {
    32
}

fn valid_shortcut(shortcut: &str) -> bool {
    let parts = shortcut.split('+').collect::<Vec<_>>();
    if parts.is_empty()
        || parts
            .iter()
            .any(|part| part.trim() != *part || part.is_empty())
    {
        return false;
    }
    let mut modifiers = HashSet::new();
    let mut key = None;
    for part in parts {
        match part {
            "Mod" | "Ctrl" | "Alt" | "Shift" => {
                if !modifiers.insert(part) {
                    return false;
                }
            }
            "Tab" | "Escape" | "Enter" | "Backspace" | "Delete" | "Space" | "ArrowUp"
            | "ArrowDown" | "ArrowLeft" | "ArrowRight" => {
                if key.replace(part).is_some() {
                    return false;
                }
            }
            value if value.len() == 1 && value.as_bytes()[0].is_ascii_alphanumeric() => {
                if key.replace(value).is_some() {
                    return false;
                }
            }
            _ => return false,
        }
    }
    key.is_some() && !(modifiers.contains("Mod") && modifiers.contains("Ctrl"))
}

fn shortcut_signature(shortcut: &str) -> String {
    let parts = shortcut.split('+').collect::<Vec<_>>();
    let mut signature = String::new();
    for modifier in ["Mod", "Ctrl", "Alt", "Shift"] {
        if parts.contains(&modifier) {
            signature.push_str(modifier);
            signature.push('+');
        }
    }
    let key = parts.last().expect("validated shortcuts always have a key");
    signature.push_str(&key.to_ascii_lowercase());
    signature
}

fn default_shortcut_new_terminal() -> String {
    "Mod+N".into()
}

fn default_shortcut_quick_connect() -> String {
    "Mod+K".into()
}

fn default_shortcut_command_palette() -> String {
    "Mod+Shift+P".into()
}

fn default_shortcut_close_tab() -> String {
    "Mod+W".into()
}

fn default_shortcut_next_tab() -> String {
    "Ctrl+Tab".into()
}

fn default_shortcut_previous_tab() -> String {
    "Ctrl+Shift+Tab".into()
}

fn default_shortcut_split_right() -> String {
    "Mod+Shift+ArrowRight".into()
}

fn default_shortcut_split_down() -> String {
    "Mod+Shift+ArrowDown".into()
}

fn default_shortcut_focus_pane() -> String {
    "Mod+1".into()
}

fn default_shortcut_search_terminal() -> String {
    "Mod+F".into()
}

fn default_shortcut_toggle_sidebar() -> String {
    "Mod+Shift+B".into()
}

fn default_shortcut_open_macros() -> String {
    "Mod+Shift+M".into()
}

fn default_shortcut_emergency_broadcast_disable() -> String {
    "Escape".into()
}

#[cfg(test)]
mod tests {
    use super::SecretBackend;
    use super::{AppSettings, LanguagePreference, SettingsValidationError, is_valid_section_path};

    #[test]
    fn section_colors_are_optional_and_validated() {
        let mut settings: AppSettings = serde_json::from_str(r#"{"general":{"sections":["Lab"]}}"#).unwrap();
        assert!(settings.general.section_colors.is_empty());
        assert!(!serde_json::to_string(&settings).unwrap().contains("sectionColors"));
        settings.general.section_colors.insert("Lab".into(), "red".into());
        settings.validate().unwrap();
        settings.general.section_colors.insert("Lab".into(), "#ff0000".into());
        assert!(settings.validate().is_err());
    }

    #[test]
    fn declared_sections_are_validated_and_optional() {
        assert!(is_valid_section_path("Production"));
        assert!(is_valid_section_path("Production/Web/Frontend"));
        for bad in ["", "/", "A//B", " A", "A /B", "A/B/", "a\nb", &"x".repeat(65), "1/2/3/4/5/6/7/8/9"] {
            assert!(!is_valid_section_path(bad), "{bad:?}");
        }

        let mut settings = AppSettings::default();
        assert_eq!(settings.validate(), Ok(()));
        assert!(
            !serde_json::to_string(&settings).unwrap().contains("sections"),
            "no sections declared: the file is unchanged for existing users"
        );
        settings.general.sections = vec!["Lab".into(), "Lab/VMs".into()];
        assert_eq!(settings.validate(), Ok(()));
        let reloaded: AppSettings = serde_json::from_str(&serde_json::to_string(&settings).unwrap()).unwrap();
        assert_eq!(reloaded.general.sections, settings.general.sections);

        settings.general.sections = vec!["bad//path".into()];
        assert_eq!(settings.validate(), Err(SettingsValidationError::InvalidSections));
        settings.general.sections = (0..201).map(|n| format!("S{n}")).collect();
        assert_eq!(settings.validate(), Err(SettingsValidationError::InvalidSections));
    }

    #[test]
    fn the_vault_is_the_default_backend_and_old_files_stay_valid() {
        let old = r#"{"general":{"theme":"dark","confirmMultilinePaste":true}}"#;
        let settings: AppSettings = serde_json::from_str(old).expect("old file");
        assert_eq!(settings.general.secret_backend, SecretBackend::Portable);
        assert_eq!(settings.general.vault_auto_lock_minutes, 15);
        assert!(settings.validate().is_ok());
        let advanced: AppSettings = serde_json::from_str(
            r#"{"general":{"secretBackend":"platform","vaultAutoLockMinutes":0}}"#,
        )
        .expect("advanced");
        assert_eq!(advanced.general.secret_backend, SecretBackend::Platform);
        assert!(advanced.validate().is_ok(), "0 means never");
        let json = serde_json::to_string(&advanced).expect("json");
        assert!(json.contains(r#""secretBackend":"platform""#) && json.contains(r#""vaultAutoLockMinutes":0"#), "{json}");
        for bad in [1, 14, 120] {
            let mut invalid = AppSettings::default();
            invalid.general.vault_auto_lock_minutes = bad;
            assert_eq!(invalid.validate(), Err(SettingsValidationError::InvalidVaultAutoLock));
        }
        assert!(serde_json::from_str::<AppSettings>(r#"{"general":{"secretBackend":"cloud"}}"#).is_err());
    }

    #[test]
    fn the_update_check_setting_defaults_to_on_and_round_trips() {
        let old = r#"{"general":{"theme":"dark","confirmMultilinePaste":true}}"#;
        let settings: AppSettings = serde_json::from_str(old).expect("old file");
        assert!(settings.general.check_updates);
        assert!(AppSettings::default().general.check_updates);
        let off: AppSettings =
            serde_json::from_str(r#"{"general":{"checkUpdates":false}}"#).expect("off");
        assert!(!off.general.check_updates);
        let json = serde_json::to_string(&off).expect("json");
        assert!(json.contains(r#""checkUpdates":false"#), "{json}");
        let again: AppSettings = serde_json::from_str(&json).expect("reload");
        assert!(!again.general.check_updates);
        // Pre-releases are opt-in and the field is optional in older files.
        assert!(!settings.general.update_include_prereleases);
        let beta: AppSettings =
            serde_json::from_str(r#"{"general":{"updateIncludePrereleases":true}}"#).expect("beta");
        assert!(beta.general.update_include_prereleases && beta.validate().is_ok());
        assert!(serde_json::to_string(&beta).unwrap().contains(r#""updateIncludePrereleases":true"#));
    }

    #[test]
    fn interface_language_is_optional_and_round_trips() {
        // A settings file written before the language existed still loads, with no language chosen.
        let old = r#"{"general":{"theme":"dark","confirmMultilinePaste":true}}"#;
        let settings: AppSettings = serde_json::from_str(old).unwrap();
        assert_eq!(settings.general.language, None);
        assert!(!serde_json::to_string(&settings).unwrap().contains("language"), "unchanged file for existing users");

        for (text, expected) in [("fr", LanguagePreference::Fr), ("en", LanguagePreference::En), ("system", LanguagePreference::System)] {
            let json = format!(r#"{{"general":{{"language":"{text}"}}}}"#);
            let loaded: AppSettings = serde_json::from_str(&json).unwrap();
            assert_eq!(loaded.general.language, Some(expected));
            let reloaded: AppSettings = serde_json::from_str(&serde_json::to_string(&loaded).unwrap()).unwrap();
            assert_eq!(reloaded.general.language, Some(expected));
            assert_eq!(loaded.validate(), Ok(()));
        }
        // An unknown language is rejected instead of being silently ignored.
        assert!(serde_json::from_str::<AppSettings>(r#"{"general":{"language":"de"}}"#).is_err());
    }

    #[test]
    fn defaults_are_safe_and_valid() {
        let settings = AppSettings::default();
        settings.validate().unwrap();
        assert!(settings.general.confirm_multiline_paste);
        assert_eq!(settings.terminal.scrollback_lines, 5_000);
        assert_eq!(settings.keyboard.command_palette, "Mod+Shift+P");
    }

    #[test]
    fn unsafe_ranges_are_rejected() {
        let mut settings = AppSettings::default();
        settings.appearance.font_size = 100;
        assert_eq!(
            settings.validate(),
            Err(SettingsValidationError::InvalidFontSize)
        );
        settings = AppSettings::default();
        settings.network.scan_concurrency = 0;
        assert_eq!(
            settings.validate(),
            Err(SettingsValidationError::InvalidScanConcurrency)
        );
        settings = AppSettings::default();
        settings.keyboard.quick_connect = "Mod+Shift+Unknown".into();
        assert_eq!(
            settings.validate(),
            Err(SettingsValidationError::InvalidShortcut)
        );
        settings.keyboard.quick_connect = settings.keyboard.new_terminal.clone();
        assert_eq!(
            settings.validate(),
            Err(SettingsValidationError::DuplicateShortcut)
        );
        settings.keyboard.quick_connect = "Mod+Mod+K".into();
        assert_eq!(
            settings.validate(),
            Err(SettingsValidationError::InvalidShortcut)
        );
        settings.keyboard.quick_connect = "Mod+Ctrl+K".into();
        assert_eq!(
            settings.validate(),
            Err(SettingsValidationError::InvalidShortcut)
        );
        settings.keyboard.quick_connect = "Shift+Mod+k".into();
        settings.keyboard.new_terminal = "Mod+Shift+K".into();
        assert_eq!(
            settings.validate(),
            Err(SettingsValidationError::DuplicateShortcut)
        );
    }
}

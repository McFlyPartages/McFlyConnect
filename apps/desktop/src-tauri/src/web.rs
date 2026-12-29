//! "Web" sessions: the administration page of a server in its own window.
//!
//! The page is untrusted. Its window has no capability, the command handler only answers
//! the main window, and navigation is limited to web addresses. A certificate the platform
//! does not trust is refused unless its host and SHA-256 fingerprint are the pinned ones.
//!
//! Saved credentials are written into the login form by this module only (`web_fill.js`):
//! session window (never a popup), HTTPS, exact origin of the session. The values are read
//! from the vault at each fill and are never returned to the main window.

use base64::Engine as _;
use mcflyconnect_core::SessionId;
use mcflyconnect_vault::{CredentialId, CredentialLookup, resolve_username};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::webview::{NewWindowFeatures, NewWindowResponse, PageLoadEvent};
use tauri::{
    AppHandle, Emitter, Manager, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder, Wry,
};
use zeroize::Zeroizing;

const CERTIFICATE_EVENT: &str = "web://certificate";
const POPUP_PREFIX: &str = "web-popup-";
const MAX_POPUPS: usize = 16;

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WebOpenRequest {
    url: String,
    title: String,
    #[serde(default)]
    pinned_cert_sha256: Option<String>,
    #[serde(default)]
    profile_id: Option<SessionId>,
    /// Plain user name or `vault:user-…` entry.
    #[serde(default)]
    username: Option<String>,
    /// Vault entry holding the password.
    #[serde(default)]
    credential_ref: Option<String>,
}

struct Target {
    url: Url,
    host: String,
    pin: Option<String>,
    title: String,
    profile_id: Option<SessionId>,
    data_dir: PathBuf,
    username: Option<String>,
    credential_ref: Option<String>,
    reported: AtomicBool,
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct CertificateRejected {
    url: String,
    title: String,
    host: String,
    fingerprint: String,
    changed: bool,
    profile_id: Option<SessionId>,
    username: Option<String>,
    credential_ref: Option<String>,
}

/// Addresses the application serves to itself must never be loaded in a web window.
fn is_application_origin(url: &Url) -> bool {
    let host = url.host_str().unwrap_or_default().trim_end_matches('.');
    host.ends_with(".localhost")
        || (cfg!(debug_assertions) && host == "localhost" && url.port() == Some(1420))
}

/// Parses the address of a web session: http or https, without embedded credentials.
pub fn parse_web_url(value: &str) -> Result<Url, String> {
    let url = Url::parse(value.trim()).map_err(|_| "the web address is invalid")?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err("only http and https addresses are supported".into());
    }
    if url.host_str().is_none_or(str::is_empty) || is_application_origin(&url) {
        return Err("the web address has no usable host".into());
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err("credentials in the web address are not accepted".into());
    }
    Ok(url)
}

/// Host without the brackets of an IPv6 literal.
pub fn bare_host(url: &Url) -> String {
    url.host_str()
        .unwrap_or_default()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_owned()
}

fn normalized_pin(value: Option<&str>) -> Result<Option<String>, String> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    let pin = value.replace(':', "").to_ascii_lowercase();
    if pin.len() != 64 || !pin.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("the pinned certificate fingerprint is invalid".into());
    }
    Ok(Some(pin))
}

/// SHA-256 of the first certificate of a PEM text.
#[cfg_attr(not(any(target_os = "linux", windows)), allow(dead_code))]
fn fingerprint_of_pem(pem: &str) -> Option<String> {
    let body: String = pem
        .lines()
        .skip_while(|line| !line.starts_with("-----BEGIN"))
        .skip(1)
        .take_while(|line| !line.starts_with("-----END"))
        .map(str::trim)
        .collect();
    let der = base64::engine::general_purpose::STANDARD
        .decode(body)
        .ok()?;
    if der.is_empty() {
        return None;
    }
    Some(
        Sha256::digest(&der)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect(),
    )
}

/// True when the refused certificate is the pinned one of the session's own host.
/// Otherwise, for the session's host, the main window is asked and this one is closed.
#[cfg_attr(not(any(target_os = "linux", windows)), allow(dead_code))]
fn certificate_accepted(
    app: &AppHandle,
    label: &str,
    target: &Target,
    failing_url: &str,
    fingerprint: Option<String>,
) -> bool {
    let Ok(failing) = Url::parse(failing_url) else {
        return false;
    };
    if !bare_host(&failing).eq_ignore_ascii_case(&target.host) {
        tracing::warn!(event = "web_certificate_refused_other_host");
        return false;
    }
    let Some(fingerprint) = fingerprint else {
        return false;
    };
    if target.pin.as_deref() == Some(fingerprint.as_str()) {
        return true;
    }
    if !target.reported.swap(true, Ordering::AcqRel) {
        let payload = CertificateRejected {
            url: target.url.to_string(),
            title: target.title.clone(),
            host: target.host.clone(),
            fingerprint,
            changed: target.pin.is_some(),
            profile_id: target.profile_id,
            username: target.username.clone(),
            credential_ref: target.credential_ref.clone(),
        };
        let app = app.clone();
        let label = label.to_owned();
        // Not from inside the webview's own callback.
        tauri::async_runtime::spawn(async move {
            if let Some(window) = app.get_webview_window(&label) {
                let _ = window.destroy();
            }
            if let Some(main) = app.get_webview_window("main") {
                let _ = main.set_focus();
            }
            let _ = app.emit(CERTIFICATE_EVENT, payload);
        });
    }
    false
}

fn navigation_allowed(url: &Url) -> bool {
    match url.scheme() {
        "http" | "https" => !is_application_origin(url),
        "about" | "blob" | "data" => true,
        _ => false,
    }
}

/// Credentials are only ever sent to an HTTPS page of the exact origin of the session.
fn may_fill(target: &Target, page: &Url) -> bool {
    target.url.scheme() == "https"
        && page.origin() == target.url.origin()
        && (target.username.is_some() || target.credential_ref.is_some())
}

type Secrets = (Option<Zeroizing<String>>, Option<Zeroizing<String>>);

fn read_secrets(app: &AppHandle, target: &Target) -> Result<Secrets, String> {
    let vault = app.state::<crate::CredentialResolver>();
    let username = target
        .username
        .as_deref()
        .map(|value| resolve_username(vault.inner(), value).map(Zeroizing::new))
        .transpose()?;
    let password = target
        .credential_ref
        .as_deref()
        .map(|reference| {
            let id = CredentialId::new(reference).map_err(|error| error.to_string())?;
            vault
                .get(&id)
                .map(|secret| secret.into_zeroizing())
                .map_err(|error| format!("cannot read the password from the vault: {error}"))
        })
        .transpose()?;
    Ok((username, password))
}

fn fill_script(origin: &str, secrets: &Secrets) -> Option<Zeroizing<String>> {
    // JSON strings are valid JavaScript literals, whatever the characters.
    let literal = |value: Option<&str>| serde_json::to_string(&value).ok().map(Zeroizing::new);
    let origin = literal(Some(origin))?;
    let username = literal(secrets.0.as_ref().map(|value| value.as_str()))?;
    let password = literal(secrets.1.as_ref().map(|value| value.as_str()))?;
    let function = include_str!("web_fill.js").trim_end();
    Some(Zeroizing::new(format!(
        "{function}({}, {}, {});",
        origin.as_str(),
        username.as_str(),
        password.as_str()
    )))
}

/// Fills the login form of the page shown, if that page may receive the credentials.
fn fill_login(window: &WebviewWindow, target: &Arc<Target>, page: &Url) {
    if !may_fill(target, page) {
        return;
    }
    let window = window.clone();
    let target = Arc::clone(target);
    // Off the UI thread: the system keyring may block.
    tauri::async_runtime::spawn_blocking(move || {
        let Ok(secrets) = read_secrets(window.app_handle(), &target) else {
            tracing::warn!(event = "web_login_fill_skipped");
            return;
        };
        if let Some(script) = fill_script(&target.url.origin().ascii_serialization(), &secrets)
            && window.eval(script.as_str()).is_err()
        {
            tracing::warn!(event = "web_login_fill_failed");
        }
    });
}

fn window_builder<'a>(
    app: &'a AppHandle,
    label: &str,
    target: &Arc<Target>,
) -> WebviewWindowBuilder<'a, Wry, AppHandle> {
    let popup_app = app.clone();
    let popup_target = Arc::clone(target);
    let blank = Url::parse("about:blank").expect("about:blank is a valid URL");
    WebviewWindowBuilder::new(app, label, WebviewUrl::External(blank))
        .title(format!("{} - {}", target.title, target.host))
        .data_directory(target.data_dir.clone())
        // No cookie or cache of an administration page is kept on disk.
        .incognito(true)
        .disable_drag_drop_handler()
        .on_navigation(navigation_allowed)
        .on_new_window(move |url, features| open_popup(&popup_app, &popup_target, &url, features))
}

/// Consoles (noVNC, ESXi) open with `window.open`: allowed for the same origin only.
fn open_popup(
    app: &AppHandle,
    target: &Arc<Target>,
    url: &Url,
    features: NewWindowFeatures,
) -> NewWindowResponse<Wry> {
    let same_origin = url.origin() == target.url.origin() || url.as_str() == "about:blank";
    let open = app
        .webview_windows()
        .keys()
        .filter(|label| label.starts_with(POPUP_PREFIX))
        .count();
    if !same_origin || open >= MAX_POPUPS {
        return NewWindowResponse::Deny;
    }
    let label = format!("{POPUP_PREFIX}{}", uuid::Uuid::new_v4());
    let built = window_builder(app, &label, target)
        .window_features(features)
        .build();
    match built {
        Ok(window) => match guard_certificates(app, &window, target, None) {
            Ok(()) => NewWindowResponse::Create { window },
            Err(error) => {
                tracing::warn!(event = "web_popup_failed", %error);
                let _ = window.destroy();
                NewWindowResponse::Deny
            }
        },
        Err(error) => {
            tracing::warn!(event = "web_popup_failed", %error);
            NewWindowResponse::Deny
        }
    }
}

/// Installs the certificate check of the window, then loads `load` (not for popups,
/// which the webview loads itself). The order guarantees no request precedes the check.
#[cfg(target_os = "linux")]
fn guard_certificates(
    app: &AppHandle,
    window: &WebviewWindow,
    target: &Arc<Target>,
    load: Option<Url>,
) -> tauri::Result<()> {
    use gio::prelude::TlsCertificateExt;
    use webkit2gtk::{WebContextExt, WebViewExt};

    let app = app.clone();
    let label = window.label().to_owned();
    let target = Arc::clone(target);
    window.with_webview(move |platform| {
        let view = platform.inner();
        let attempts = std::cell::Cell::new(0_u8);
        view.connect_load_failed_with_tls_errors(move |view, failing_url, certificate, _| {
            let fingerprint = certificate
                .certificate_pem()
                .and_then(|pem| fingerprint_of_pem(&pem));
            if !certificate_accepted(&app, &label, &target, failing_url, fingerprint) {
                // Not handled: WebKit shows its own error page and loads nothing.
                return false;
            }
            let Some(context) = view.web_context() else {
                return false;
            };
            // Bounded, so that a certificate WebKit still refuses cannot loop.
            if attempts.get() >= 3 {
                return false;
            }
            attempts.set(attempts.get() + 1);
            // Limited to this window's private context, this certificate and this host.
            context.allow_tls_certificate_for_host(certificate, &target.host);
            view.load_uri(failing_url);
            true
        });
        if let Some(url) = load {
            view.load_uri(url.as_str());
        }
    })
}

#[cfg(windows)]
fn guard_certificates(
    app: &AppHandle,
    window: &WebviewWindow,
    target: &Arc<Target>,
    load: Option<Url>,
) -> tauri::Result<()> {
    let app = app.clone();
    let label = window.label().to_owned();
    let target = Arc::clone(target);
    let handle = window.clone();
    window.with_webview(move |platform| {
        let report_app = app.clone();
        let report_label = label.clone();
        let decide = move |url: &str, pem: &str| {
            certificate_accepted(
                &report_app,
                &report_label,
                &target,
                url,
                fingerprint_of_pem(pem),
            )
        };
        let result = webview2::guard(
            &platform.controller(),
            Box::new(decide),
            load.as_ref().map(Url::as_str),
        );
        if let Err(error) = result {
            // Fail closed: without the check nothing is loaded.
            tracing::warn!(event = "web_certificate_guard_failed", %error);
            let _ = handle.destroy();
        }
    })
}

/// No certificate exception on other platforms: only trusted certificates load.
#[cfg(not(any(target_os = "linux", windows)))]
fn guard_certificates(
    _app: &AppHandle,
    window: &WebviewWindow,
    target: &Arc<Target>,
    load: Option<Url>,
) -> tauri::Result<()> {
    let _ = (&target.pin, &target.profile_id, &target.reported);
    match load {
        Some(url) => window.navigate(url),
        None => Ok(()),
    }
}

#[cfg(windows)]
#[path = "web_webview2.rs"]
mod webview2;

/// Opens (or focuses) the window of a web session. Asynchronous on purpose: creating a
/// window from a synchronous command deadlocks WebView2.
#[tauri::command]
pub async fn web_open(app: AppHandle, request: WebOpenRequest) -> Result<(), String> {
    let url = parse_web_url(&request.url)?;
    let pin = normalized_pin(request.pinned_cert_sha256.as_deref())?;
    let label = match request.profile_id {
        Some(id) => format!("web-{id}"),
        None => format!("web-{}", uuid::Uuid::new_v4()),
    };
    let data_dir = match crate::detect_portable_data_dir() {
        Some(path) => path,
        None => app
            .path()
            .app_local_data_dir()
            .map_err(|error| error.to_string())?,
    };
    let title: String = request
        .title
        .chars()
        .filter(|character| !character.is_control())
        .take(120)
        .collect();
    let target = Arc::new(Target {
        host: bare_host(&url),
        url: url.clone(),
        pin,
        title,
        profile_id: request.profile_id,
        // One profile per saved session: a certificate accepted for one is not for another.
        data_dir: data_dir.join("web-profile").join(match request.profile_id {
            Some(id) => id.to_string(),
            None => "quick".into(),
        }),
        username: request.username.filter(|value| !value.trim().is_empty()),
        credential_ref: request
            .credential_ref
            .filter(|value| !value.trim().is_empty()),
        reported: AtomicBool::new(false),
    });
    if let Some(window) = app.get_webview_window(&label) {
        // Opening a session again brings its window back and offers the credentials again.
        if let Ok(page) = window.url() {
            fill_login(&window, &target, &page);
        }
        let _ = window.unminimize();
        return window.set_focus().map_err(|error| error.to_string());
    }
    if url.scheme() == "https" {
        // Report a locked vault or a missing entry now rather than leave the form empty.
        read_secrets(&app, &target)?;
    }
    let loaded = Arc::clone(&target);
    let window = window_builder(&app, &label, &target)
        // Set here and not in `window_builder`: popups never receive credentials.
        .on_page_load(move |window, payload| {
            if matches!(payload.event(), PageLoadEvent::Finished) {
                fill_login(&window, &loaded, payload.url());
            }
        })
        .inner_size(1280.0, 860.0)
        .build()
        .map_err(|error| error.to_string())?;
    guard_certificates(&app, &window, &target, Some(url)).map_err(|error| {
        let _ = window.destroy();
        error.to_string()
    })
}

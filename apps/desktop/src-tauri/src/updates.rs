//! Update notification.
//!
//! McFlyConnect never downloads or installs anything and never launches a binary.
//! It can only ask GitHub which release is the latest published one and, if it is
//! newer than the running version, tell the interface so that it can offer a link to
//! the release page. The only network traffic is one HTTPS `GET` to
//! `api.github.com` carrying `User-Agent: McFlyConnect/<version>`; nothing else
//! identifies the user or the machine.
//!
//! Nothing taken from the answer is shown as is: only a validated version number and
//! a `YYYY-MM-DD` date leave this module, and the release page address is rebuilt
//! here from a validated tag, never copied from the answer.

use reqwest::redirect::Policy;
use semver::Version;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/McFlyPartages/McFlyConnect/releases/latest";
const RELEASE_PAGE_PREFIX: &str = "https://github.com/McFlyPartages/McFlyConnect/releases/tag/";
const ALLOWED_HOSTS: [&str; 2] = ["api.github.com", "github.com"];
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_BODY_BYTES: usize = 256 * 1024;
const MAX_REDIRECTS: usize = 3;
const MAX_TAG_LEN: usize = 64;
/// Release list used when pre-releases are included: the 30 most recent releases (drafts are not
/// listed to anonymous clients and are ignored anyway).
const RELEASE_LIST_URL: &str =
    "https://api.github.com/repos/McFlyPartages/McFlyConnect/releases?per_page=30";
/// A list carries 30 releases and their notes (a release body can reach 125 KiB): 1 MiB is the bound,
/// still read incrementally, instead of the 256 KiB of a single release.
const MAX_LIST_BODY_BYTES: usize = 1024 * 1024;
/// Minimum delay between two automatic checks.
pub const CHECK_INTERVAL_SECS: u64 = 24 * 60 * 60;

/// Where and how the latest release is asked for. Production code can only build
/// [`Endpoint::production`]; a local address exists in unit tests only, so no
/// environment variable or setting can redirect the request.
#[derive(Debug, Clone)]
pub struct Endpoint {
    url: String,
    allowed_hosts: Vec<String>,
    https_only: bool,
    timeout: Duration,
    max_body: usize,
    /// Ask for the release list and propose the highest published version, pre-releases included.
    prereleases: bool,
}

impl Endpoint {
    pub fn production(prereleases: bool) -> Self {
        Self {
            url: if prereleases { RELEASE_LIST_URL } else { LATEST_RELEASE_URL }.to_owned(),
            prereleases,
            allowed_hosts: ALLOWED_HOSTS
                .iter()
                .map(|host| (*host).to_owned())
                .collect(),
            https_only: true,
            timeout: REQUEST_TIMEOUT,
            max_body: if prereleases { MAX_LIST_BODY_BYTES } else { MAX_BODY_BYTES },
        }
    }

    #[cfg(test)]
    fn local(url: String) -> Self {
        Self {
            url,
            allowed_hosts: vec!["127.0.0.1".to_owned()],
            https_only: false,
            timeout: Duration::from_secs(5),
            max_body: MAX_BODY_BYTES,
            prereleases: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateError {
    Offline,
    Timeout,
    RateLimited,
    RedirectRefused,
    TooLarge,
    InvalidResponse,
    HttpStatus,
}

impl UpdateError {
    /// Stable code understood by the interface (which owns the wording).
    pub fn code(self) -> &'static str {
        match self {
            Self::Offline => "offline",
            Self::Timeout => "timeout",
            Self::RateLimited => "rateLimited",
            Self::RedirectRefused => "redirectRefused",
            Self::TooLarge => "tooLarge",
            Self::InvalidResponse => "invalidResponse",
            Self::HttpStatus => "httpStatus",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(
    tag = "status",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum CheckResult {
    UpToDate {
        current: String,
    },
    Available {
        current: String,
        latest: String,
        url: String,
        published: Option<String>,
        /// The version is a pre-release (only offered when the user asked for them).
        prerelease: bool,
        /// The user chose to ignore this version (or an older one).
        ignored: bool,
    },
}

/// The latest published release, as validated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    tag: String,
    published: Option<String>,
}

impl Release {
    fn is_prerelease(&self) -> bool {
        parse_tag(&self.tag).is_some_and(|version| !version.pre.is_empty())
    }
}

#[derive(Deserialize)]
struct ReleaseDocument {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    published_at: Option<String>,
}

/// Validates a release tag (`v1.2.3` or `1.2.3`): at most 64 characters among
/// `[0-9A-Za-z.+-]` and a valid semantic version. Pre-releases are valid versions
/// here; callers decide whether to propose them (they never do).
pub fn parse_tag(tag: &str) -> Option<Version> {
    if tag.is_empty()
        || tag.len() > MAX_TAG_LEN
        || !tag
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'+' | b'-'))
    {
        return None;
    }
    Version::parse(tag.strip_prefix('v').unwrap_or(tag)).ok()
}

/// The page of a release, rebuilt from a tag that passed [`parse_tag`].
pub fn release_url(tag: &str) -> Option<String> {
    parse_tag(tag).map(|_| format!("{RELEASE_PAGE_PREFIX}{tag}"))
}

fn short_date(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let well_formed = bytes.len() >= 10
        && bytes[..10]
            .iter()
            .enumerate()
            .all(|(index, byte)| match index {
                4 | 7 => *byte == b'-',
                _ => byte.is_ascii_digit(),
            })
        && (bytes.len() == 10 || bytes[10] == b'T');
    well_formed.then(|| value[..10].to_owned())
}

/// Turns the body of the answer into a release worth proposing, if any.
/// `Ok(None)` means: nothing to propose (draft, pre-release).
fn parse_release(body: &[u8]) -> Result<Option<Release>, UpdateError> {
    let document: ReleaseDocument =
        serde_json::from_slice(body).map_err(|_| UpdateError::InvalidResponse)?;
    if document.draft || document.prerelease {
        return Ok(None);
    }
    let version = parse_tag(&document.tag_name).ok_or(UpdateError::InvalidResponse)?;
    if !version.pre.is_empty() {
        return Ok(None);
    }
    Ok(Some(Release {
        tag: document.tag_name,
        published: document.published_at.as_deref().and_then(short_date),
    }))
}

/// The highest published version of a release list, pre-releases included. Drafts and entries whose
/// tag is invalid are skipped without spoiling the others; ordering is semantic versioning
/// (2026.12.10 is above 2026.12.9, 2026.12.1-beta.1 is below 2026.12.1).
fn parse_release_list(body: &[u8]) -> Result<Option<Release>, UpdateError> {
    let entries: Vec<serde_json::Value> =
        serde_json::from_slice(body).map_err(|_| UpdateError::InvalidResponse)?;
    let mut best: Option<(Version, Release)> = None;
    for entry in entries {
        let Ok(document) = serde_json::from_value::<ReleaseDocument>(entry) else {
            continue;
        };
        if document.draft {
            continue;
        }
        let Some(version) = parse_tag(&document.tag_name) else {
            continue;
        };
        if best.as_ref().is_some_and(|(top, _)| *top >= version) {
            continue;
        }
        let release = Release {
            tag: document.tag_name,
            published: document.published_at.as_deref().and_then(short_date),
        };
        best = Some((version, release));
    }
    Ok(best.map(|(_, release)| release))
}

fn evaluate(
    current: &str,
    release: Option<&Release>,
    ignored: Option<&str>,
    allow_prerelease: bool,
) -> CheckResult {
    let up_to_date = || CheckResult::UpToDate {
        current: current.to_owned(),
    };
    let (Some(release), Some(running)) = (release, parse_tag(current)) else {
        return up_to_date();
    };
    let Some(latest) = parse_tag(&release.tag) else {
        return up_to_date();
    };
    let Some(url) = release_url(&release.tag) else {
        return up_to_date();
    };
    if (!latest.pre.is_empty() && !allow_prerelease) || latest <= running {
        return up_to_date();
    }
    let ignored = ignored
        .and_then(parse_tag)
        .is_some_and(|ignored_version| latest <= ignored_version);
    CheckResult::Available {
        current: current.to_owned(),
        latest: latest.to_string(),
        url,
        published: release.published.clone(),
        prerelease: !latest.pre.is_empty(),
        ignored,
    }
}

fn classify(error: &reqwest::Error) -> UpdateError {
    if error.is_timeout() {
        UpdateError::Timeout
    } else if error.is_redirect() {
        UpdateError::RedirectRefused
    } else if error.is_connect() || error.is_request() {
        UpdateError::Offline
    } else {
        UpdateError::InvalidResponse
    }
}

/// One bounded, verified HTTPS request. The body is read chunk by chunk and the
/// request is abandoned as soon as it exceeds the limit.
async fn fetch_latest(endpoint: &Endpoint, current: &str) -> Result<Option<Release>, UpdateError> {
    let hosts = endpoint.allowed_hosts.clone();
    let https_only = endpoint.https_only;
    let redirects = Policy::custom(move |attempt| {
        // `previous` includes the first request, hence `<=`.
        let allowed = attempt.previous().len() <= MAX_REDIRECTS
            && attempt
                .url()
                .host_str()
                .is_some_and(|host| hosts.iter().any(|known| known == host))
            && (!https_only || attempt.url().scheme() == "https");
        if allowed {
            attempt.follow()
        } else {
            attempt.error("redirect refused")
        }
    });
    let client = reqwest::Client::builder()
        .user_agent(format!("McFlyConnect/{current}"))
        .timeout(endpoint.timeout)
        .redirect(redirects)
        .https_only(endpoint.https_only)
        .build()
        .map_err(|_| UpdateError::Offline)?;
    let mut response = client
        .get(&endpoint.url)
        .header(reqwest::header::ACCEPT, "application/vnd.github+json")
        .send()
        .await
        .map_err(|error| classify(&error))?;
    match response.status().as_u16() {
        200 => {}
        // No release published yet.
        404 => return Ok(None),
        403 | 429 => return Err(UpdateError::RateLimited),
        _ => return Err(UpdateError::HttpStatus),
    }
    if response
        .content_length()
        .is_some_and(|length| length > endpoint.max_body as u64)
    {
        return Err(UpdateError::TooLarge);
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|error| classify(&error))? {
        if body.len() + chunk.len() > endpoint.max_body {
            return Err(UpdateError::TooLarge);
        }
        body.extend_from_slice(&chunk);
    }
    if endpoint.prereleases {
        parse_release_list(&body)
    } else {
        parse_release(&body)
    }
}

/// What is remembered between launches (`update-check.json`, next to the settings):
/// when GitHub was last asked, what it answered, and the version the user ignored.
/// It is rewritten only by this module.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UpdateState {
    last_check_unix: Option<u64>,
    latest_tag: Option<String>,
    latest_published: Option<String>,
    ignored_version: Option<String>,
    /// The remembered answer came from the pre-release list (absent in older files: stable only).
    checked_with_prereleases: bool,
}

pub struct UpdateStateStore {
    path: PathBuf,
    state: UpdateState,
}

impl UpdateStateStore {
    /// A missing or unreadable file is an empty state: this is a convenience, never a reason to fail.
    pub fn open(path: PathBuf) -> Self {
        let state = std::fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Self { path, state }
    }

    fn save(&self) {
        let Ok(json) = serde_json::to_vec_pretty(&self.state) else {
            return;
        };
        let temporary = self.path.with_extension("json.tmp");
        if std::fs::write(&temporary, json).is_ok()
            && std::fs::rename(&temporary, &self.path).is_err()
        {
            let _ = std::fs::remove_file(&temporary);
        }
    }

    fn cached_release(&self) -> Option<Release> {
        let tag = self.state.latest_tag.clone()?;
        parse_tag(&tag)?;
        Some(Release {
            tag,
            published: self.state.latest_published.clone(),
        })
    }

    fn record(&mut self, now: u64, release: Option<&Release>, prereleases: bool) {
        self.state.last_check_unix = Some(now);
        self.state.checked_with_prereleases = prereleases;
        self.state.latest_tag = release.map(|release| release.tag.clone());
        self.state.latest_published = release.and_then(|release| release.published.clone());
        self.save();
    }

    /// Remembers the version the user does not want to hear about again.
    pub fn ignore(&mut self, version: &str) -> Result<(), String> {
        let parsed = parse_tag(version).ok_or_else(|| "invalid version".to_owned())?;
        self.state.ignored_version = Some(parsed.to_string());
        self.save();
        Ok(())
    }
}

/// An automatic check is due once a day; a clock set back never blocks it forever.
pub fn check_is_due(last_check: Option<u64>, now: u64) -> bool {
    match last_check {
        None => true,
        Some(last) => last > now || now - last >= CHECK_INTERVAL_SECS,
    }
}

pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

fn lock(store: &Mutex<UpdateStateStore>) -> std::sync::MutexGuard<'_, UpdateStateStore> {
    store
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Check requested by the user: always asks, whatever the setting says; reports errors.
pub async fn manual_check(
    endpoint: &Endpoint,
    current: &str,
    store: &Mutex<UpdateStateStore>,
    now: u64,
) -> Result<CheckResult, UpdateError> {
    let release = fetch_latest(endpoint, current).await.inspect_err(|error| {
        tracing::debug!(code = error.code(), "manual update check failed");
    })?;
    let mut guard = lock(store);
    guard.record(now, release.as_ref(), endpoint.prereleases);
    Ok(evaluate(
        current,
        release.as_ref(),
        guard.state.ignored_version.as_deref(),
        endpoint.prereleases,
    ))
}

/// Check at launch. Without the setting nothing is sent at all; within 24 hours of the
/// previous check the remembered answer is used instead of the network; a failure is
/// silent (`None`).
pub async fn automatic_check(
    endpoint: &Endpoint,
    current: &str,
    enabled: bool,
    store: &Mutex<UpdateStateStore>,
    now: u64,
) -> Option<CheckResult> {
    if !enabled {
        return None;
    }
    {
        let guard = lock(store);
        // Changing the pre-release setting invalidates the remembered answer: ask again right away.
        let same_mode = guard.state.checked_with_prereleases == endpoint.prereleases;
        if same_mode && !check_is_due(guard.state.last_check_unix, now) {
            let result = evaluate(
                current,
                guard.cached_release().as_ref(),
                guard.state.ignored_version.as_deref(),
                endpoint.prereleases,
            );
            return matches!(result, CheckResult::Available { .. }).then_some(result);
        }
    }
    match fetch_latest(endpoint, current).await {
        Ok(release) => {
            let mut guard = lock(store);
            guard.record(now, release.as_ref(), endpoint.prereleases);
            let result = evaluate(
                current,
                release.as_ref(),
                guard.state.ignored_version.as_deref(),
                endpoint.prereleases,
            );
            matches!(result, CheckResult::Available { .. }).then_some(result)
        }
        Err(error) => {
            tracing::debug!(code = error.code(), "automatic update check failed");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    const NOW: u64 = 1_800_000_000;

    struct Fixture {
        endpoint: Endpoint,
        hits: Arc<AtomicUsize>,
        requests: Arc<Mutex<Vec<String>>>,
    }

    fn reply(status: &str, headers: &str, body: &[u8]) -> Vec<u8> {
        let mut out = format!(
            "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n{headers}\r\n",
            body.len()
        )
        .into_bytes();
        out.extend_from_slice(body);
        out
    }

    fn json_reply(body: &str) -> Vec<u8> {
        reply(
            "200 OK",
            "Content-Type: application/json\r\n",
            body.as_bytes(),
        )
    }

    /// A local HTTP server answering every request with `handler(port, index)` (`index` counts connections from 0); the delay is
    /// applied before the answer is written.
    async fn serve(
        handler: impl Fn(u16, usize) -> (Duration, Vec<u8>) + Send + Sync + 'static,
    ) -> Fixture {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let port = listener.local_addr().expect("addr").port();
        let hits = Arc::new(AtomicUsize::new(0));
        let requests = Arc::new(Mutex::new(Vec::new()));
        let (hits_task, requests_task) = (hits.clone(), requests.clone());
        let handler = Arc::new(handler);
        tokio::spawn(async move {
            while let Ok((mut socket, _)) = listener.accept().await {
                let index = hits_task.fetch_add(1, Ordering::SeqCst);
                let (requests, handler) = (requests_task.clone(), handler.clone());
                tokio::spawn(async move {
                    let mut buffer = Vec::new();
                    let mut chunk = [0u8; 1024];
                    while !buffer.windows(4).any(|window| window == b"\r\n\r\n") {
                        match socket.read(&mut chunk).await {
                            Ok(0) | Err(_) => return,
                            Ok(read) => buffer.extend_from_slice(&chunk[..read]),
                        }
                    }
                    requests
                        .lock()
                        .unwrap()
                        .push(String::from_utf8_lossy(&buffer).into_owned());
                    let (delay, answer) = handler(port, index);
                    tokio::time::sleep(delay).await;
                    let _ = socket.write_all(&answer).await;
                    let _ = socket.shutdown().await;
                });
            }
        });
        Fixture {
            endpoint: Endpoint::local(format!("http://127.0.0.1:{port}/latest")),
            hits,
            requests,
        }
    }

    async fn serve_json(body: &'static str) -> Fixture {
        serve(move |_, _| (Duration::ZERO, json_reply(body))).await
    }

    fn store() -> (tempfile::TempDir, Mutex<UpdateStateStore>) {
        let dir = tempfile::tempdir().expect("tempdir");
        let store = UpdateStateStore::open(dir.path().join("update-check.json"));
        (dir, Mutex::new(store))
    }

    async fn check(fixture: &Fixture, current: &str) -> Result<CheckResult, UpdateError> {
        let (_dir, store) = store();
        manual_check(&fixture.endpoint, current, &store, NOW).await
    }

    #[test]
    fn versions_compare_as_semver_not_as_text() {
        let v = |text: &str| parse_tag(text).expect(text);
        assert!(v("0.3.0") < v("0.3.1"));
        assert!(v("v0.3.1") < v("v0.10.0"));
        assert!(v("0.10.0") > v("0.9.9"));
        assert!(v("1.0.0-rc1") < v("1.0.0"));
    }

    #[test]
    fn tags_are_validated_strictly() {
        assert!(parse_tag("v0.4.0").is_some());
        assert!(parse_tag("0.4.0").is_some());
        assert!(parse_tag("v1.2.3-rc.1+build.5").is_some());
        for bad in [
            "",
            "v",
            "latest",
            "1.2",
            "v1.2.3 ",
            "v1.2.3/../x",
            "v1.2.3?x=1",
            "v1.2.3\n",
            "v1.2.3<b>",
            "vv1.2.3",
            "v1.2.3é",
        ] {
            assert!(parse_tag(bad).is_none(), "{bad:?} must be refused");
        }
        let long = format!("v1.2.3-{}", "a".repeat(60));
        assert!(long.len() > MAX_TAG_LEN && parse_tag(&long).is_none());
        let limit = format!("v1.2.3-{}", "a".repeat(MAX_TAG_LEN - 7));
        assert_eq!(limit.len(), MAX_TAG_LEN);
        assert!(parse_tag(&limit).is_some());
    }

    #[test]
    fn the_release_url_is_rebuilt_from_the_tag() {
        assert_eq!(
            release_url("v0.4.0").as_deref(),
            Some("https://github.com/McFlyPartages/McFlyConnect/releases/tag/v0.4.0")
        );
        assert_eq!(release_url("v0.4.0/../../evil"), None);
        assert_eq!(release_url("not a version"), None);
    }

    #[test]
    fn only_a_date_is_kept_from_the_publication_time() {
        assert_eq!(
            short_date("2026-12-19T10:00:00Z").as_deref(),
            Some("2026-12-19")
        );
        assert_eq!(short_date("2026-12-19").as_deref(), Some("2026-12-19"));
        assert_eq!(short_date("<script>alert(1)</script>"), None);
        assert_eq!(short_date("2026-12-19<b>"), None);
    }

    #[test]
    fn automatic_checks_are_due_once_a_day() {
        assert!(check_is_due(None, NOW));
        assert!(!check_is_due(Some(NOW - 60), NOW));
        assert!(!check_is_due(Some(NOW - CHECK_INTERVAL_SECS + 1), NOW));
        assert!(check_is_due(Some(NOW - CHECK_INTERVAL_SECS), NOW));
        assert!(
            check_is_due(Some(NOW + 5_000), NOW),
            "a clock set back must not block checks"
        );
    }

    #[tokio::test]
    async fn a_newer_release_is_reported_with_a_rebuilt_url() {
        let fixture = serve_json(
            r#"{"tag_name":"v0.3.1","html_url":"https://evil.example/phish","body":"<script>x</script>","published_at":"2026-12-20T08:00:00Z","prerelease":false,"draft":false}"#,
        )
        .await;
        let result = check(&fixture, "0.3.0").await.expect("check");
        assert_eq!(
            result,
            CheckResult::Available {
                current: "0.3.0".into(),
                latest: "0.3.1".into(),
                url: "https://github.com/McFlyPartages/McFlyConnect/releases/tag/v0.3.1".into(),
                published: Some("2026-12-20".into()),
                prerelease: false,
                ignored: false,
            }
        );
        let serialized = serde_json::to_string(&result).expect("json");
        assert!(
            !serialized.contains("evil") && !serialized.contains("script"),
            "{serialized}"
        );
    }

    #[tokio::test]
    async fn the_request_carries_only_the_agreed_headers() {
        let fixture = serve_json(r#"{"tag_name":"v26.12.0"}"#).await;
        check(&fixture, "26.12.0").await.expect("check");
        let request = fixture.requests.lock().unwrap()[0].to_lowercase();
        assert!(request.starts_with("get /latest http/1.1"), "{request}");
        assert!(
            request.contains("user-agent: mcflyconnect/26.12.0\r\n"),
            "{request}"
        );
        assert!(
            request.contains("accept: application/vnd.github+json\r\n"),
            "{request}"
        );
        for forbidden in ["cookie", "authorization", "x-"] {
            assert!(
                !request.contains(&format!("\r\n{forbidden}")),
                "{forbidden} sent: {request}"
            );
        }
    }

    #[tokio::test]
    async fn the_same_or_an_older_release_is_up_to_date() {
        for current in ["0.3.0", "0.4.0", "0.10.0"] {
            let fixture = serve_json(r#"{"tag_name":"v0.3.0"}"#).await;
            assert_eq!(
                check(&fixture, current).await.expect("check"),
                CheckResult::UpToDate {
                    current: current.into()
                }
            );
        }
        let fixture = serve_json(r#"{"tag_name":"0.10.0"}"#).await;
        assert!(matches!(
            check(&fixture, "0.9.9").await.expect("check"),
            CheckResult::Available { latest, .. } if latest == "0.10.0"
        ));
    }

    #[tokio::test]
    async fn pre_releases_and_drafts_are_never_proposed() {
        for body in [
            r#"{"tag_name":"v0.4.0","prerelease":true}"#,
            r#"{"tag_name":"v0.4.0","draft":true}"#,
            r#"{"tag_name":"v0.4.0-beta1"}"#,
        ] {
            let fixture = serve_json(body).await;
            assert!(
                matches!(
                    check(&fixture, "0.3.0").await,
                    Ok(CheckResult::UpToDate { .. })
                ),
                "{body}"
            );
        }
    }

    #[tokio::test]
    async fn a_missing_release_is_not_an_error() {
        let fixture = serve(|_, _| (Duration::ZERO, reply("404 Not Found", "", b"{}"))).await;
        assert!(matches!(
            check(&fixture, "0.3.0").await,
            Ok(CheckResult::UpToDate { .. })
        ));
    }

    #[tokio::test]
    async fn an_invalid_or_too_long_tag_is_refused() {
        let long = format!(r#"{{"tag_name":"v9.9.9-{}"}}"#, "a".repeat(80));
        let bodies = vec![
            r#"{"tag_name":"v9.9.9/../../evil"}"#.to_owned(),
            r#"{"tag_name":"latest"}"#.to_owned(),
            r#"{"tag_name":42}"#.to_owned(),
            r#"{"name":"no tag"}"#.to_owned(),
            long,
        ];
        for body in bodies {
            let body: &'static str = Box::leak(body.into_boxed_str());
            let fixture = serve_json(body).await;
            assert_eq!(
                check(&fixture, "0.3.0").await,
                Err(UpdateError::InvalidResponse),
                "{body}"
            );
        }
    }

    #[tokio::test]
    async fn invalid_json_is_refused() {
        for body in ["not json", "", "[1,2,3]", "<html>rate limit</html>"] {
            let fixture = serve_json(body).await;
            assert_eq!(
                check(&fixture, "0.3.0").await,
                Err(UpdateError::InvalidResponse),
                "{body:?}"
            );
        }
    }

    #[tokio::test]
    async fn a_response_over_the_size_limit_is_refused() {
        // Declared too large.
        let fixture = serve(|_, _| {
            (
                Duration::ZERO,
                reply("200 OK", "", &vec![b' '; MAX_BODY_BYTES + 1]),
            )
        })
        .await;
        assert_eq!(check(&fixture, "0.3.0").await, Err(UpdateError::TooLarge));
        // Without a declared length: closing the connection ends the body.
        let fixture = serve(|_, _| {
            let mut answer = b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n".to_vec();
            answer.extend(std::iter::repeat_n(b' ', MAX_BODY_BYTES + 10));
            (Duration::ZERO, answer)
        })
        .await;
        assert_eq!(check(&fixture, "0.3.0").await, Err(UpdateError::TooLarge));
    }

    #[tokio::test]
    async fn a_slow_server_times_out() {
        let mut fixture = serve(|_, _| {
            (
                Duration::from_secs(5),
                json_reply(r#"{"tag_name":"v9.9.9"}"#),
            )
        })
        .await;
        fixture.endpoint.timeout = Duration::from_millis(300);
        assert_eq!(check(&fixture, "0.3.0").await, Err(UpdateError::Timeout));
    }

    #[tokio::test]
    async fn a_redirect_to_another_domain_is_refused() {
        let fixture = serve(|port, _| {
            (
                Duration::ZERO,
                reply(
                    "302 Found",
                    &format!("Location: http://localhost:{port}/elsewhere\r\n"),
                    b"",
                ),
            )
        })
        .await;
        assert_eq!(
            check(&fixture, "0.3.0").await,
            Err(UpdateError::RedirectRefused)
        );
        // Only the first request reached a server: the redirect was not followed.
        assert_eq!(fixture.hits.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn a_redirect_inside_the_allowed_hosts_is_followed() {
        let fixture = serve(|port, index| {
            if index == 0 {
                let location = format!("Location: http://127.0.0.1:{port}/final\r\n");
                (Duration::ZERO, reply("302 Found", &location, b""))
            } else {
                (Duration::ZERO, json_reply(r#"{"tag_name":"v0.4.0"}"#))
            }
        })
        .await;
        assert!(matches!(
            check(&fixture, "0.3.0").await,
            Ok(CheckResult::Available { .. })
        ));
        assert_eq!(fixture.hits.load(Ordering::SeqCst), 2);
        // An endless chain stops at the redirect limit.
        let looping = serve(|port, _| {
            let location = format!("Location: http://127.0.0.1:{port}/again\r\n");
            (Duration::ZERO, reply("302 Found", &location, b""))
        })
        .await;
        assert_eq!(
            check(&looping, "0.3.0").await,
            Err(UpdateError::RedirectRefused)
        );
        assert_eq!(looping.hits.load(Ordering::SeqCst), MAX_REDIRECTS + 1);
    }

    #[tokio::test]
    async fn rate_limits_and_server_errors_have_their_own_codes() {
        let fixture = serve(|_, _| {
            (
                Duration::ZERO,
                reply("403 Forbidden", "X-RateLimit-Remaining: 0\r\n", b"{}"),
            )
        })
        .await;
        assert_eq!(
            check(&fixture, "0.3.0").await,
            Err(UpdateError::RateLimited)
        );
        let fixture = serve(|_, _| {
            (
                Duration::ZERO,
                reply("500 Internal Server Error", "", b"{}"),
            )
        })
        .await;
        assert_eq!(check(&fixture, "0.3.0").await, Err(UpdateError::HttpStatus));
    }

    #[tokio::test]
    async fn an_unreachable_server_is_offline() {
        let port = {
            let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
            listener.local_addr().expect("addr").port()
        };
        let endpoint = Endpoint::local(format!("http://127.0.0.1:{port}/latest"));
        let (_dir, store) = store();
        assert_eq!(
            manual_check(&endpoint, "0.3.0", &store, NOW).await,
            Err(UpdateError::Offline)
        );
    }

    #[test]
    fn the_production_endpoint_is_fixed_and_https_only() {
        let endpoint = Endpoint::production(false);
        assert_eq!(
            endpoint.url,
            "https://api.github.com/repos/McFlyPartages/McFlyConnect/releases/latest"
        );
        assert!(endpoint.https_only);
        assert_eq!(endpoint.allowed_hosts, ["api.github.com", "github.com"]);
        assert_eq!(endpoint.timeout, Duration::from_secs(10));
        assert_eq!(endpoint.max_body, 256 * 1024);
    }

    #[tokio::test]
    async fn the_release_check_sends_nothing_when_the_setting_is_off() {
        let fixture = serve_json(r#"{"tag_name":"v9.9.9"}"#).await;
        let (_dir, store) = store();
        assert_eq!(
            automatic_check(&fixture.endpoint, "0.3.0", false, &store, NOW).await,
            None
        );
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert_eq!(
            fixture.hits.load(Ordering::SeqCst),
            0,
            "no connection may be opened"
        );
        assert_eq!(
            lock(&store).state,
            UpdateState::default(),
            "nothing may be recorded either"
        );
    }

    #[tokio::test]
    async fn the_release_check_respects_the_24_hour_interval() {
        let fixture =
            serve_json(r#"{"tag_name":"v0.4.0","published_at":"2026-12-20T00:00:00Z"}"#).await;
        let (_dir, store) = store();
        let first = automatic_check(&fixture.endpoint, "0.3.0", true, &store, NOW).await;
        assert!(
            matches!(first, Some(CheckResult::Available { ref latest, .. }) if latest == "0.4.0")
        );
        assert_eq!(fixture.hits.load(Ordering::SeqCst), 1);
        // One hour later: the remembered answer is used, no request is sent.
        let again = automatic_check(&fixture.endpoint, "0.3.0", true, &store, NOW + 3_600).await;
        assert_eq!(again, first);
        assert_eq!(fixture.hits.load(Ordering::SeqCst), 1);
        // Once the application is upgraded, the remembered answer no longer applies.
        assert_eq!(
            automatic_check(&fixture.endpoint, "0.4.0", true, &store, NOW + 3_600).await,
            None
        );
        assert_eq!(fixture.hits.load(Ordering::SeqCst), 1);
        // A day later: a new request.
        automatic_check(
            &fixture.endpoint,
            "0.3.0",
            true,
            &store,
            NOW + CHECK_INTERVAL_SECS,
        )
        .await;
        assert_eq!(fixture.hits.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn the_automatic_check_fails_silently() {
        let fixture = serve(|_, _| {
            (
                Duration::ZERO,
                reply("500 Internal Server Error", "", b"oops"),
            )
        })
        .await;
        let (_dir, store) = store();
        assert_eq!(
            automatic_check(&fixture.endpoint, "0.3.0", true, &store, NOW).await,
            None
        );
        assert_eq!(
            lock(&store).state.last_check_unix,
            None,
            "a failure must not postpone the next try"
        );
    }

    #[tokio::test]
    async fn an_ignored_version_stays_hidden_until_a_newer_one_appears() {
        let fixture = serve_json(r#"{"tag_name":"v0.4.0"}"#).await;
        let (_dir, store) = store();
        lock(&store).ignore("v0.4.0").expect("ignore");
        let result = manual_check(&fixture.endpoint, "0.3.0", &store, NOW)
            .await
            .expect("check");
        assert!(matches!(
            result,
            CheckResult::Available { ignored: true, .. }
        ));
        let newer = serve_json(r#"{"tag_name":"v0.4.1"}"#).await;
        let result = manual_check(&newer.endpoint, "0.3.0", &store, NOW)
            .await
            .expect("check");
        assert!(matches!(
            result,
            CheckResult::Available { ignored: false, .. }
        ));
        assert!(lock(&store).ignore("../etc/passwd").is_err());
    }

    #[test]
    fn the_state_survives_a_restart_and_tolerates_damage() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("update-check.json");
        let mut store = UpdateStateStore::open(path.clone());
        store.ignore("0.5.0").expect("ignore");
        store.record(
            NOW,
            Some(&Release {
                tag: "v0.5.0".into(),
                published: Some("2026-12-20".into()),
            }),
            false,
        );
        let reopened = UpdateStateStore::open(path.clone());
        assert_eq!(reopened.state, store.state);
        assert_eq!(reopened.state.last_check_unix, Some(NOW));
        std::fs::write(&path, "{ truncated").expect("write");
        assert_eq!(
            UpdateStateStore::open(path.clone()).state,
            UpdateState::default()
        );
        std::fs::write(&path, r#"{"ignoredVersion":"1.0.0","somethingNew":true}"#).expect("write");
        assert_eq!(
            UpdateStateStore::open(path)
                .state
                .ignored_version
                .as_deref(),
            Some("1.0.0")
        );
    }

    fn list_endpoint(mut fixture: Fixture) -> Fixture {
        fixture.endpoint.prereleases = true;
        fixture
    }

    const LIST: &str = r#"[
        {"tag_name":"v2026.12.1-beta.1","prerelease":true,"published_at":"2026-12-19T10:00:00Z"},
        {"tag_name":"v2026.12.0","prerelease":false,"published_at":"2026-12-10T10:00:00Z"},
        {"tag_name":"v2026.12.9","draft":true},
        {"tag_name":"v0.3.0"}
    ]"#;

    #[test]
    fn the_production_endpoints_depend_on_the_prerelease_choice() {
        let stable = Endpoint::production(false);
        let beta = Endpoint::production(true);
        assert!(stable.url.ends_with("/releases/latest") && !stable.prereleases);
        assert_eq!(
            beta.url,
            "https://api.github.com/repos/McFlyPartages/McFlyConnect/releases?per_page=30"
        );
        assert!(beta.prereleases && beta.https_only);
        assert_eq!(beta.allowed_hosts, ["api.github.com", "github.com"]);
        assert_eq!(beta.max_body, 1024 * 1024, "a list may be larger than one release");
        assert_eq!(stable.max_body, 256 * 1024);
    }

    #[tokio::test]
    async fn the_list_gives_the_highest_published_version_beta_included_and_ignores_drafts() {
        let fixture = list_endpoint(serve_json(LIST).await);
        let result = check(&fixture, "2026.12.0").await.expect("check");
        assert_eq!(
            result,
            CheckResult::Available {
                current: "2026.12.0".into(),
                latest: "2026.12.1-beta.1".into(),
                url: "https://github.com/McFlyPartages/McFlyConnect/releases/tag/v2026.12.1-beta.1"
                    .into(),
                published: Some("2026-12-19".into()),
                prerelease: true,
                ignored: false,
            }
        );
        // From 0.3.0, the 2026.12.0 CalVer is already newer, and the beta is still the highest.
        assert!(matches!(
            check(&fixture, "0.3.0").await.expect("check"),
            CheckResult::Available { latest, prerelease: true, .. } if latest == "2026.12.1-beta.1"
        ));
    }

    #[tokio::test]
    async fn without_the_option_only_stable_releases_are_proposed() {
        // Stable mode asks for `releases/latest`, a single release: a beta answer is never proposed.
        let fixture = serve_json(r#"{"tag_name":"v2026.12.1-beta.1","prerelease":true}"#).await;
        assert!(matches!(check(&fixture, "2026.12.0").await, Ok(CheckResult::UpToDate { .. })));
        let fixture = serve_json(r#"{"tag_name":"v2026.12.0"}"#).await;
        assert!(matches!(
            check(&fixture, "0.3.0").await,
            Ok(CheckResult::Available { prerelease: false, .. })
        ));
        // A list is not a valid answer for the single-release request.
        let fixture = serve_json(LIST).await;
        assert_eq!(check(&fixture, "0.3.0").await, Err(UpdateError::InvalidResponse));
    }

    #[tokio::test]
    async fn calver_tags_compare_numerically_not_as_text() {
        let fixture = list_endpoint(
            serve_json(r#"[{"tag_name":"v2026.12.9"},{"tag_name":"v2026.12.10"},{"tag_name":"v2026.2.30"}]"#).await,
        );
        assert!(matches!(
            check(&fixture, "2026.12.2").await.expect("check"),
            CheckResult::Available { latest, .. } if latest == "2026.12.10"
        ));
        assert!(matches!(check(&fixture, "2026.12.10").await, Ok(CheckResult::UpToDate { .. })));
    }

    #[tokio::test]
    async fn a_beta_is_below_its_stable_and_above_the_previous_stable() {
        // Installed beta, stable of the same version published: offered.
        let fixture = list_endpoint(serve_json(r#"[{"tag_name":"v2026.12.1"},{"tag_name":"v2026.12.1-beta.1"}]"#).await);
        assert!(matches!(
            check(&fixture, "2026.12.1-beta.1").await.expect("check"),
            CheckResult::Available { latest, prerelease: false, .. } if latest == "2026.12.1"
        ));
        // Installed stable, only an older beta of the same version in the list: up to date.
        let fixture = list_endpoint(serve_json(r#"[{"tag_name":"v2026.12.1-beta.2","prerelease":true}]"#).await);
        assert!(matches!(check(&fixture, "2026.12.1").await, Ok(CheckResult::UpToDate { .. })));
        // Installed beta.1 and a newer beta.2: offered, flagged as pre-release.
        assert!(matches!(
            check(&fixture, "2026.12.1-beta.1").await.expect("check"),
            CheckResult::Available { prerelease: true, .. }
        ));
    }

    #[tokio::test]
    async fn invalid_entries_of_the_list_are_skipped_without_breaking_the_rest() {
        let fixture = list_endpoint(
            serve_json(
                r#"[{"tag_name":"latest"},{"tag_name":"v9.9.9/../../x"},{"name":"no tag"},{"tag_name":42},
                    {"tag_name":"v9.9.9-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"},
                    {"tag_name":"v2026.12.2"}]"#,
            )
            .await,
        );
        assert!(matches!(
            check(&fixture, "2026.12.0").await.expect("check"),
            CheckResult::Available { latest, url, .. }
                if latest == "2026.12.2" && url.ends_with("/releases/tag/v2026.12.2")
        ));
        // Nothing valid at all: nothing to propose, not an error.
        let fixture = list_endpoint(serve_json(r#"[{"tag_name":"nope"}]"#).await);
        assert!(matches!(check(&fixture, "0.3.0").await, Ok(CheckResult::UpToDate { .. })));
        let fixture = list_endpoint(serve_json("[]").await);
        assert!(matches!(check(&fixture, "0.3.0").await, Ok(CheckResult::UpToDate { .. })));
        let fixture = list_endpoint(serve_json(r#"{"tag_name":"v1.0.0"}"#).await);
        assert_eq!(check(&fixture, "0.3.0").await, Err(UpdateError::InvalidResponse));
    }

    #[tokio::test]
    async fn an_oversized_list_is_refused() {
        let mut fixture = list_endpoint(
            serve(|_, _| (Duration::ZERO, reply("200 OK", "", &vec![b' '; 1024 * 1024 + 1]))).await,
        );
        fixture.endpoint.max_body = Endpoint::production(true).max_body;
        assert_eq!(check(&fixture, "0.3.0").await, Err(UpdateError::TooLarge));
    }

    #[tokio::test]
    async fn changing_the_prerelease_option_asks_again_without_waiting_a_day() {
        let fixture = serve(|_, index| {
            let body = if index == 0 { r#"{"tag_name":"v2026.12.0"}"# } else { LIST };
            (Duration::ZERO, json_reply(body))
        })
        .await;
        let mut endpoint = fixture.endpoint.clone();
        let (_dir, store) = store();
        let first = automatic_check(&endpoint, "2026.12.0", true, &store, NOW).await;
        assert_eq!(first, None, "the stable release is the one installed");
        assert_eq!(fixture.hits.load(Ordering::SeqCst), 1);
        // Same option, one hour later: the remembered answer, no request.
        automatic_check(&endpoint, "2026.12.0", true, &store, NOW + 3_600).await;
        assert_eq!(fixture.hits.load(Ordering::SeqCst), 1);
        // The user ticks the box: the remembered answer is dropped and GitHub is asked again.
        endpoint.prereleases = true;
        let second = automatic_check(&endpoint, "2026.12.0", true, &store, NOW + 3_700).await;
        assert_eq!(fixture.hits.load(Ordering::SeqCst), 2);
        assert!(matches!(second, Some(CheckResult::Available { prerelease: true, .. })));
        // And back: a pre-release answer is never reused for the stable mode.
        endpoint.prereleases = false;
        let third = automatic_check(&endpoint, "2026.12.0", true, &store, NOW + 3_800).await;
        assert_eq!(fixture.hits.load(Ordering::SeqCst), 3);
        assert_eq!(third, None);
    }

    #[test]
    fn older_state_files_count_as_stable_only() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("update-check.json");
        std::fs::write(&path, r#"{"lastCheckUnix":1,"latestTag":"v1.0.0"}"#).expect("write");
        assert!(!UpdateStateStore::open(path).state.checked_with_prereleases);
    }

    #[test]
    fn the_aa_m_n_version_scheme_orders_correctly() {
        let v = |text: &str| parse_tag(text).expect(text);
        assert!(v("26.12.0") > v("0.3.0"));
        assert!(v("26.12.10") > v("26.12.9"), "numeric, not lexical");
        assert!(v("26.12.1-beta.1") < v("26.12.1"));
        assert!(v("26.12.1-beta.1") > v("26.12.0"));
        assert!(v("27.1.0") > v("26.12.7"));
        assert!(v("v26.12.0") == v("26.12.0"));
        assert!(parse_tag("v26.12.0").is_some());
        assert!(parse_tag("26.12").is_none(), "two components are not a semantic version");
        assert!(parse_tag("v26.12").is_none());
        assert_eq!(
            release_url("v26.12.0").as_deref(),
            Some("https://github.com/McFlyPartages/McFlyConnect/releases/tag/v26.12.0")
        );
    }

    #[tokio::test]
    async fn the_running_26_12_0_is_compared_with_the_published_releases() {
        // The tag of the running version, with or without `v`: nothing to announce.
        for tag in ["v26.12.0", "26.12.0"] {
            let body: &'static str = Box::leak(format!(r#"{{"tag_name":"{tag}"}}"#).into_boxed_str());
            let fixture = serve_json(body).await;
            assert!(matches!(check(&fixture, "26.12.0").await, Ok(CheckResult::UpToDate { .. })), "{tag}");
        }
        // A newer stable release is announced, from the old 0.x versions too.
        let fixture = serve_json(r#"{"tag_name":"v26.12.10"}"#).await;
        assert!(matches!(check(&fixture, "26.12.9").await, Ok(CheckResult::Available { .. })));
        assert!(matches!(check(&fixture, "0.3.0").await, Ok(CheckResult::Available { .. })));
        let fixture = serve_json(r#"{"tag_name":"v27.1.0"}"#).await;
        assert!(matches!(check(&fixture, "26.12.7").await, Ok(CheckResult::Available { .. })));
        // A two-component tag is refused as an invalid answer.
        let fixture = serve_json(r#"{"tag_name":"v26.12"}"#).await;
        assert_eq!(check(&fixture, "26.12.0").await, Err(UpdateError::InvalidResponse));
    }

    #[tokio::test]
    async fn a_beta_after_the_running_26_12_0_is_visible_only_with_the_option() {
        // Option off: `releases/latest` never returns a pre-release, so the stable answer is the running one.
        let fixture = serve_json(r#"{"tag_name":"v26.12.0"}"#).await;
        assert!(matches!(check(&fixture, "26.12.0").await, Ok(CheckResult::UpToDate { .. })));
        // Option on: the list holds the beta, which is above the running version.
        let fixture = list_endpoint(
            serve_json(r#"[{"tag_name":"v26.12.1-beta.1","prerelease":true},{"tag_name":"v26.12.0"}]"#).await,
        );
        assert!(matches!(
            check(&fixture, "26.12.0").await.expect("check"),
            CheckResult::Available { latest, prerelease: true, .. } if latest == "26.12.1-beta.1"
        ));
        // Even with the option on, the running version is not announced to itself.
        let fixture = list_endpoint(serve_json(r#"[{"tag_name":"v26.12.0"}]"#).await);
        assert!(matches!(check(&fixture, "26.12.0").await, Ok(CheckResult::UpToDate { .. })));
        // The beta is installed and its stable release is out: announced as stable.
        let fixture = list_endpoint(
            serve_json(r#"[{"tag_name":"v26.12.1"},{"tag_name":"v26.12.1-beta.1","prerelease":true}]"#).await,
        );
        assert!(matches!(
            check(&fixture, "26.12.1-beta.1").await.expect("check"),
            CheckResult::Available { latest, prerelease: false, .. } if latest == "26.12.1"
        ));
    }
}

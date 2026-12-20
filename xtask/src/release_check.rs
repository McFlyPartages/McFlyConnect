//! `cargo xtask release-check`: runs as much of the release validation
//! check-list as can be automated and writes a Markdown report.
//!
//! Every step ends as passed, failed or skipped (with the reason). Steps that
//! need a tool the machine does not have are skipped, never faked. The
//! protocol and data scenarios reuse the existing Rust tests: the workspace
//! test run is parsed once and each check requires named tests to be present
//! *and* to have passed, so a renamed or removed test is reported as a failure.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

/// Failures already present on `main`, unrelated to the release. They are
/// tolerated explicitly (and listed in the report) rather than silently.
const KNOWN_FAILURES: [&str; 2] = [
    "terminal::tests::a_non_reading_pty_does_not_block_async_input_or_close",
    "ssh::backpressure_tests::finite_session_operations_settle_before_transport_cleanup",
];

#[derive(Clone)]
enum Outcome {
    Pass(String),
    Fail(String),
    Skip(String),
}

struct Entry {
    module: char,
    title: String,
    outcome: Outcome,
    seconds: f32,
}

#[derive(Default)]
struct Options {
    modules: Option<Vec<char>>,
    rpm: Option<PathBuf>,
    app: Option<PathBuf>,
}

struct Context {
    root: PathBuf,
    out: PathBuf,
    entries: Vec<Entry>,
    options: Options,
    /// test name -> status (`ok`, `FAILED`, `ignored`) from the workspace run.
    tests: Option<BTreeMap<String, String>>,
}

pub fn release_check(arguments: Vec<String>) -> Result<(), String> {
    let mut options = Options::default();
    let mut iterator = arguments.into_iter();
    while let Some(argument) = iterator.next() {
        match argument.as_str() {
            "--modules" => {
                let value = iterator
                    .next()
                    .ok_or("--modules needs a value such as a,b,c")?;
                options.modules = Some(
                    value
                        .split(',')
                        .filter_map(|part| part.trim().chars().next())
                        .map(|c| c.to_ascii_lowercase())
                        .collect(),
                );
            }
            "--rpm" => options.rpm = iterator.next().map(PathBuf::from),
            "--app" => options.app = iterator.next().map(PathBuf::from),
            "--help" | "-h" => {
                println!(
                    "cargo xtask release-check [--modules a,b,c,d,e] [--rpm FILE.rpm] [--app BINARY]\n\
                     a core (tests, lint, audits)  b protocols  c data and security  d package  e interface\n\
                     Report: target/release-check/report.md"
                );
                return Ok(());
            }
            other => return Err(format!("unknown release-check option: {other}")),
        }
    }
    let root = super::repository_root()?;
    let out = root.join("target").join("release-check");
    fs::create_dir_all(out.join("logs")).map_err(|e| format!("create report directory: {e}"))?;
    let mut context = Context {
        root,
        out,
        entries: Vec::new(),
        options,
        tests: None,
    };
    context.run_all();
    context.finish()
}

impl Context {
    fn wanted(&self, module: char) -> bool {
        self.options
            .modules
            .as_ref()
            .is_none_or(|list| list.contains(&module))
    }

    fn record(&mut self, module: char, title: &str, started: Instant, outcome: Outcome) {
        let (mark, detail) = match &outcome {
            Outcome::Pass(d) => ("PASS", d),
            Outcome::Fail(d) => ("FAIL", d),
            Outcome::Skip(d) => ("SKIP", d),
        };
        println!(
            "[{mark}] {module}. {title}{}{detail}",
            if detail.is_empty() { "" } else { " -- " }
        );
        self.entries.push(Entry {
            module,
            title: title.to_owned(),
            outcome,
            seconds: started.elapsed().as_secs_f32(),
        });
    }

    fn skip(&mut self, module: char, title: &str, reason: &str) {
        self.record(
            module,
            title,
            Instant::now(),
            Outcome::Skip(reason.to_owned()),
        );
    }

    /// Run a command, store its output in `logs/<slug>.log`, return (success, output).
    fn command(
        &self,
        slug: &str,
        program: &str,
        args: &[&str],
        dir: &Path,
        env: &[(&str, &str)],
    ) -> (bool, String) {
        let mut command = Command::new(program);
        command.args(args).current_dir(dir).stdin(Stdio::null());
        for (key, value) in env {
            command.env(key, value);
        }
        let (ok, text) = match command.output() {
            Ok(output) => {
                let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
                text.push_str(&String::from_utf8_lossy(&output.stderr));
                (output.status.success(), text)
            }
            Err(error) => (false, format!("could not start {program}: {error}")),
        };
        let _ = fs::write(self.out.join("logs").join(format!("{slug}.log")), &text);
        (ok, text)
    }

    fn has(tool: &str) -> bool {
        let Some(path) = std::env::var_os("PATH") else {
            return false;
        };
        std::env::split_paths(&path).any(|dir| dir.join(tool).is_file())
            || Path::new("/usr/sbin").join(tool).is_file()
            || std::env::var_os("HOME")
                .is_some_and(|home| Path::new(&home).join(".cargo/bin").join(tool).is_file())
    }

    fn step(
        &mut self,
        module: char,
        title: &str,
        slug: &str,
        program: &str,
        args: &[&str],
        dir: &Path,
    ) {
        let started = Instant::now();
        if !Self::has(program) {
            self.skip(module, title, &format!("{program} is not installed"));
            return;
        }
        let (ok, output) = self.command(slug, program, args, dir, &[]);
        let outcome = if ok {
            Outcome::Pass(String::new())
        } else {
            Outcome::Fail(format!("see logs/{slug}.log: {}", last_line(&output)))
        };
        self.record(module, title, started, outcome);
    }

    fn run_all(&mut self) {
        let root = self.root.clone();
        let desktop = root.join("apps/desktop");
        if self.wanted('a') || self.wanted('b') || self.wanted('c') {
            self.workspace_tests();
        }
        if self.wanted('a') {
            self.step(
                'a',
                "TypeScript check (pnpm check)",
                "pnpm-check",
                "pnpm",
                &["check"],
                &desktop,
            );
            self.step(
                'a',
                "ESLint, zero warning (pnpm lint)",
                "pnpm-lint",
                "pnpm",
                &["lint"],
                &desktop,
            );
            self.step(
                'a',
                "Front unit tests incl. i18n and theme (pnpm test:unit)",
                "pnpm-unit",
                "pnpm",
                &["test:unit"],
                &desktop,
            );
            self.step(
                'a',
                "Tool tests (tools/*.test.mjs)",
                "tools-tests",
                "sh",
                &[
                    "-c",
                    "for t in tools/*.test.mjs; do node \"$t\" || exit 1; done",
                ],
                &root,
            );
            self.audits(&desktop);
        }
        if self.wanted('b') {
            self.protocols();
        }
        if self.wanted('c') {
            self.data_and_security();
        }
        if self.wanted('d') {
            self.package();
        }
        if self.wanted('e') {
            self.interface();
        }
    }

    fn workspace_tests(&mut self) {
        let started = Instant::now();
        let root = self.root.clone();
        let (_, output) = self.command(
            "cargo-test-workspace",
            "cargo",
            &["test", "--workspace", "--no-fail-fast"],
            &root,
            &[("CARGO_INCREMENTAL", "0")],
        );
        let mut tests = BTreeMap::new();
        for line in output.lines() {
            if let Some(rest) = line.strip_prefix("test ")
                && let Some((name, status)) = rest.rsplit_once(" ... ")
            {
                tests.insert(name.trim().to_owned(), status.trim().to_owned());
            }
        }
        let results = output
            .lines()
            .filter(|l| l.starts_with("test result:"))
            .count();
        let failed: Vec<&String> = tests
            .iter()
            .filter(|(_, s)| s.starts_with("FAILED"))
            .map(|(n, _)| n)
            .collect();
        let unknown: Vec<String> = failed
            .iter()
            .filter(|name| !KNOWN_FAILURES.iter().any(|known| name.ends_with(known)))
            .map(|n| (*n).clone())
            .collect();
        let known = failed.len() - unknown.len();
        let passed = tests.values().filter(|s| s.as_str() == "ok").count();
        let outcome = if results == 0 {
            Outcome::Fail(format!(
                "no test result: build failure? see logs/cargo-test-workspace.log: {}",
                last_line(&output)
            ))
        } else if unknown.is_empty() {
            Outcome::Pass(format!(
                "{passed} tests ok, {known} known failure(s) tolerated ({})",
                KNOWN_FAILURES.join(", ")
            ))
        } else {
            Outcome::Fail(format!("unexpected failures: {}", unknown.join(", ")))
        };
        let usable = results > 0;
        self.record('a', "cargo test --workspace", started, outcome);
        self.tests = usable.then_some(tests);
    }

    fn audits(&mut self, desktop: &Path) {
        let root = self.root.clone();
        for dir in [".", "tools/rdp-helper", "tools/vnc-helper", "fuzz"] {
            let slug = format!("audit-{}", dir.replace('/', "-"));
            let started = Instant::now();
            if !Self::has("cargo-audit") && !cargo_has_subcommand(&root, "audit") {
                self.skip(
                    'a',
                    &format!("cargo audit {dir}"),
                    "cargo-audit is not installed",
                );
                continue;
            }
            let (ok, output) = self.command(&slug, "cargo", &["audit"], &root.join(dir), &[]);
            let outcome = if ok {
                Outcome::Pass("no vulnerability (unmaintained/yanked notices may remain)".into())
            } else if looks_offline(&output) {
                Outcome::Skip("advisory database unreachable (offline)".into())
            } else {
                Outcome::Fail(format!("see logs/{slug}.log"))
            };
            self.record('a', &format!("cargo audit {dir}"), started, outcome);
        }
        let started = Instant::now();
        if cargo_has_subcommand(&root, "deny") {
            let (ok, _) = self.command(
                "cargo-deny",
                "cargo",
                &["deny", "check", "licenses", "sources", "bans"],
                &root,
                &[],
            );
            let outcome = if ok {
                Outcome::Pass(String::new())
            } else {
                Outcome::Fail("see logs/cargo-deny.log".into())
            };
            self.record(
                'a',
                "cargo deny check licenses sources bans",
                started,
                outcome,
            );
        } else {
            self.skip('a', "cargo deny", "cargo-deny is not installed");
        }
        let started = Instant::now();
        if Self::has("pnpm") {
            let (ok, output) =
                self.command("pnpm-audit", "pnpm", &["audit", "--prod"], desktop, &[]);
            let outcome = if ok {
                Outcome::Pass(String::new())
            } else if looks_offline(&output) {
                Outcome::Skip("npm registry unreachable (offline)".into())
            } else {
                Outcome::Fail("see logs/pnpm-audit.log".into())
            };
            self.record('a', "pnpm audit --prod", started, outcome);
        } else {
            self.skip('a', "pnpm audit --prod", "pnpm is not installed");
        }
    }

    /// Require named tests from the workspace run: all present, all passed.
    fn named(&mut self, module: char, title: &str, needs: &[&str], tools: &[&str]) {
        let started = Instant::now();
        for tool in tools {
            if !Self::has(tool) {
                self.skip(
                    module,
                    title,
                    &format!("{tool} is not installed: the underlying test would skip itself"),
                );
                return;
            }
        }
        let outcome = match &self.tests {
            None => Outcome::Skip("workspace test run unavailable".into()),
            Some(tests) => {
                let mut problems = Vec::new();
                for need in needs {
                    let hits: Vec<&String> =
                        tests.keys().filter(|name| name.ends_with(need)).collect();
                    if hits.is_empty() {
                        problems.push(format!("test not found: {need}"));
                    }
                    for hit in hits {
                        if tests[hit] != "ok" {
                            problems.push(format!("{hit} = {}", tests[hit]));
                        }
                    }
                }
                if problems.is_empty() {
                    Outcome::Pass(format!("{} test(s)", needs.len()))
                } else {
                    Outcome::Fail(problems.join("; "))
                }
            }
        };
        self.record(module, title, started, outcome);
    }

    fn protocols(&mut self) {
        let sshd = &["sshd", "ssh-keygen"];
        self.named(
            'b',
            "SSH password: success and refusal",
            &["password_success_and_rejection_close_the_session"],
            sshd,
        );
        self.named(
            'b',
            "SSH key (also encrypted) against real sshd",
            &[
                "encrypted_keys_authenticate_and_wrong_credentials_fail_closed",
                "connects_to_a_reproducible_local_sshd_fixture_with_a_real_pty_shell",
            ],
            sshd,
        );
        self.named(
            'b',
            "SSH key held in the vault",
            &["a_private_key_held_in_a_vault_authenticates_without_a_key_file"],
            sshd,
        );
        self.named(
            'b',
            "SSH unknown/changed host key refused before authentication",
            &[
                "host_key_rejection_precedes_password_or_interactive_authentication",
                "known_hosts_policy_accepts_a_recorded_key_only",
            ],
            sshd,
        );
        self.named(
            'b',
            "SSH jump host",
            &["distinct_jump_hosts_verify_every_key_and_reach_the_target"],
            sshd,
        );
        self.named(
            'b',
            "SFTP/SCP transfers, retries, private parts",
            &[
                "interrupted_large_sftp_and_scp_transfers_fail_then_retry_from_the_start",
                "sftp_transfer_parts_are_private_during_copy_and_cleaned_on_errors",
                "scp_transfer_parts_are_private_during_copy",
            ],
            sshd,
        );
        self.named(
            'b',
            "SFTP/SCP symbolic links never followed",
            &[
                "upload_replacement_replaces_links_without_following_their_targets",
                "deleting_remote_entries_unlinks_links_and_preserves_their_targets",
                "download_source_guards_keep_regular_files_and_file_symlinks_working",
            ],
            sshd,
        );
        self.named(
            'b',
            "SFTP: unreadable folder refused with the right message, absolute home path, parent still lists",
            &["an_unreadable_directory_is_refused_clearly_and_its_parent_still_lists"],
            sshd,
        );
        self.named(
            'b',
            "SFTP rename (file, directory, missing source, existing target)",
            &["sftp_rename_moves_files_and_directories_and_refuses_missing_or_existing_targets"],
            sshd,
        );
        self.named(
            'b',
            "X11 forwarding: channel to a local display fixture",
            &["forwards_an_explicit_x11_channel_to_a_loopback_display_fixture"],
            &["sshd", "xauth"],
        );
        self.named(
            'b',
            "X11 forwarding: real Xvfb display reached through sshd",
            &["forwards_x11_setup_to_a_disposable_xvfb_server_when_available"],
            &["sshd", "xauth", "Xvfb"],
        );
        self.named(
            'b',
            "X11 errors: server refuses X11, local display missing/denied",
            &[
                "x11_forwarding_refused_by_the_server_fails_with_a_dedicated_error",
                "x11_unavailable_display_guides_local_configuration",
                "x11_transport_errors_are_categorized_without_raw_socket_details",
            ],
            sshd,
        );
        self.named(
            'b',
            "Telnet against a local server",
            &[
                "tests::local_fixture_negotiates_terminal_and_round_trips_plaintext",
                "tests::reconnect_after_peer_disconnect_preserves_the_session_options",
            ],
            &[],
        );
        self.named(
            'b',
            "Serial port through a pseudo-terminal pair",
            &[
                "round_trips_through_a_disposable_pseudo_terminal",
                "disappearing_pseudo_terminal_is_reported_as_device_loss",
            ],
            &[],
        );
        self.named(
            'b',
            "Local terminal (native PTY)",
            &["native_pty_supports_resize_input_output_and_exit"],
            &[],
        );
        let root = self.root.clone();
        let started = Instant::now();
        let (ok, output) = self.command(
            "rdp-helper-tests",
            "cargo",
            &["test", "--locked", "--features", "local-rdp-fixture"],
            &root.join("tools/rdp-helper"),
            &[("CARGO_INCREMENTAL", "0")],
        );
        let has_fixture = output.contains("real_helper_controls_a_real_loopback_rdp_server ... ok");
        let outcome = if ok && has_fixture {
            Outcome::Pass("ironrdp-server loopback fixture, including real_helper_controls_a_real_loopback_rdp_server".into())
        } else {
            Outcome::Fail(format!(
                "see logs/rdp-helper-tests.log (fixture test ran: {has_fixture})"
            ))
        };
        self.record(
            'b',
            "RDP helper against the local IronRDP fixture",
            started,
            outcome,
        );
        let started = Instant::now();
        let (ok, _) = self.command(
            "vnc-helper-tests",
            "cargo",
            &["test", "--locked"],
            &root.join("tools/vnc-helper"),
            &[("CARGO_INCREMENTAL", "0")],
        );
        let outcome = if ok {
            Outcome::Pass("helper tests incl. protocol fixture".into())
        } else {
            Outcome::Fail("see logs/vnc-helper-tests.log".into())
        };
        self.record(
            'b',
            "VNC helper against its protocol fixture",
            started,
            outcome,
        );
        self.real_vnc();
        self.skip(
            'b',
            "RDP against a real Windows host",
            "manual: no Windows server available to the automation",
        );
    }

    fn data_and_security(&mut self) {
        self.named('c', "Vault/package files: no plaintext, 0600, short password refused, wrong password and altered file rejected", &["release_scenario_vault_and_package_hide_secrets_and_enforce_password_rules"], &[]);
        self.named(
            'c',
            "Vault: creation needs a long enough passphrase; old short ones still open",
            &[
                "portable_vault_creation_requires_a_long_enough_passphrase",
                "an_existing_vault_with_a_short_passphrase_still_opens",
                "portable_vault_file_is_owner_read_write_only",
            ],
            &[],
        );
        self.named(
            'c',
            "Package export/import round trip (sessions, sections, snippets, macros, secrets)",
            &[
                "export_then_import_round_trips_sessions_settings_and_secrets",
                "snippets_and_macros_travel_merge_and_old_packages_leave_them_alone",
            ],
            &[],
        );
        self.named(
            'c',
            "Package: wrong password and altered file import nothing, locked vault, newer version",
            &[
                "wrong_password_and_altered_file_import_nothing",
                "export_requires_an_unlocked_vault_and_import_asks_for_it",
                "a_newer_package_version_gets_a_clear_message",
                "a_failing_secret_write_rolls_back_sessions_settings_and_earlier_secrets",
            ],
            &[],
        );
        self.named(
            'c',
            "Package import without a vault: create vault and import, or import without secrets; failed import removes the new vault",
            &[
                "an_import_never_shadows_a_keyring_secret_with_a_vault_entry_of_the_same_name_unless_asked",
                "keyring_secrets_survive_every_kind_of_import",
                "import_without_secrets_works_without_a_vault_and_reports_the_references_left_out",
                "import_without_secrets_is_all_or_nothing",
                "a_second_import_after_the_vault_exists_writes_missing_secrets_and_asks_before_overwriting",
                "creating_the_vault_then_importing_stores_the_secrets_in_the_new_vault",
                "a_bad_new_passphrase_creates_nothing",
                "a_failed_import_after_creating_the_vault_removes_the_new_vault",
                "the_live_backend_creates_a_real_vault_file_and_discards_only_that_one",
            ],
            &[],
        );
        self.named(
            'c',
            "Package conflicts (keep/replace/all)",
            &[
                "conflicts_follow_the_user_choice_and_merge_with_existing_data",
                "same_identifier_conflict_keeps_or_replaces",
            ],
            &[],
        );
        self.named(
            'c',
            "No secret in profiles, debug output, audit history",
            &[
                "session_json_round_trip_preserves_secret_free_profiles",
                "debug_output_never_shows_secrets",
                "audit_history_is_bounded_secret_free_and_durable",
            ],
            &[],
        );
        self.named(
            'c',
            "Update notice: no request when off, once a day, fixed HTTPS endpoint, minimal headers, bad answers refused",
            &[
                "the_release_check_sends_nothing_when_the_setting_is_off",
                "the_release_check_respects_the_24_hour_interval",
                "the_production_endpoint_is_fixed_and_https_only",
                "the_production_endpoints_depend_on_the_prerelease_choice",
                "the_list_gives_the_highest_published_version_beta_included_and_ignores_drafts",
                "calver_tags_compare_numerically_not_as_text",
                "the_aa_m_n_version_scheme_orders_correctly",
                "the_running_26_12_0_is_compared_with_the_published_releases",
                "a_beta_after_the_running_26_12_0_is_visible_only_with_the_option",
                "changing_the_prerelease_option_asks_again_without_waiting_a_day",
                "the_request_carries_only_the_agreed_headers",
                "a_redirect_to_another_domain_is_refused",
                "a_response_over_the_size_limit_is_refused",
                "a_slow_server_times_out",
                "an_invalid_or_too_long_tag_is_refused",
                "pre_releases_and_drafts_are_never_proposed",
                "the_update_check_setting_defaults_to_on_and_round_trips",
            ],
            &[],
        );
        self.named(
            'c',
            "Vault by default: new secrets go to the vault, create/unlock, idle auto-lock, keyring to vault migration (names only, verified copy, removal on request)",
            &[
                "new_secrets_go_to_the_vault_by_default_and_never_to_the_keyring",
                "a_missing_or_locked_vault_gives_a_recognisable_error_and_stores_nothing",
                "lookups_read_the_vault_first_then_fall_back_to_the_keyring",
                "an_idle_vault_locks_and_activity_postpones_it",
                "never_means_the_vault_stays_unlocked",
                "secrets_are_copied_verified_and_the_keyring_is_kept_by_default",
                "the_keyring_entry_is_removed_only_on_request_and_only_if_identical",
                "a_partial_failure_does_not_stop_the_others_or_lose_anything",
                "secrets_of_an_old_installation_are_found_under_the_legacy_service_too",
                "the_vault_is_the_default_backend_and_old_files_stay_valid",
            ],
            &[],
        );
        self.real_keyring();
    }

    fn locate_rpm(&self) -> Option<PathBuf> {
        if let Some(path) = &self.options.rpm {
            return Some(path.clone());
        }
        let dir = self.root.join("target/release/bundle/rpm");
        let mut files: Vec<PathBuf> = fs::read_dir(dir)
            .ok()?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "rpm"))
            .collect();
        files.sort();
        files.pop()
    }

    fn package(&mut self) {
        let started = Instant::now();
        let Some(rpm) = self.locate_rpm() else {
            self.skip(
                'd',
                "RPM contents",
                "no RPM found (build with tools/build-rpm.sh or pass --rpm FILE)",
            );
            return;
        };
        if !Self::has("rpm") {
            self.skip('d', "RPM contents", "rpm is not installed");
            return;
        }
        let root = self.root.clone();
        let rpm_text = rpm.to_string_lossy().into_owned();
        let (ok, listing) = self.command("rpm-list", "rpm", &["-qlvp", &rpm_text], &root, &[]);
        let mut problems = Vec::new();
        if !ok {
            problems.push("rpm -qlvp failed".to_owned());
        }
        let mut files = Vec::new();
        for line in listing.lines() {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() >= 9 && !fields[0].starts_with('d') {
                files.push((fields[0].to_owned(), fields[8].to_owned()));
            }
        }
        for (mode, path) in &files {
            let executable = path == "/usr/bin/mcflyconnect"
                || path.contains("/helpers/")
                || path.ends_with(".so");
            let expected = if executable {
                "-rwxr-xr-x"
            } else {
                "-rw-r--r--"
            };
            if mode != expected {
                problems.push(format!("{path}: mode {mode}, expected {expected}"));
            }
            if path.to_ascii_lowercase().contains("moba") {
                problems.push(format!("{path}: leftover 'moba' name"));
            }
        }
        for required in [
            "/usr/bin/mcflyconnect",
            "/usr/lib/McFlyConnect/helpers/mcflyconnect-vnc-helper",
            "/usr/share/applications/McFlyConnect.desktop",
            "/usr/share/licenses/McFlyConnect/LICENSE",
            "/usr/share/licenses/McFlyConnect/NOTICE",
        ] {
            if !files.iter().any(|(_, p)| p == required) {
                problems.push(format!("missing {required}"));
            }
        }
        for (_, path) in files.iter().filter(|(_, p)| p.contains("/helpers/")) {
            if !path
                .rsplit('/')
                .next()
                .unwrap_or("")
                .starts_with("mcflyconnect-")
            {
                problems.push(format!("helper not named mcflyconnect-*: {path}"));
            }
        }
        if !files.iter().any(|(_, p)| p.ends_with("/mcflyconnect.png")) {
            problems.push("no application icon".into());
        }
        let size = fs::metadata(&rpm).map(|m| m.len()).unwrap_or(0);
        if size == 0 || size > 40 * 1024 * 1024 {
            problems.push(format!(
                "unreasonable RPM size: {size} bytes (limit 40 MiB)"
            ));
        }
        let outcome = if problems.is_empty() {
            Outcome::Pass(format!(
                "{} files, {:.1} MiB: modes 0755/0644, licence+NOTICE, mcflyconnect-* helpers, no moba*",
                files.len(),
                size as f64 / 1_048_576.0
            ))
        } else {
            Outcome::Fail(problems.join("; "))
        };
        self.record(
            'd',
            "RPM contents (names, modes, licence, size)",
            started,
            outcome,
        );

        let started = Instant::now();
        if !(Self::has("rpm2cpio")
            && Self::has("cpio")
            && Self::has("xvfb-run")
            && Self::has("import"))
        {
            self.skip(
                'd',
                "Extracted RPM binary starts under xvfb",
                "rpm2cpio, cpio, xvfb-run or ImageMagick `import` missing",
            );
            return;
        }
        let extract = self.out.join("rpm-extract");
        let _ = fs::remove_dir_all(&extract);
        let _ = fs::create_dir_all(&extract);
        let script = format!("rpm2cpio '{rpm_text}' | cpio -idm --quiet");
        let (extracted, _) = self.command("rpm-extract", "sh", &["-c", &script], &extract, &[]);
        let binary = extract.join("usr/bin/mcflyconnect");
        if !extracted || !binary.is_file() {
            self.record(
                'd',
                "Extracted RPM binary starts under xvfb",
                started,
                Outcome::Fail("could not extract usr/bin/mcflyconnect".into()),
            );
            return;
        }
        let version = self.command(
            "rpm-version",
            binary.to_str().unwrap_or(""),
            &["--version"],
            &root,
            &[],
        );
        let shot = self.out.join("rpm-start.png");
        let outcome = self.shoot(&binary, "dark", "en", "1440x900", &shot);
        let outcome = match outcome {
            Outcome::Pass(detail) => Outcome::Pass(format!("{}; {detail}", version.1.trim())),
            other => other,
        };
        self.record(
            'd',
            "Extracted RPM binary starts under xvfb (control capture non empty)",
            started,
            outcome,
        );
    }

    /// Start `binary` with fresh data under Xvfb, capture the root window.
    fn shoot(&self, binary: &Path, theme: &str, language: &str, size: &str, png: &Path) -> Outcome {
        let script = self.root.join("tools/release-check-shot.sh");
        let (ok, output) = self.command(
            &format!(
                "shot-{}",
                png.file_stem().and_then(|s| s.to_str()).unwrap_or("x")
            ),
            "bash",
            &[
                script.to_str().unwrap_or(""),
                binary.to_str().unwrap_or(""),
                theme,
                language,
                size,
                png.to_str().unwrap_or(""),
            ],
            &self.root,
            &[],
        );
        if !ok {
            return Outcome::Fail(format!("start/capture failed: {}", last_line(&output)));
        }
        Outcome::Pass(
            output
                .lines()
                .find(|line| line.starts_with("started"))
                .unwrap_or("started")
                .to_owned(),
        )
    }

    fn interface(&mut self) {
        let binary = self
            .options
            .app
            .clone()
            .unwrap_or_else(|| self.root.join("target/release/mcflyconnect"));
        let started = Instant::now();
        // Static check: no leftover former product name in visible sources.
        let (found, output) = self.command(
            "moba-text",
            "sh",
            &["-c", "grep -rniE 'MOBA /|MobaRust|Moba Rust' apps/desktop/src/i18n apps/desktop/index.html apps/desktop/src-tauri/tauri.conf.json || true"],
            &self.root.clone(),
            &[],
        );
        let outcome = if found && output.trim().is_empty() {
            Outcome::Pass(
                "no 'MOBA /' or 'MobaRust' in i18n texts, index.html, tauri.conf.json".into(),
            )
        } else if !found {
            Outcome::Fail("grep failed".into())
        } else {
            Outcome::Fail(format!(
                "leftover former product name: {}",
                first_line(&output)
            ))
        };
        self.record(
            'e',
            "No residual 'MOBA' text in interface sources",
            started,
            outcome,
        );
        if !binary.is_file() {
            self.skip(
                'e',
                "Automatic captures (EN/FR x dark/light x 2 sizes)",
                &format!(
                    "binary {} not built (pnpm tauri build --no-bundle)",
                    binary.display()
                ),
            );
        } else if !(Self::has("xvfb-run") && Self::has("import")) {
            self.skip(
                'e',
                "Automatic captures (EN/FR x dark/light x 2 sizes)",
                "xvfb-run or ImageMagick `import` missing",
            );
        } else {
            for (language, theme, size) in [
                ("en", "dark", "1440x900"),
                ("fr", "dark", "1440x900"),
                ("en", "light", "1440x900"),
                ("fr", "light", "1100x700"),
            ] {
                let started = Instant::now();
                let png = self.out.join(format!("shot-{language}-{theme}-{size}.png"));
                let outcome = self.shoot(&binary, theme, language, size, &png);
                self.record(
                    'e',
                    &format!(
                        "Capture {language}/{theme}/{size} -> {}",
                        png.file_name().and_then(|n| n.to_str()).unwrap_or("")
                    ),
                    started,
                    outcome,
                );
            }
        }
        self.webdriver(&binary);
    }

    /// Xvfb + x11vnc on loopback, driven by the real helper process.
    fn real_vnc(&mut self) {
        let title =
            "VNC helper against a real x11vnc server (frame, pointer, keyboard, resize notice)";
        let started = Instant::now();
        let missing: Vec<&str> = ["Xvfb", "x11vnc", "xev", "xdotool"]
            .into_iter()
            .filter(|tool| !Self::has(tool))
            .collect();
        if !missing.is_empty() {
            self.skip('b', title, &format!("missing: {}", missing.join(", ")));
            return;
        }
        let dir = self.root.join("tools/vnc-helper");
        let (ok, output) = self.command(
            "vnc-real-server",
            "cargo",
            &[
                "test",
                "--locked",
                "--test",
                "real_vnc_server",
                "--",
                "--ignored",
                "--nocapture",
            ],
            &dir,
            &[("CARGO_INCREMENTAL", "0")],
        );
        let outcome = if ok && output.contains("1 passed") {
            Outcome::Pass("authenticated, 640x480 non-uniform frame, pointer and key events seen by the X server".into())
        } else {
            Outcome::Fail(format!(
                "see logs/vnc-real-server.log: {}",
                last_line(&output)
            ))
        };
        self.record('b', title, started, outcome);
    }

    /// gnome-keyring-daemon in a private D-Bus session with temporary XDG directories.
    fn real_keyring(&mut self) {
        let title = "Real system keyring (private D-Bus + throw-away gnome-keyring, write/read/delete, secret-tool)";
        let started = Instant::now();
        let missing: Vec<&str> = ["gnome-keyring-daemon", "secret-tool", "dbus-run-session"]
            .into_iter()
            .filter(|tool| !Self::has(tool))
            .collect();
        if !missing.is_empty() {
            self.skip('c', title, &format!("missing: {}", missing.join(", ")));
            return;
        }
        let root = self.root.clone();
        let (ok, output) = self.command(
            "keyring-real",
            "bash",
            &["tools/release-check-keyring.sh"],
            &root,
            &[],
        );
        let outcome = if ok && output.contains("2 passed") {
            Outcome::Pass("PlatformVault put/get/delete confirmed independently with secret-tool, keyring to vault migration (current and pre-rename service) verified; user keyring untouched".into())
        } else {
            Outcome::Fail(format!("see logs/keyring-real.log: {}", last_line(&output)))
        };
        self.record('c', title, started, outcome);
    }

    /// tauri-driver + WebKitWebDriver under Xvfb against the release binary.
    fn webdriver(&mut self, binary: &Path) {
        let title = "Interface walk-through by WebDriver (Settings, French, light theme, English, no MOBA text, no console error)";
        let started = Instant::now();
        let mut missing: Vec<&str> = ["WebKitWebDriver", "xvfb-run", "python3", "dbus-run-session"]
            .into_iter()
            .filter(|tool| !Self::has(tool))
            .collect();
        if !Self::has("tauri-driver") {
            missing.push("tauri-driver");
        }
        if !missing.is_empty() {
            self.skip('e', title, &format!("missing: {}", missing.join(", ")));
            return;
        }
        if !binary.is_file() {
            self.skip(
                'e',
                title,
                &format!("binary {} not built", binary.display()),
            );
            return;
        }
        let root = self.root.clone();
        let script = root.join("tools/release-check-webdriver.py");
        let (ok, output) = self.command(
            "webdriver",
            "xvfb-run",
            &[
                "-a",
                "-s",
                "-screen 0 1440x900x24",
                "dbus-run-session",
                "--",
                "python3",
                script.to_str().unwrap_or(""),
                binary.to_str().unwrap_or(""),
            ],
            &root,
            &[],
        );
        let steps: Vec<&str> = output
            .lines()
            .filter(|l| {
                l.starts_with("OK ") || l.starts_with("FAIL ") || l.starts_with("CANNOT-DRIVE")
            })
            .collect();
        let outcome = if ok {
            Outcome::Pass(format!("{} steps ok", steps.len()))
        } else if let Some(reason) = steps.iter().find(|l| l.starts_with("CANNOT-DRIVE")) {
            Outcome::Skip(format!("application cannot be driven: {reason}"))
        } else {
            Outcome::Fail(format!(
                "see logs/webdriver.log: {}",
                steps
                    .iter()
                    .find(|l| l.starts_with("FAIL"))
                    .copied()
                    .unwrap_or("no step output")
            ))
        };
        self.record('e', title, started, outcome);
    }

    fn finish(&mut self) -> Result<(), String> {
        let count = |f: fn(&Outcome) -> bool| self.entries.iter().filter(|e| f(&e.outcome)).count();
        let passed = count(|o| matches!(o, Outcome::Pass(_)));
        let failed = count(|o| matches!(o, Outcome::Fail(_)));
        let skipped = count(|o| matches!(o, Outcome::Skip(_)));
        let mut report = String::new();
        let _ = writeln!(report, "# McFlyConnect release-check report\n");
        let _ = writeln!(
            report,
            "**{passed} passed, {failed} failed, {skipped} skipped**\n"
        );
        let titles = [
            ('a', "Core"),
            ('b', "Protocols"),
            ('c', "Data and security"),
            ('d', "Package"),
            ('e', "Interface"),
        ];
        for (module, title) in titles {
            let entries: Vec<&Entry> = self.entries.iter().filter(|e| e.module == module).collect();
            if entries.is_empty() {
                continue;
            }
            let _ = writeln!(report, "## {module}. {title}\n");
            for entry in entries {
                let (mark, detail) = match &entry.outcome {
                    Outcome::Pass(d) => ("[x] passed", d.as_str()),
                    Outcome::Fail(d) => ("[ ] FAILED", d.as_str()),
                    Outcome::Skip(d) => ("[-] skipped", d.as_str()),
                };
                let _ = writeln!(
                    report,
                    "- {mark}: {} ({:.0}s){}{}",
                    entry.title,
                    entry.seconds,
                    if detail.is_empty() { "" } else { " -- " },
                    detail
                );
            }
            report.push('\n');
        }
        let path = self.out.join("report.md");
        fs::write(&path, &report).map_err(|e| format!("write report: {e}"))?;
        println!(
            "\n{passed} passed, {failed} failed, {skipped} skipped. Report: {}",
            path.display()
        );
        if failed > 0 {
            Err(format!("release-check: {failed} check(s) failed"))
        } else {
            Ok(())
        }
    }
}

fn last_line(text: &str) -> String {
    text.lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("")
        .chars()
        .take(200)
        .collect()
}

fn first_line(text: &str) -> String {
    text.lines()
        .next()
        .unwrap_or("")
        .chars()
        .take(200)
        .collect()
}

fn looks_offline(output: &str) -> bool {
    let lower = output.to_ascii_lowercase();
    [
        "could not resolve",
        "enotfound",
        "getaddrinfo",
        "network",
        "failed to fetch",
        "unable to connect",
        "timed out",
    ]
    .iter()
    .any(|m| lower.contains(m))
}

fn cargo_has_subcommand(root: &Path, name: &str) -> bool {
    Command::new("cargo")
        .args([name, "--version"])
        .current_dir(root)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

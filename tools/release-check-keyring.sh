#!/bin/bash
# Used by `cargo xtask release-check`: run the real-keyring test against a
# throw-away gnome-keyring-daemon in a private D-Bus session. Never touches the
# user's keyring: every XDG directory is a temporary one.
set -uo pipefail
cd "$(dirname "$0")/.."
T=$(mktemp -d /tmp/mc-keyring.XXXXXX); chmod 700 "$T"
mkdir -p "$T/data" "$T/config" "$T/cache" "$T/run"; chmod 700 "$T/run"
cargo test -p mcflyconnect-vault --test real_keyring --no-run >/dev/null 2>&1 || true
export XDG_DATA_HOME=$T/data XDG_CONFIG_HOME=$T/config XDG_CACHE_HOME=$T/cache XDG_RUNTIME_DIR=$T/run
export MCFLYCONNECT_ISOLATED_KEYRING=1
cat > "$T/inner.sh" <<'INNER'
eval "$(printf '%s' 'release-check-test-password' | gnome-keyring-daemon --unlock --components=secrets)"
export GNOME_KEYRING_CONTROL SSH_AUTH_SOCK
cargo test -p mcflyconnect-vault --test real_keyring -- --ignored --nocapture
RC=$?
exit $RC
INNER
export T
dbus-run-session -- bash "$T/inner.sh"
RC=$?
# Stop only the daemon started for this run (identified by its private runtime dir).
for pid in $(pgrep -u "$(id -u)" gnome-keyring 2>/dev/null); do
  if tr '\0' '\n' < "/proc/$pid/environ" 2>/dev/null | grep -qx "XDG_RUNTIME_DIR=$T/run"; then kill "$pid" 2>/dev/null; fi
done
rm -rf "$T"
exit $RC

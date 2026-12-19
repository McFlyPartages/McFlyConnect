#!/bin/bash
# Used by `cargo xtask release-check`: start an app binary with brand-new data
# under a virtual X display and capture the screen.
#   release-check-shot.sh BINARY THEME(dark|light) LANG(en|fr) WIDTHxHEIGHT OUTPUT.png
set -uo pipefail
BIN=$1; THEME=$2; LANGUAGE=$3; SIZE=$4; PNG=$5
[ -x "$BIN" ] || { echo "binary not executable: $BIN" >&2; exit 2; }
R=$(mktemp -d /tmp/mc-release-check.XXXXXX)
D=$R/share/fr.mcflypartages.mcflyconnect
mkdir -p "$D" "$R/config" "$R/cache" "$R/home" "$(dirname "$PNG")"
cat > "$D/settings.json" <<JSON
{"schema_version":1,"settings":{"general":{"theme":"$THEME","language":"$LANGUAGE","confirmMultilinePaste":true,"sections":[]}}}
JSON
cat > "$R/run.sh" <<INNER
export HOME="$R/home" XDG_DATA_HOME="$R/share" XDG_CONFIG_HOME="$R/config" XDG_CACHE_HOME="$R/cache"
export WEBKIT_DISABLE_COMPOSITING_MODE=1 WEBKIT_DISABLE_DMABUF_RENDERER=1 LIBGL_ALWAYS_SOFTWARE=1 GDK_BACKEND=x11 NO_AT_BRIDGE=1
"$BIN" > "$R/app.log" 2>&1 &
APP=\$!
sleep 10
if ! kill -0 \$APP 2>/dev/null; then echo "application exited early" >&2; tail -5 "$R/app.log" >&2; exit 3; fi
import -window root "$PNG"
kill \$APP 2>/dev/null
INNER
timeout 90 xvfb-run -a -s "-screen 0 ${SIZE}x24" dbus-run-session -- bash "$R/run.sh"
RC=$?
rm -rf "$R"
[ $RC -eq 0 ] || exit $RC
[ -s "$PNG" ] || { echo "empty capture" >&2; exit 4; }
COLORS=$(identify -format %k "$PNG" 2>/dev/null || echo 0)
[ "${COLORS:-0}" -gt 20 ] || { echo "capture looks blank ($COLORS colors)" >&2; exit 5; }
echo "started, capture $(stat -c %s "$PNG") bytes, $COLORS colors"

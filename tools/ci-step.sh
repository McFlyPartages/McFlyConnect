#!/usr/bin/env bash
# Runs a command and keeps its exit code. When it fails, the last lines of its output are
# also written as a GitHub `::error` annotation, which is readable without being logged in
# (the raw job logs are not). Works with bash on Linux, macOS and Windows (Git Bash).
#   usage: ci-step.sh <annotation title> <command> [arguments...]
set -uo pipefail
title="${1:?usage: ci-step.sh <title> <command> [arguments...]}"
shift
log="$(mktemp)"
"$@" 2>&1 | tee "$log"
status="${PIPESTATUS[0]}"
if [ "$status" -ne 0 ]; then
  # Last 40 lines, 300 characters each, without ANSI colours; token-like values are redacted.
  message="$(tail -n 40 "$log" | cut -c1-300 \
    | sed -E $'s/\x1b\\[[0-9;]*[A-Za-z]//g; s/\r//g' \
    | sed -E 's/gh[pousr]_[A-Za-z0-9_]+/[redacted]/g; s/([Tt][Oo][Kk][Ee][Nn][=:] *)[^ ]+/\1[redacted]/g' \
    | awk 'BEGIN { ORS = "" } { gsub(/%/, "%25"); if (NR > 1) print "%0A"; print }')"
  printf '::error title=%s::exit code %s%%0A%s\n' "${title//[:,]/ }" "$status" "$message"
fi
rm -f "$log"
exit "$status"

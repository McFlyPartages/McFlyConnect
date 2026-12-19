#!/bin/sh
# Build the Fedora/RHEL package with the experimental RDP helper, reproducibly.
# umask 022 keeps package file modes at 0755/0644 (no group write).
set -eu
umask 022
cd "$(dirname "$0")/.."
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 MCFLYCONNECT_BUNDLE_EXPERIMENTAL_RDP=1
# Packaged files keep the mode of their source: normalise checkouts made with umask 002.
chmod 644 LICENSE NOTICE apps/desktop/src-tauri/icons/*.png apps/desktop/src-tauri/packaging/*
rm -f apps/desktop/src-tauri/helpers/*
rm -f target/release/bundle/rpm/*.rpm
cd apps/desktop
pnpm tauri build --bundles rpm

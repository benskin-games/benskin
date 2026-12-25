#!/usr/bin/env bash
# Keeps two things that the cache of CI leaves out, and without which Cargo builds all of Bevy again:
# - Cargo.lock, which is not in git. A new version of one small crate would reach everything that uses it.
# - The build of vendor/wgpu-hal. The cache leaves out what lies in this folder, and Bevy depends on it.
# Usage: kept-build.sh save|restore. The folder ~/kept is in the cache.
set -euo pipefail

cd "$(dirname "$0")/.."
kept=~/kept/build.tar
case ${1:-} in
save)
    mkdir -p "$(dirname "$kept")"
    shopt -s nullglob
    # This format keeps the parts of a second. Without them, Cargo finds a build older than what it used.
    tar --format=posix -cf "$kept" Cargo.lock target/*/deps/*wgpu_hal-* target/*/{.fingerprint,build}/wgpu-hal-*
    ;;
restore)
    # Cargo compares dates, and a checkout gives every file the date of today. The key of the cache holds
    # the content of vendor, so a saved build always fits.
    find vendor -exec touch -d 2020-01-01T00:00:00Z {} +
    if [ -f "$kept" ]; then tar -xf "$kept"; else echo "No kept build."; fi
    ;;
*)
    echo "Usage: kept-build.sh save|restore" >&2
    exit 2
    ;;
esac

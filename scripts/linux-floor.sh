#!/usr/bin/env bash
# Fails when a Linux program needs a newer glibc than the oldest system it is for.
# Usage: linux-floor.sh PROGRAM VERSION, such as linux-floor.sh target/package/benskin 2.39
set -euo pipefail

program=$1
oldest=$2
needs=$(objdump -T "$program" | grep -oP 'GLIBC_\K[0-9.]+' | sort -Vu | tail -n 1)
echo "$program needs glibc $needs. The oldest system it is for has $oldest."
[ "$(printf '%s\n' "$needs" "$oldest" | sort -V | tail -n 1)" = "$oldest" ]

#!/usr/bin/env bash
# Puts Blender for Linux in the folder $1, for the `daily` workflow.
# Usage: blender.sh FOLDER BENSKIN_ASSETS
#
# Blender's own site sometimes refuses GitHub's machines, so two mirrors stand behind it. The checksum
# here says that the file is the real one, wherever it comes from.
# BLENDER_SITES replaces the list of sites, to test the script.
set -euo pipefail

version=5.2.6
# From https://download.blender.org/release/Blender5.2/blender-5.2.6.sha256
sha256=cb46b4a3f2cb033e4a1813d024ca5b184bd8738194e5aca8e6d313cd8a4cde4e
sites=${BLENDER_SITES:-"https://download.blender.org https://mirrors.dotsrc.org/blender https://mirrors.ocf.berkeley.edu/blender"}

folder=$1
assets=$2

if ! grep -qx "blender = \"$version\"" "$assets/mise.toml"; then
  echo "benskin-assets wants another Blender: $(grep '^blender' "$assets/mise.toml" || echo none)." >&2
  echo "Change the version and the checksum in scripts/blender.sh." >&2
  exit 1
fi

if [ -x "$folder/blender" ]; then
  echo "Blender $version is already there"
  exit 0
fi

archive=$(mktemp)
trap 'rm -f "$archive"' EXIT
for site in $sites; do
  url="$site/release/Blender${version%.*}/blender-$version-linux-x64.tar.xz"
  echo "Trying $url"
  # A site that sends less than 1 MB a second for 30 seconds is too slow: go to the next one.
  if curl -fsSL --connect-timeout 20 --speed-limit 1000000 --speed-time 30 -o "$archive" "$url" &&
    echo "$sha256  $archive" | sha256sum --check --status; then
    mkdir -p "$folder"
    tar -xJf "$archive" -C "$folder" --strip-components 1
    echo "Blender $version is in $folder"
    exit 0
  fi
  echo "::warning::No good copy of Blender from $site"
done
echo "No site gave Blender $version" >&2
exit 1

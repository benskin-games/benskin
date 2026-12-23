#!/usr/bin/env bash
# Puts the newest history of the bench in the folder $1, or an empty folder before the first night.
# Usage: GH_TOKEN=... GITHUB_REPOSITORY=owner/name bench-history.sh FOLDER
set -euo pipefail

folder=$1
mkdir -p "$folder"

# A pull request from a fork can upload an artifact of any name, from a branch called `main`.
# Only runs that this repository started itself are asked.
for event in schedule workflow_dispatch; do
  gh api "repos/$GITHUB_REPOSITORY/actions/workflows/bench.yml/runs?branch=main&event=$event&status=completed&per_page=30" \
    --jq '.workflow_runs[] | "\(.created_at) \(.id)"'
done | sort -r > "$folder/runs.txt"

while read -r _ run; do
  artifact=$(gh api "repos/$GITHUB_REPOSITORY/actions/runs/$run/artifacts?name=bench-trend" \
    --jq '[.artifacts[] | select(.expired | not)][0].id // empty')
  [ -n "$artifact" ] || continue
  gh api "repos/$GITHUB_REPOSITORY/actions/artifacts/$artifact/zip" > "$folder/history.zip"
  unzip -o -q "$folder/history.zip" history.jsonl -d "$folder"
  echo "History from run $run: $(wc -l < "$folder/history.jsonl") nights"
  break
done < "$folder/runs.txt"
rm -f "$folder/runs.txt" "$folder/history.zip"
[ -f "$folder/history.jsonl" ] || echo "No history yet: this is the first night"

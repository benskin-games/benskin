#!/usr/bin/env bash
# Bakes 67 test textures and crosses the test street with streaming and without.
# Needs a screen and a graphics chip that reads BC7. Prints one RESULT line for each run.
#
#   scripts/texture-proof.sh [runs]
set -euo pipefail

runs="${1:-3}"
proof="target/proof"
cargo build --release -p benskin-bake
cargo build --release -p benskin-streaming --features testkit --example crossing

if [ ! -f "$proof/assets/textures/manifest.toml" ]; then
  rm -rf "$proof"
  mkdir -p "$proof/recipes"
  target/release/benskin-bake sample "$proof/originals" 67
  # Fifty props at 512 px, twelve signs at 1024 px and five models that ask for 2048 px.
  index=0
  for original in "$proof"/originals/sample-*.png; do
    number="$(printf '%02d' "$index")"
    if [ $((index % 13)) -eq 5 ]; then
      mv "$original" "$proof/originals/hero-$number.png"
      echo "texture_px = 2048" > "$proof/recipes/hero-$number.toml"
    elif [ $((index % 5)) -eq 2 ]; then
      mv "$original" "$proof/originals/sign-$number.png"
    else
      mv "$original" "$proof/originals/prop-$number.png"
    fi
    index=$((index + 1))
  done
  target/release/benskin-bake bake "$proof/originals" "$proof/assets/textures" \
    --formats bc7,etc2 --recipes "$proof/recipes"
fi

cross() {
  env ASSETS="$PWD/$proof/assets" AS_IF_HEIGHT=1080 "$@" target/release/examples/crossing 2>/dev/null \
    | grep -E '^(RESULT|RENDER)' | sed "s/^/$* /"
}

for run in $(seq "$runs"); do
  for laps in 1 2; do
    cross MODE=fixed LAPS="$laps"
    cross MODE=stream LAPS="$laps"
  done
done
cross MODE=stream LAPS=2 CAP=512
cross MODE=stream LAPS=1 CHECK=1

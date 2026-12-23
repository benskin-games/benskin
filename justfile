# Run `mise install` once, then `just setup`.

skills := "https://github.com/benskin-games/skills/archive/0fb911ea8f2f83f2774bf04784e665cb2d6888b3.tar.gz"
vpk_version := "1.2.161"
exe := if os() == "windows" { ".exe" } else { "" }

default:
    @just --list

# Install the agent skills
setup:
    npx --yes "{{ skills }}"

# Play on this computer
play:
    cargo run --profile play -p benskin

# Simulate working days without a screen
ride days="500":
    cargo run --release -q -p benskin-sim --bin ride -- {{ days }}

# Ride the street alone for two minutes and report what each frame costs; see docs/how-to/measure-frame-times.md
bench *options:
    BENSKIN_COMMIT="$(git describe --always --dirty --abbrev=40 --exclude '*')" cargo run --release -p benskin --features bench --bin bench -- {{ options }}

# Show what changed between two reports of `just bench`
bench-compare before after:
    node scripts/bench-compare.mjs "{{ before }}" "{{ after }}"

# Everything CI checks
check: guard rings docs lint test

# No build output in git
guard:
    node .agents/skills/benskin-no-generated-files/scripts/check-vcs.mjs

# No crate reaches a ring it may not, and each one names its ring
rings:
    cargo metadata --format-version 1 | node .agents/skills/aa-hexagonal/scripts/rings.mjs

# Plain language, short decisions and the size of AGENTS.md
docs:
    node .agents/skills/aa-context-budget/scripts/context-budget.mjs --strict
    node .agents/skills/aa-madr/scripts/adr-budget.mjs docs/decisions/0*.md
    node .agents/skills/aa-plain-language/scripts/prose-check.mjs --strict README.md AGENTS.md docs/*/*.md

lint:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --all-features -- -D warnings

test:
    node --test "scripts/*.test.mjs"
    cargo test --workspace --all-features

# Turn each 2048 px texture into every size the game streams, compressed. For a phone package: largest=512
textures originals="../benskin-assets/models/clean" out="target/textures" recipes="../benskin-assets/recipes/meshes" largest="2048":
    cargo run --release -q -p benskin-bake -- bake {{ originals }} {{ out }} --recipes {{ recipes }} --largest {{ largest }}

# Copy the 2048 px originals of the streamed textures, after `just meshes` in a checkout of benskin-assets
originals assets="../benskin-assets":
    node scripts/originals.mjs copy {{ assets }} target/originals

# Build the browser version in target/web, with the textures of `just textures` when there are some
web:
    trunk build --release
    node scripts/add-textures.mjs target/textures target/web/assets/textures bc7 etc2

# Report the browser build size and fail over its 25 MB compressed budget
size:
    node scripts/web-size.mjs

# Build an arm64-v8a debug APK: just android [auto|vulkan|gl]
android backend="auto":
    ./scripts/android.sh debug {{ backend }}

# Build an optimised debug-signed test APK with frame logging: just android-test [auto|vulkan|gl]
android-test backend="auto":
    ./scripts/android.sh test {{ backend }}

# Build an unsigned release APK to check its size
android-release:
    ./scripts/android.sh release auto

# Build the desktop installer in target/releases, for this system
package version:
    cargo build --release -p benskin --features self-update
    mkdir -p target/package
    cp "target/release/benskin{{ exe }}" target/package/
    cp -r crates/game/assets target/package/
    node scripts/add-textures.mjs target/textures target/package/assets/textures bc7
    vpk pack --packId BenskinGames.Benskin --packVersion "{{ version }}" --packTitle Benskin --packAuthors "Benskin Games" --mainExe "benskin{{ exe }}" --packDir target/package --outputDir target/releases

# Install the Velopack packager; needs the .NET SDK
setup-vpk:
    dotnet tool install --global vpk --version {{ vpk_version }}

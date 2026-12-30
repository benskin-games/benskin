# Run `mise install` once, then `just setup`.

skills := "https://github.com/benskin-games/skills/archive/f7628c60bb46b7fc2e5a5d2c2513499db28bd5f1.tar.gz"
vpk_version := "1.2.161"
exe := if os() == "windows" { ".exe" } else { "" }

default:
    @just --list

# Install the agent skills
setup:
    npx --yes "{{ skills }}"

# Bring the font of the interface, which is not in git
font:
    node scripts/font.mjs

# Bring the large textures of people, animals and vehicles, once: they are not in git
large-textures:
    node scripts/large-textures.mjs

# Bake the large textures for `just package`, with those of `just originals`
desktop-textures out="target/textures":
    node scripts/large-textures.mjs target/originals {{ out }}

# Play on this computer, as a player does
play: font large-textures
    cargo run --profile play -p benskin

# Start the game at one thing to try: just demo police corrupt --hour 20 --branch 304. Alone, it lists everything
demo *words:
    node scripts/demo.mjs {{ words }}

# Take the same pictures on every level of a computer, and compare two versions; see docs/how-to/improve-the-picture.md
look *options:
    node scripts/look.mjs {{ options }}

# Simulate working days without a screen
ride days="500":
    cargo run --release -q -p benskin-sim --bin ride -- {{ days }}

# Ride the street alone for two minutes and report what each frame costs; see docs/how-to/measure-frame-times.md
bench *options:
    BENSKIN_COMMIT="$(git describe --always --dirty --abbrev=40 --exclude '*')" cargo run --release -p benskin --features bench --bin bench -- {{ options }}

# Photograph every model on the same stage, by day and at night, into target/showroom: --only Bike,Shop --tier low
showroom *options:
    cargo run --profile play -p benskin --features bench --bin showroom -- {{ options }}

# Ride through a gate without a picture, and print how long the frames take: just gates first-road mountain-town
gates *maps:
    BEVY_ASSET_ROOT="$PWD/crates/game" cargo run --profile play -p benskin --features bench --bin gates -- {{ maps }}

# Show what changed between two reports of `just bench`
bench-compare before after:
    node scripts/bench-compare.mjs "{{ before }}" "{{ after }}"

# Follow the memory of a game that runs, against the limit of its quality: --program demo, --phone; see docs/how-to/track-memory.md
memory *options:
    node scripts/memory.mjs {{ options }}

# Ride as the nightly report does, alone and in traffic, on a computer without a graphics chip, and fail over a budget
bench-gate:
    just bench --tier low --platform phone --size 320x180 --seconds 60 --out target/bench/nightly/ride.json
    just bench --tier low --platform computer --size 320x180 --seconds 60 --out target/bench/nightly/ride-computer.json
    just bench --tier low --platform phone --riders 8 --crossings 40 --size 320x180 --seconds 40 --out target/bench/nightly/busy.json
    just bench --tier low --platform computer --riders 8 --crossings 40 --size 320x180 --seconds 40 --out target/bench/nightly/busy-computer.json
    just bench --no-picture --seconds 20 --out target/bench/nightly/physics-1.json
    just bench --no-picture --seconds 20 --out target/bench/nightly/physics-2.json
    just bench --no-picture --seconds 20 --out target/bench/nightly/physics-3.json
    node scripts/bench-gate.mjs target/bench/nightly/ride.json target/bench/nightly/ride-computer.json target/bench/nightly/busy.json target/bench/nightly/busy-computer.json target/bench/nightly/physics-1.json target/bench/nightly/physics-2.json target/bench/nightly/physics-3.json

# Everything CI checks
check: quick rust

# The checks that take seconds, which CI runs on every change
quick: guard lengths parts docs test-scripts

# The checks that build the game, which CI runs when scripts/changed.mjs finds a file that they read
rust: rings lint test-rust

# No build output in git
guard:
    node .agents/skills/benskin-no-generated-files/scripts/check-vcs.mjs

# No crate reaches a ring it may not, and each one names its ring
rings:
    cargo metadata --format-version 1 | node .agents/skills/aa-hexagonal/scripts/rings.mjs

# No file of code over 400 lines, but for the old ones that scripts/long-files.txt names
lengths:
    git ls-files --cached --others --exclude-standard | node scripts/file-length.mjs

# What moves in the game never uses what draws, and only the root picks the adapters
parts:
    node scripts/parts.mjs

# Plain language, short decisions and the size of AGENTS.md
docs:
    node .agents/skills/aa-context-budget/scripts/context-budget.mjs --strict
    node .agents/skills/aa-madr/scripts/adr-budget.mjs docs/decisions/0*.md
    node .agents/skills/aa-plain-language/scripts/prose-check.mjs --strict README.md AGENTS.md docs/*/*.md

lint:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --all-features -- -D warnings

test: test-scripts test-rust

test-scripts:
    node --test "scripts/*.test.mjs"

test-rust:
    cargo test --workspace --all-features

# One part of the Rust tests, as CI shares them between computers: just test-part 1 4
test-part part of:
    node scripts/test-part.mjs {{ part }} {{ of }}

# Turn each 2048 px texture into every size the game streams, compressed. For a phone package: largest=512
textures originals="../benskin-assets/models/clean" out="target/textures" recipes="../benskin-assets/recipes/meshes" largest="2048":
    cargo run --release -q -p benskin-bake -- bake {{ originals }} {{ out }} --recipes {{ recipes }} --largest {{ largest }}

# Copy the 2048 px originals of the streamed textures, after `just meshes` in a checkout of benskin-assets
originals assets="../benskin-assets":
    node scripts/originals.mjs copy {{ assets }} target/originals

# Build the browser version, which nobody publishes any more, in target/web, with the textures of `just textures` when there are some
web: font
    trunk build --release
    rm -f target/web/assets/ground/*-1024.png
    rm -f target/web/assets/walls/*-1024.png
    node scripts/add-textures.mjs target/textures target/web/assets/textures bc7 etc2

# Build an arm64-v8a debug APK: just android [auto|vulkan|gl]
android backend="auto": font
    ./scripts/android.sh debug {{ backend }}

# Build an optimised debug-signed test APK with frame logging: just android-test [auto|vulkan|gl]
android-test backend="auto": font
    ./scripts/android.sh test {{ backend }}

# Build an unsigned release APK to check its size
android-release: font
    ./scripts/android.sh release auto

# Build the desktop installer for this system
package version out="target/releases": font
    cargo build --release -p benskin --features self-update
    mkdir -p target/package
    cp "target/release/benskin{{ exe }}" target/package/
    cp -r crates/game/assets target/package/
    node scripts/add-textures.mjs target/textures target/package/assets/textures bc7
    vpk pack --packId BenskinGames.Benskin --packVersion "{{ version }}" --packTitle Benskin --packAuthors "Benskin Games" --mainExe "benskin{{ exe }}" --packDir target/package --outputDir "{{ out }}"
    node scripts/package-size.mjs computer "{{ out }}"

# Install one version, publish the next one on this computer, and check that the second start runs it
update-test:
    rm -rf target/update-test
    BENSKIN_DAILY=1 BENSKIN_RELEASES="http://127.0.0.1:47615/benskin-games/benskin" just package 0.1.1 target/update-test/0.1.1
    BENSKIN_DAILY=1 BENSKIN_RELEASES="http://127.0.0.1:47615/benskin-games/benskin" just package 0.1.2 target/update-test/0.1.2
    node scripts/update-test.mjs target/update-test 0.1.1 0.1.2

# Install the Velopack packager; needs the .NET SDK
setup-vpk:
    dotnet tool install --global vpk --version {{ vpk_version }}

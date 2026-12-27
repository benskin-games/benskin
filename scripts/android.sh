#!/bin/sh
# Builds the arm64-v8a Android APK with cargo-ndk and the hand-written Gradle project.

set -eu

mode="${1:-debug}"
backend="${2:-auto}"

case "$mode" in
    debug)
        gradle_task="assembleDebug"
        cargo_profile=""
        apk="android/app/build/outputs/apk/debug/app-debug.apk"
        ;;
    test)
        gradle_task="assembleDebug"
        cargo_profile="--release"
        apk="android/app/build/outputs/apk/debug/app-debug.apk"
        ;;
    release)
        gradle_task="assembleRelease"
        cargo_profile="--release"
        apk="android/app/build/outputs/apk/release/app-release-unsigned.apk"
        ;;
    *)
        echo "usage: $0 <debug|test|release> <auto|vulkan|gl>" >&2
        exit 2
        ;;
esac

case "$backend" in
    auto | vulkan | gl) ;;
    *)
        echo "usage: $0 <debug|test|release> <auto|vulkan|gl>" >&2
        exit 2
        ;;
esac

if [ "$mode" = "release" ] && [ "$backend" != "auto" ]; then
    echo "release builds do not force a backend" >&2
    exit 2
fi

: "${ANDROID_HOME:?ANDROID_HOME is not set; run through mise}"
: "${ANDROID_NDK_VERSION:?ANDROID_NDK_VERSION is not set; run through mise}"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$ANDROID_HOME/ndk/$ANDROID_NDK_VERSION}"

jni_dir="android/app/src/main/jniLibs"
rm -rf "$jni_dir"

features=""
if [ "$mode" = "test" ]; then
    features="--features android-test"
fi
if [ "$mode" != "release" ]; then
    case "$backend" in
        vulkan) features="$features --features android-vulkan" ;;
        gl) features="$features --features android-gl" ;;
    esac
fi

# Only Android needs a cdylib. In Cargo.toml, a second artifact named "benskin" stops Trunk.
# The linker writes the table of addresses in the short form, which Android reads since API 28.
# shellcheck disable=SC2086
cargo ndk -t arm64-v8a -P 29 -o "$jni_dir" rustc --lib --crate-type cdylib -p benskin $features $cargo_profile -- \
    -C link-arg=-Wl,--pack-dyn-relocs=android+relr,--use-android-relr-tags

# The files of the game, with shapes that pack smaller.
node scripts/pack-models.mjs crates/game/assets target/android/assets

# A phone reads etc2. `just textures ... target/phone-textures ... 512` bakes the files.
node scripts/add-textures.mjs target/phone-textures target/android/assets/textures etc2

(cd android && gradle --console=plain clean "$gradle_task")

mkdir -p target/android
output="target/android/benskin-$mode-$backend.apk"
cp "$apk" "$output"
node scripts/package-size.mjs phone "$output"
echo "APK: $output"

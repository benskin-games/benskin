# Build and test for Android

Build a debug APK for a 64-bit ARM phone, test Vulkan and OpenGL, and send the logs.

## Build

1. Run `mise install` once.
2. Run `just android vulkan` or `just android gl` for a debug APK. `just android` uses the
   automatic backend: Vulkan, or OpenGL on a phone whose Vulkan driver crashes the game.
   `crates/game/src/graphics.rs` lists those drivers.
3. Run `just android-test vulkan` or `just android-test gl` for an optimised, debug-signed test
   APK with frame logging.
4. Find the APK in `target/android/`: `benskin-debug-<backend>.apk` or
   `benskin-test-<backend>.apk`.

The package is `games.benskin.placeholder`. The application ID and the app name are
placeholders until the name is cleared (#10).

## Install and test

1. Copy the APK from the VPS with `scp`.
2. Install it with `adb install -r benskin-test-vulkan.apk`.
3. Clear the log with `adb logcat -c`.
4. Start the game and ride for two minutes.
5. Send the game to the background and bring it back.
6. Save the log with `adb logcat -d > benskin-vulkan.log`.
7. Repeat steps 2 to 6 with the OpenGL APK.

In debug and test builds, the game logs the backend and GPU at startup. Every 10 seconds it
logs the frame time median, p99 and the share over 16.7 ms. The bottom of the screen
shows the frame rate, the slowest frame, the time of the game's own work, the quality and the
backend. A second line shows how long the processor prepares the drawing, how long the graphics chip draws,
and how many pixels the street has. It ends with how fast the processor runs. The longest of the game, the drawing and the chip sets the frame rate.
`just demo` shows both lines too. Release builds do not force a backend, log frame times or show them.

## Check the APK

Run `aapt2 dump badging target/android/benskin-test-vulkan.apk` to read the minimum API,
target API and native architecture. Run `unzip -l target/android/benskin-test-vulkan.apk` to
list the shared libraries.

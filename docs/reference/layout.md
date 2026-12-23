# Layout

| Path | Holds | Depends on |
|---|---|---|
| `crates/sim` | Rules of encounters, potholes, puddles, goats, client comfort, money, simulated days | No engine |
| `crates/game` | App, bike, clients, street with bumps, potholes, puddles and goats, camera, input, frame log | Bevy, Avian, `crates/sim` |
| `crates/android` | Android entry point and shared library | Bevy, `crates/game` |
| `crates/updater` | Desktop updates | Velopack |
| `android/` | Hand-written Gradle project for the Android APK | Android SDK, NDK, Gradle |
| `scripts/` | Build helpers for the browser size and Android APK | Node, cargo-ndk, Gradle |
| `data/tariffs.toml` | Every price and duration | Nothing |
| `web/index.html`, `Trunk.toml` | The page that hosts the browser version, and how it is built | Trunk |
| `docs/decisions` | Architecture decisions | Nothing |

## Features of `crates/game`

| Feature | Default | Effect |
|---|---|---|
| `self-update` | Off | Adds `crates/updater`. Only GitHub desktop builds turn it on |
| `android-vulkan` | Off | Debug Android builds only: force Vulkan |
| `android-gl` | Off | Debug Android builds only: force OpenGL |
| `android-test` | Off | Optimised debug-signed Android test builds: frame logging on |

## Environment variables at build time

| Variable | Effect |
|---|---|
| `BENSKIN_DAILY` | The build follows pre-releases |

## Controls

| Key | Action |
|---|---|
| Up arrow or W | Accelerate |
| Down arrow or S | Brake, then reverse |
| Left and right arrows, or A and D | Steer |
| Left thumb, dragged sideways | Steer |
| Right thumb, held | Accelerate |

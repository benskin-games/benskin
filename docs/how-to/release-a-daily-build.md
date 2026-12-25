# Release a daily build

The `daily` workflow publishes a pre-release at 17:00 Douala time on working days, when `main` has
new commits. <https://benskin-games.github.io/benskin/> then offers its files by itself.
To release or test one by hand, you need write access to the repository.

1. Open the `daily` workflow under Actions and choose "Run workflow".
2. Leave "Publish a pre-release" off to test the builds, or turn it on to publish.
3. Open the release and check that it holds a Windows installer and a Linux AppImage.
   The AppImage starts on Ubuntu 24.04 and newer, and on other systems with glibc 2.39 or newer.
4. Start a game that Velopack installed earlier, close it, and start it again. It runs the new version.

The `update-test` workflow does step 4 by itself, on Windows and Linux, every Monday and on each pull
request that touches updates. A draft waits until it is ready for review. The workflow uses a stand-in
for GitHub, so it publishes nothing.

## Test an update yourself

You need Windows or Linux, without a Benskin that updates itself.

1. Run `just setup-vpk` once.
2. Run `just update-test`. It builds two versions and installs the first one.
3. Leave the game windows alone. The game opens twice, and closes by itself.
4. Read the last line. `PASS` means that the first game went on while its update arrived, and that the
   second start ran the new version.

## Change the download page

The page is `site/index.html`. The `page` workflow publishes the folder `site` when a change of it
reaches `main`. To publish it again without a change, run that workflow by hand on `main`.

## Turn on the page

An owner of the repository does this once.

1. Open Settings, then Pages.
2. Under "Build and deployment", set "Source" to "GitHub Actions".

## Build an installer yourself

To build an installer on your own computer, run `just setup-vpk` once, then `just package 0.1.0`.

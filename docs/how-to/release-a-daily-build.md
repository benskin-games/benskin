# Release a daily build

The `daily` workflow publishes a pre-release at 17:00 Douala time on working days, when `main` has
new commits. The same scheduled run puts the browser version on <https://benskin-games.github.io/benskin/>.
To release or test one by hand, you need write access to the repository.

1. Open the `daily` workflow under Actions and choose "Run workflow".
2. Leave "Publish a pre-release" off to test the builds, or turn it on to publish.
3. Open the release and check that it holds a Windows installer, a Linux AppImage and `benskin-web.zip`.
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

## Publish only the browser page

1. Open the `daily` workflow under Actions and choose "Run workflow" on `main`.
2. Leave "Publish a pre-release" off and turn on "Publish the browser version on the page".
3. Open the page and check that it shows the new version, date and commit.

If the browser build fails, the page keeps the last version that worked. A failed desktop build
does not stop the page.

## Turn on the page

An owner of the repository does this once.

1. Open Settings, then Pages.
2. Under "Build and deployment", set "Source" to "GitHub Actions".

## Build an installer yourself

To build an installer on your own computer, run `just setup-vpk` once, then `just package 0.1.0`.

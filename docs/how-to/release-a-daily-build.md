# Release a daily build

The `daily` workflow publishes a pre-release at 17:00 Douala time on working days, when `main` has
new commits. To release or test one by hand, you need write access to the repository.

1. Open the `daily` workflow under Actions and choose "Run workflow".
2. Leave "Publish" off to test the builds, or turn it on to publish.
3. Open the release and check that it holds a Windows installer, a Linux AppImage and `benskin-web.zip`.
4. Start a game that Velopack installed earlier, close it, and start it again. It runs the new version.

To build an installer on your own computer, run `just setup-vpk` once, then `just package 0.1.0`.

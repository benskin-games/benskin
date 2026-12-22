---
status: proposed
date: 2026-12-22
decision-makers: Stephane Segning
---

# Use Velopack for desktop updates

**Decision:** Desktop builds downloaded from GitHub update themselves with Velopack. The game
downloads an update in the background and installs it the next time it starts.

## Considered Options

| Option | Good | Bad |
|---|---|---|
| **Velopack** | One tool for Windows, Linux and macOS; reads GitHub releases; has a Rust library | Its packager needs .NET on the build machine |
| Our own updater | Full control | Security work we should not take on |
| No updates outside stores | Nothing to build | Testers stay on old daily builds |

Chosen because daily builds only help when testers run the latest one.

## Consequences

* Good: an update never interrupts a ride.
* Good: store builds leave the `self-update` feature out, because each store updates its own games.
* Bad: Windows warns about the installer until the team signs it.
* An update reaches a player at the second start after its release, unless the game stayed open.

## Confirmation

Install a daily build, publish the next one, start the game twice, and read its version.

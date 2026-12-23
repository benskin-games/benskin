---
status: accepted
date: 2026-12-23
decision-makers: Stephane Segning
---

# Stream textures as one file for each size

**Decision:** A build tool writes one KTX2 file for each size of a texture, with our own BC7
and ETC2 encoders. The game sends a bigger size to the graphics chip in pieces, and draws
with it only once it is whole. The rules reach files and the chip through two ports, `Files`
and `Chip`. See [the reference](../reference/texture-streaming.md) and #61.

## Considered Options

| Option | Good | Bad |
|---|---|---|
| **One file a size, our encoders, sent in pieces** | No new crate; the same bytes on every computer; a frame never sends more than its share | Softer edges than a full encoder; no transparency on phones |
| Bevy's saver with `ctt` | Full encoders | About 50 new crates, with C++ and prebuilt libraries |
| Basis Universal | One file for every chip | C++ in the game; converts each texture on the device |
| Replace a Bevy image in place | Less code | Bevy removes the texture while the new one waits, so the object has none; a whole texture goes in one frame |

Chosen because the maintainer agreed to no new dependency. In the spike, a texture sent
whole cost 5 to 7 ms in one frame, against under 1 ms in pieces.

## Consequences

* Good: the rules need no graphics chip to test, and a new adapter runs the same tests.
* Good: the browser first loads only the 64 px files.
* Bad: we own two encoders. A model with transparency on a phone needs a third: #92.
* The phone package stops at 512 px, so that it is no larger than without streaming.
* A change to `Files`, `Chip` or the file layout needs a new decision.

## Confirmation

`cargo test -p benskin-streaming --all-features` runs the conformance tests of both ports.
`scripts/texture-proof.sh` looks at every frame for an object without a texture.

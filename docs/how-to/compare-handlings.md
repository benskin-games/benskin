# Compare the handlings of the bike

The game holds today's handling and five changes of it. A person rides them all, then keeps one.

1. Start the game with `just play`, or open the public page on a phone.
2. To ride with the next handling, press T, or put a third finger on the screen. Six marks show
   for a moment, and the full one is in use.
3. Ride each handling over the speed bumps, through a full turn and to a hard stop. Do it with
   the keyboard and with the thumbs.
4. Write in [#20](https://github.com/benskin-games/benskin/issues/20) which one you keep, and what
   still feels wrong.

| Mark | Handling | What changes |
|---|---|---|
| 1 | Today | Nothing |
| 2 | Soft hands | The handlebar takes 0.2 s to reach a full turn, so a key no longer jerks the bike |
| 3 | Strong brakes | The bike stops sooner, and the handlebar is a little softer |
| 4 | Heavy | Slower to start, to turn and to stop. Shorter jumps |
| 5 | Nimble | Faster to start, to turn and to stop |
| 6 | Planted | Much shorter jumps, stronger brakes, a softer handlebar |

The numbers are in `Handling::TO_COMPARE`, in `crates/sim/src/riding.rs`. The top speed is the same
for all, and the other riders always ride as today.

Once a person keeps one, make it `Handling::TODAY`, and delete the others, `tuning.rs` and this
page.

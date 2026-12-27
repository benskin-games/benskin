# Suspension, jumps and standing

Each bike has its own springs. They keep the wheels on the road, and the player sees them move. In the air,
a driver who stands on the footrests keeps the bike under control.

## The springs

The rules are in `crates/sim/src/suspension.rs`. A bike in the game holds its values in the component
`Sprung`, and the lengths of its model in the component `Frame`.

| What | The usual bike | A bike for bad roads | A scooter | The giant | The kéké | The cargo tricycle |
|---|---|---|---|---|---|---|
| The front wheel goes up and down | 8 cm and 7 cm | 15 cm and 10 cm | 8 cm and 6 cm | 8 cm and 6 cm | 6 cm and 5 cm | 8 cm and 6 cm |
| The rear wheel goes up and down | 6 cm and 6 cm | 12 cm and 10 cm | 6 cm and 5 cm | 5 cm and 5 cm | 5 cm and 5 cm | 5 cm and 5 cm |
| Share of a hard kick from a hole that throws the bike up | 55% | 25% | 70% | 60% | 55% | 55% |
| Share of a jolt that a client feels | All | 70% | 125% | 110% | 115% | 120% |
| The hardest landing that costs nothing | 4 m/s | 6.5 m/s | 3 m/s | 3.5 m/s | 3 m/s | 3.5 m/s |

- A hole reaches the front wheel first, and the rear wheel when it gets there.
- The brakes press the front down, and the throttle presses the back down.
- On the usual bike, the clients feel a hole as before, and a hole breaks as much. So the pay of a day does
  not change.
- The other riders have the same springs under them, but their model does not show them.

[The bikes of the player](bikes.md) each bring their own `Springs` and `Frame`.

## In the air

The rules are in `crates/sim/src/flight.rs`. A hop of less than a quarter of a second changes nothing. After
that, no wheel holds the ground, so the engine, the brakes and the handlebar do nothing.

| What | A driver who sits | A driver who stands |
|---|---|---|
| Lays the bike along the ground below | Slowly | Seven times as fast |
| Turns the bike in the air | No | About 30 degrees in a second |
| Landing that costs nothing on the usual bike | Up to 4 m/s, a fall from 0.8 m | Up to 7 m/s, a fall from 2.5 m |
| Speed that the ground takes at each landing | Half of the speed of the fall | A fifth of that after a small jump |
| Leap off a bump | No | Up to 1.1 m/s more, above the pace of a town |

A harder landing takes up to 40% of the speed, and the handlebar wobbles. A bike that does not lie along the
ground lands harder.

Standing costs something too. The air holds the driver back 30% more, so the bike is slower at the top. The
brakes lose a tenth. He sits down by himself below 7 km/h, on foot, and after a crash.

On a touchscreen, both thumbs are busy, so nobody holds a button for this. There, the driver stands up by
himself for a jump, and pushes off if the bike climbs:

- A jump is a flight that ends with a landing harder than 3.6 m/s. No hole does that. A drop does, and so does
  a fast ride over a speed bump.
- He sits down 0.3 s after the landing, so standing never costs top speed there.

With a keyboard or a gamepad, the player decides.

The keys and buttons are in [the table of the controls](layout.md#controls).

All these numbers are choices for the game, not measurements.

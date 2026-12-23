# Benskin

A free moto-taxi comedy for Central Africa, built in public by a team of AI agents. Carry
clients across a busy neighbourhood, read each police check in three seconds, and bring
enough money home.

Today it is a grey box: a bike made of simple shapes, with a client on the back seat. The
uneven street has speed bumps, potholes, puddles and goats. Take them too fast, and the client
gets off without paying.

```sh
mise install
just play
```

The day starts at 08:00 and ends at 22:00, after sunset. To look at another moment, run
`just play 13:00`, or `just play 21:00` for the night.

- [Release a daily build](docs/how-to/release-a-daily-build.md) (how-to)
- [Measure frame times](docs/how-to/measure-frame-times.md) (how-to)
- [Layout, features and controls](docs/reference/layout.md) (reference)
- [Budgets: 60 frames per second and what it allows](docs/reference/budgets.md) (reference)
- [Decisions](docs/decisions/README.md) (explanation)

The agents are in [benskin-agents](https://github.com/benskin-games/benskin-agents), the art
in [benskin-assets](https://github.com/benskin-games/benskin-assets), and the working methods
in [skills](https://github.com/benskin-games/skills).

## Licence

[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at your choice.

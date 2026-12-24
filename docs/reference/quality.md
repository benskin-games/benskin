# Quality

Benskin runs at one of three quality tiers:

| Tier | Anti-aliasing | Shadows | Shadow map | Cascades | Street lamps lit at once | Drops in each block of rain | Splashes and puffs of dust at once |
|---|---|---|---|---|---|---|---|
| `low` | off | off | 1024 | 1 | 2 | 50 | 96 |
| `medium` | 2 samples | under a strong sun, and in the evening | 2048 | 2 | 4 | 80 | 160 |
| `high` | 4 samples | under a strong sun, and in the evening | 4096 | 4 | 6 | 120 | 256 |

Some graphics chips do not offer 2 samples: `medium` then turns
anti-aliasing off.

Shadows reach 25 metres on every tier. The evening casts them from 16:00 until the sun sets at 18:30.
The moon and the lamps cast none. The browser draws one cascade at most.

Every tier shows the wet street, the rings on the puddles and the dust. The rules of the weather are
the same on all of them.

On `low`, the animals and the handcart that cross the street are plain shapes beyond 40 metres.
The other tiers always draw their models.

Each building, tree and pole has three looks: its whole model, its main parts, and its largest parts.
The tier says from how far each one shows:

| Tier | Whole building | Main parts of a building | Whole goods, tree or pole | Main parts of them |
|---|---|---|---|---|
| `low` | up to 20 m | up to 90 m | up to 5 m | up to 35 m |
| `medium` | up to 60 m | up to 180 m | up to 40 m | up to 110 m |
| `high` | up to 140 m | up to 440 m | up to 80 m | up to 250 m |

On `low`, the parts of the map more than 270 m away show no buildings.

`low` is the tier that must hold 60 frames per second on the reference phone. No phone has
measured it yet.

## Pick a tier

At the first start the game runs on `low` in the browser and on `medium` elsewhere,
until the player picks one. There is no on-screen picker yet: keys are the only way to
pick, so a phone player without a keyboard stays on the first-start tier.

| Key | Action |
|---|---|
| 1 | Pick `low` |
| 2 | Pick `medium` |
| 3 | Pick `high` |
| F1 | Go to the next tier |

The choice is kept between starts: in `quality.txt` in the user's config folder
(`%APPDATA%\Benskin` on Windows, `$XDG_CONFIG_HOME/benskin` or `~/.config/benskin`
elsewhere). In the browser it lasts for the session, because the browser build has no store
yet.

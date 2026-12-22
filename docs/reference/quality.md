# Quality

Benskin runs at one of three quality tiers:

| Tier | Anti-aliasing | Shadows | Shadow map | Cascades |
|---|---|---|---|---|
| `low` | off | off | 1024 | 1 |
| `medium` | 2 samples | on | 2048 | 2 |
| `high` | 4 samples | on | 4096 | 4 |

`low` is the tier that must hold 60 frames per second on the reference phone. No phone has
measured it yet.

## Pick a tier

At the first start the game runs on `medium` until the player picks one.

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

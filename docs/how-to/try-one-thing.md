# Try one thing in the game

`just play` starts the normal game. To see one thing at once, use `just demo`:

```
just demo <module> <unit> <options>
```

| Command | What you see |
|---|---|
| `just demo` | The list of all modules, units and options |
| `just demo police` | The units of one module |
| `just demo police corrupt` | A corrupt officer, 60 m ahead |
| `just demo crash wall --speed 60` | The bike rides into a wall by itself, at 60 km/h |
| `just demo weather rain --hour 20 --at market` | Rain in the evening at the market |
| `just demo weather flood` | The brook right after a torrential rain: too deep to ride through |
| `just demo place start --map mountain-town` | The start of another map |
| `just demo place market --nights 14` | The market after 14 nights have [changed the town](../reference/map.md#how-a-town-changes) |
| `just demo place start --at 0,160,0,20` | Any spot: `x` and `z`, then those of a spot to look at |

The street is empty, except for what you try. Add `--busy` for the people and vehicles of a normal game.

A demo uses your settings, but does not change them. It never touches your saved money.

## Try a branch

Add `--branch` with the name of a branch, or the number of a pull request:

```
just demo crash wall --branch 304
```

Your own files stay as they are. The branch goes into `target/demo-branch`, a second copy of the repository
with its own build folder. All branches take turns there. The first build takes the finished dependencies of
your last `just play` or `just demo`. Later builds only build what changed.

A branch from before `just demo` does not have it: merge `main` into it first.

## Take a picture

`--picture out.png` takes a picture after 5 seconds and stops the game. `--after 10` waits longer.

## Add a unit

1. Open the file of the module in `crates/game/src/demo`.
2. Add a line to its list: the name, a few words, and what it changes.
3. Run `just demo <module>` to see it in the list.

For a new module, add a file and a line to `MODULES` in `crates/game/src/demo.rs`.

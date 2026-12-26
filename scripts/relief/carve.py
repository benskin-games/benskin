"""Makes the ground of a map from its water: `python3 carve.py mountain-town`. It needs numpy.

It reads `data/relief/<map>.toml` and writes `data/relief/<map>.bin`. Each valley climbs from its water,
and a ridge stands where two valleys meet. `docs/how-to/shape-the-land.md` says how to use it.
"""

import pathlib
import struct
import sys
import tomllib

import numpy as np

DATA = pathlib.Path(__file__).resolve().parents[2] / "data" / "relief"
# Side of a square of the land, in metres. `crates/sim/src/relief/land.rs` has it too.
STEP = 20
# Water further away than this does not shape the ground, in metres.
REACH = 1000
# From the flat ground beside the water, a flank gets steeper over the first number of metres, then climbs
# by the second one for each metre, up to about the third one, where the broad back of a hill starts.
FLANK = (50, 0.092, 26)
# No ground climbs by more for each metre.
STEEPEST = 0.1
# Around a level place, the ground goes back to its own height over so many metres.
LEVELS_OVER = 80


def noise(x, z, length, seed):
    """Smooth noise from -1 to 1, with a swell about every `length` metres."""
    grid = np.random.RandomState(seed).uniform(-1, 1, (64, 64))
    u, v = x / length + 20, z / length + 20
    i, j = np.floor(u).astype(int), np.floor(v).astype(int)
    f, g = (it * it * it * (it * (it * 6 - 15) + 10) for it in (u - i, v - j))
    at = lambda right, down: grid[(i + right) % 64, (j + down) % 64]
    above = at(0, 0) * (1 - f) + at(1, 0) * f
    return above * (1 - g) + (at(0, 1) * (1 - f) + at(1, 1) * f) * g


def pieces(waters):
    """Each water in short pieces: both ends with their heights, and half the flat ground beside it."""
    all_pieces = []
    for water in waters:
        points = np.array(water["points"], float)
        ways = np.hypot(*np.diff(points, axis=0).T)
        along = np.r_[0, np.cumsum(ways)]
        count = max(2, round(along[-1] / 14) + 1)
        places = np.linspace(0, along[-1], count)
        x, z = (np.interp(places, along, points[:, axis]) for axis in (0, 1))
        high = np.interp(places / along[-1], np.linspace(0, 1, len(water["heights"])), water["heights"])
        ends = np.c_[x, z, high]
        flat = np.full(count - 1, float(water["flat"]))
        all_pieces.append(np.c_[ends[:-1], ends[1:], flat])
    return np.concatenate(all_pieces)


def climb(away):
    """How high a flank is this far from the flat ground beside its water."""
    eases, slope, top = FLANK
    near = np.minimum(away, eases)
    high = slope * near * near / (2 * eases) + slope * np.maximum(away - eases, 0)
    over = np.maximum(high - 0.45 * top, 0) / (0.55 * top)
    return np.where(high < 0.45 * top, high, top * (0.45 + 0.55 * over / (1 + 0.6 * over)))


def carved(parts, x, z):
    """The height of each place. All water around it pulls it to its own height, the nearest by far most."""
    high = np.empty(x.size)
    places = np.c_[x.ravel(), z.ravel()]
    from_x, from_z, start, to_x, to_z, end, flat = parts.T
    ahead_x, ahead_z = to_x - from_x, to_z - from_z
    lengths = np.hypot(ahead_x, ahead_z)
    steeper = 1 + 0.25 * noise(places[:, 0], places[:, 1], 330.0, 1)
    higher = 1 + 0.35 * noise(places[:, 0], places[:, 1], 1000.0, 2)
    uneven = 1.2 * noise(places[:, 0], places[:, 1], 140.0, 3)
    for first in range(0, len(places), 500):
        some = slice(first, first + 500)
        here_x, here_z = places[some, :1], places[some, 1:]
        share = ((here_x - from_x) * ahead_x + (here_z - from_z) * ahead_z) / lengths**2
        share = np.clip(share, 0, 1)
        away = np.hypot(here_x - from_x - share * ahead_x, here_z - from_z - share * ahead_z)
        away = np.hypot(np.maximum(away - flat, 0), 10)
        pull = np.clip(1 - away / REACH, 1e-6, 1) ** 2 * lengths / away**4
        water = (pull * (start + (end - start) * share)).sum(1) / pull.sum(1)
        nearest = np.maximum((1.33 / (pull / away).sum(1)) ** 0.25 - 9, 0)
        flank = climb(nearest * steeper[some]) * higher[some]
        high[some] = water + flank + uneven[some] * np.clip(nearest / 80, 0, 1)
    return high.reshape(x.shape)


def level(high, places, x, z):
    """Level ground at each of these places."""
    for place in places:
        away = np.hypot(x - place["at"][0], z - place["at"][1]) - place["radius"]
        around = np.clip(away / LEVELS_OVER, 0, 1)
        around = around * around * (3 - 2 * around)
        middle = place.get("height", high[away <= STEP].mean())
        high = middle + (high - middle) * around
    return high


def gentle(high):
    """Cuts off what is too steep. The low ground stays, so that all water still runs down."""
    steps = [(1, 0), (0, 1), (1, 1), (1, -1), (2, 1), (1, 2), (2, -1), (1, -2)]
    while True:
        before = high.copy()
        for right, down in steps + [(-right, -down) for right, down in steps]:
            moved = np.full_like(high, np.inf)
            rows, columns = high.shape
            to = np.s_[max(down, 0) : rows + min(down, 0), max(right, 0) : columns + min(right, 0)]
            of = np.s_[max(-down, 0) : rows + min(-down, 0), max(-right, 0) : columns + min(-right, 0)]
            moved[to] = high[of] + STEEPEST * STEP * np.hypot(right, down)
            high = np.minimum(high, moved)
        if np.abs(high - before).max() < 1e-3:
            return high


def carve(name):
    plan = tomllib.loads((DATA / f"{name}.toml").read_text())
    (low_x, low_z), (high_x, high_z) = plan["low"], plan["high"]
    x, z = np.meshgrid(np.arange(low_x, high_x + 1, STEP), np.arange(low_z, high_z + 1, STEP))
    high = carved(pieces(plan["brooks"] + plan["valleys"]), x, z)
    high = gentle(level(gentle(high), plan["level"], x, z))
    centimetres = np.round((high - plan["zero"]) * 100)
    if centimetres.min() < -32_768 or centimetres.max() > 32_767:
        raise SystemExit("the land is too high or too low for its file")
    rows, columns = high.shape
    header = struct.pack("<4h", low_x, low_z, columns, rows)
    (DATA / f"{name}.bin").write_bytes(header + centimetres.astype("<i2").tobytes())
    return x, z, high - plan["zero"], plan


if __name__ == "__main__":
    _, _, land, _ = carve(sys.argv[1])
    print(f"{land.shape[1]} by {land.shape[0]} corners, from {land.min():.1f} to {land.max():.1f} m")

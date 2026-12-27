"""Writes the streets of a drawn town for the game: TOWN=large_town python3 export.py > large-town.toml"""

import heapq, math, random, sys, tomllib
import plan as P

rnd = random.Random(5)
R = [(c, [tuple(round(v, 1) for v in q) for q in p], n) for c, p, n in P.roads]
# every place where another road starts or ends stays a corner of this road, exactly
keep = [set() for _ in R]


def proj(p, a, b):
    dx, dz = b[0] - a[0], b[1] - a[1]
    L = dx * dx + dz * dz or 1e-9
    t = max(0, min(1, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / L))
    return math.hypot(p[0] - a[0] - t * dx, p[1] - a[1] - t * dz), t


def cross(a, b, c, d):
    r = (b[0] - a[0], b[1] - a[1])
    s = (d[0] - c[0], d[1] - c[1])
    k = r[0] * s[1] - r[1] * s[0]
    if abs(k) < 1e-9:
        return None
    g = (c[0] - a[0], c[1] - a[1])
    u = (g[0] * s[1] - g[1] * s[0]) / k
    v = (g[0] * r[1] - g[1] * r[0]) / k
    return (a[0] + u * r[0], a[1] + u * r[1]) if 0 < u < 1 and 0 < v < 1 else None


def insert(i, p):
    pts = R[i][1]
    k = min(range(len(pts)), key=lambda k: math.dist(pts[k], p))
    if math.dist(pts[k], p) < 7:
        keep[i].add(pts[k])
        return pts[k]
    j = min(range(len(pts) - 1), key=lambda j: proj(p, pts[j], pts[j + 1])[0])
    pts.insert(j + 1, p)
    keep[i].add(p)
    return p


def nearest(i, p):
    best = (1e9, None)
    for j, (c, q, n) in enumerate(R):
        if j == i:
            continue
        for a, b in zip(q, q[1:]):
            d, _ = proj(p, a, b)
            if d < best[0] - 1e-6:
                best = (d, j)
    return best


for i in range(len(R)):
    for end in (0, -1):
        p = R[i][1][end]
        d, j = nearest(i, p)
        if d < (14 if R[i][2] == "hill" else 6):
            n = insert(j, p)
            R[i][1][end] = n
            keep[i].add(n)
# roads that cross without a common corner
n = 0
for i in range(len(R)):
    for j in range(i):
        for a, b in list(zip(R[i][1], R[i][1][1:])):
            for c, d in list(zip(R[j][1], R[j][1][1:])):
                if {a, b} & {c, d}:
                    continue
                x = cross(a, b, c, d)
                if x:
                    x = tuple(round(v, 1) for v in x)
                    q = insert(j, x)
                    s = insert(i, q)
                    n += 1
                    if s != q:
                        R[i][1][R[i][1].index(s)] = q
                        keep[i].discard(s)
                        keep[i].add(q)
print("crossings joined", n, file=sys.stderr)
# what only this town needs, such as a roundabout: see `edit` in its file
if "edit" in P.C:
    P.C["edit"](R, keep)


def weld(old, new):
    # one corner takes the place of another one, in every road that has it
    for k, (c, q, n) in enumerate(R):
        if old in q:
            q[:] = [new if v == old else v for v in q]
            q[:] = [v for m, v in enumerate(q) if m == 0 or v != q[m - 1]]
            keep[k].discard(old)
            keep[k].add(new)


for turn in range(4):
    done = 0
    for i in range(len(R)):
        for end in (0, -1):
            q = R[i][1]
            if len(q) < 2:
                continue
            p = q[end]
            if any(p in o for j, (c, o, n) in enumerate(R) if j != i):
                continue
            d, j = nearest(i, p)
            if d < 9:
                n = insert(j, p)
                done += 1
                if n != p:
                    weld(p, n)
                keep[i].add(n)
    for i in range(len(R)):
        for j in range(i):
            for a, b in list(zip(R[i][1], R[i][1][1:])):
                for c, d in list(zip(R[j][1], R[j][1][1:])):
                    if {a, b} & {c, d}:
                        continue
                    x = cross(a, b, c, d)
                    if x and a in R[i][1] and c in R[j][1]:
                        x = tuple(round(v, 1) for v in x)
                        u = insert(j, x)
                        v = insert(i, u)
                        done += 1
                        if u != v:
                            weld(v, u)
    print("welded", done, file=sys.stderr)
    if not done:
        break
# a corner that lies on another road without belonging to it
for i in range(len(R)):
    for p in list(R[i][1]):
        if p not in R[i][1]:
            continue
        for j, (c, q, n) in enumerate(R):
            if j == i or len(q) < 2 or p in q:
                continue
            if min(proj(p, a, b)[0] for a, b in zip(q, q[1:])) < 4:
                u = insert(j, p)
                keep[i].add(u)
                if u != p:
                    weld(p, u)
                    break
# every corner that two roads share stays
owners = {}
for i, (c, q, n) in enumerate(R):
    for v in set(q):
        owners.setdefault(v, []).append(i)
for v, o in owners.items():
    if len(o) > 1:
        for i in o:
            keep[i].add(v)


def simple(pts, fixed, tol):
    if len(pts) < 3:
        return pts
    k = next((k for k in range(1, len(pts) - 1) if pts[k] in fixed), None)
    if k is None:
        k = max(range(1, len(pts) - 1), key=lambda k: proj(pts[k], pts[0], pts[-1])[0])
        if proj(pts[k], pts[0], pts[-1])[0] < tol:
            return [pts[0], pts[-1]]
    return simple(pts[: k + 1], fixed, tol)[:-1] + simple(pts[k:], fixed, tol)


LIFE, BIGLIFE = P.C["LIFE"], P.C["BIGLIFE"]
PAVED = P.C.get("PAVED", ())
QUALITY = P.C.get("QUALITY", {})
# The lanes of the hill, by their two ends: all others climb between old houses.
HILL = {
    ((-350, -650), (-352, -600)): ("homes", 0.5),
    ((-440, -520), (-400, -570)): ("quiet", 0.2),
    ((-352, -600), (-160, -580)): ("trade", 0.3),
    ((-352, -600), (-170, -265)): ("homes", 0.5),
}
# how far a small street may leave its drawn line, in metres: houses fill long pieces better
BENDS = P.C.get("BENDS", 2.2)
# who lives along a large road with this name, where its quarter does not say it
LIVES = P.C.get("LIVES", {})
out = []
# the lanes of roads whose name begins with "!!": they come after all others
last = set()
# of those, the ones that were there before under a lower number ("!!="): what hangs on them keeps its place
moved = set()
npieces = 0
laid = set()
for i, (c, pts, name) in enumerate(R):
    if len(pts) < 2:
        continue
    p = simple(pts, keep[i], 1.6 if c else BENDS)
    p = [q for k, q in enumerate(p) if k == 0 or q != p[k - 1]]
    if len(p) < 2:
        continue

    def life(q):
        e, k = P.quarter(q)
        if name == "hill":
            return HILL.get((pts[0], pts[-1]), ("old-homes", 0))[0]
        if name in LIVES:
            return LIVES[name]
        if c == 0:
            return None
        large = BIGLIFE.get(name, BIGLIFE.get(k, "avenue" if c == 2 else "homes"))
        return large if e < P.C.get("OUTSIDE", 1.05) else "open-road"

    e, k = P.quarter(pts[len(pts) // 2])
    small = rnd.choice(LIFE[k])
    qual = {2: rnd.uniform(0.85, 0.95), 1: rnd.uniform(0.3, 0.6), 0: rnd.uniform(0.05, 0.35)}[c]
    if k in PAVED and c == 0:
        qual = 0.75
    qual = QUALITY.get(name, qual)
    if name == "hill" and (pts[0], pts[-1]) in HILL:
        qual = HILL[pts[0], pts[-1]][1]
    if tuple(round(v, 1) for v in p[0]) in P.C.get("QUIET", ()):
        small = "quiet"
    if tuple(round(v, 1) for v in p[0]) in P.C.get("AIRY", ()):
        small = "new-homes"
    late = stays = False
    if name[:1] == "!":
        late, stays = name[:2] == "!!", name[:3] == "!!="
        small, qual = name.lstrip("!=").split()
        qual = float(qual)
        name = ""
    runs = []
    for a, b in zip(p, p[1:]):
        if frozenset((a, b)) in laid:
            runs.append([None, [b]])
            continue
        laid.add(frozenset((a, b)))
        l = life(((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)) or small
        if runs and runs[-1][0] == l:
            runs[-1][1].append(b)
        else:
            runs.append([l, [a, b]])
    for l, q in runs:
        if l is None:
            continue
        # a street never turns back on itself: the corner that it passed by comes first
        for m in range(len(q) - 2):
            one, two, three = q[m : m + 3]
            if math.dist(one, three) + math.dist(three, two) < 1.01 * math.dist(one, two):
                q[m + 1], q[m + 2] = three, two
        npieces += len(q) - 1
        if late:
            last.add(len(out))
            if stays:
                moved.add(len(out))
        extra = ", main = true" if name in P.C.get("MAIN", P.C.get("STRAIGHT", ())) else ""
        extra += ", paving = true" if (k in PAVED and c == 0) else ""
        extra += ", walk = %.1f" % P.C["WALKS"][name] if name in P.C.get("WALKS", ()) else ""
        nm = name if name not in ("", "x") else ""
        out.append(
            '  { quarter = "%s", life = "%s", quality = %.2f%s, points = [%s] },%s'
            % (
                "hill" if name == "hill" else k,
                l,
                qual,
                extra,
                ", ".join("[%.1f, %.1f]" % v for v in q),
                "  # " + nm if nm and nm != "hill" else "",
            )
        )
# a stub that nobody can reach leaves. One that only a late road reaches comes late too
rows = [tomllib.loads("lanes = [\n" + line + "\n]")["lanes"][0]["points"] for line in out]


def reach(rows, reached):
    while True:
        more = {tuple(v) for row in rows if any(tuple(v) in reached for v in row) for v in row} - reached
        if not more:
            return reached
        reached |= more


first = reach([row for k, row in enumerate(rows) if k not in last or k in moved], {tuple(rows[0][0])})
reached = reach(rows, set(first))
is_first = [k not in last and tuple(row[0]) in first for k, row in enumerate(rows)]
out = [line for line, k in zip(out, is_first) if k] + [
    line for line, row, k in zip(out, rows, is_first) if not k and tuple(row[0]) in reached
]
print("pieces", npieces, "lanes", len(out), file=sys.stderr)
print(
    "# The streets of a town, lane by lane. x goes east and z goes south, in metres.\n# docs/how-to/draw-a-town.md says how it was drawn. A lane that starts or ends on another one has a corner there.\nlanes = ["
)
print("\n".join(out))
print("]")
if P.C.get("LAKE"):
    print("\n# The shore of the lake, then the islands in it. The last point of each joins the first one.\nlake = [")
    for shore in P.C["LAKE"]:
        print("  [%s]," % ", ".join("[%.1f, %.1f]" % v for v in P.cat(shore + shore[:1], 8)[:-1]))
    print("]")
# the large power lines follow the best roads from one place of POWER to the next
ways = {}
for line in out:
    row = tomllib.loads("lanes = [\n" + line + "\n]")["lanes"][0]
    for a, b in zip(row["points"], row["points"][1:]):
        a, b = tuple(a), tuple(b)
        ways.setdefault(a, []).append((b, math.dist(a, b) / (0.1 + row["quality"])))
        ways.setdefault(b, []).append((a, math.dist(a, b) / (0.1 + row["quality"])))


def follow(start, end):
    best = {start: (0, None)}
    todo = [(0, start)]
    while todo:
        cost, here = heapq.heappop(todo)
        for there, more in ways[here]:
            if there not in best or cost + more < best[there][0]:
                best[there] = (cost + more, here)
                heapq.heappush(todo, (cost + more, there))
    way = [end]
    while best[way[-1]][1]:
        way.append(best[way[-1]][1])
    return way[::-1]


if P.C.get("POWER"):
    print("\n# The large power lines. The first one starts at the power station, each other one at a line before it.\npower = [")
    for stops in P.C["POWER"]:
        # each stop is the corner that is nearest to it
        stops = [min(ways, key=lambda v: math.dist(v, s)) for s in stops]
        line = stops[:1]
        for a, b in zip(stops, stops[1:]):
            line += follow(a, b)[1:]
        print("  [%s]," % ", ".join("[%.1f, %.1f]" % v for v in line))
    print("]")

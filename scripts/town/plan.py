"""Grows the streets and houses of a town from its main roads. TOWN=large_town python3 plan.py"""

import math, random, os, runpy

# The town is the name of a file beside this one, never a path.
TOWN = os.environ.get("TOWN", "large_town")
if not TOWN.isidentifier():
    raise SystemExit(f"TOWN needs the name of a town file, such as large_town, not {TOWN!r}")
C = runpy.run_path(os.path.join(os.path.dirname(os.path.abspath(__file__)), TOWN + ".py"))


def cat(p, n=14):
    # centripetal-ish Catmull-Rom
    P = [(2 * p[0][0] - p[1][0], 2 * p[0][1] - p[1][1])] + p + [(2 * p[-1][0] - p[-2][0], 2 * p[-1][1] - p[-2][1])]
    L = []
    for a, b, c, d in zip(P, P[1:], P[2:], P[3:]):
        for i in range(n):
            t = i / n
            L.append(
                tuple(
                    0.5
                    * (2 * b[k] + (c[k] - a[k]) * t + (2 * a[k] - 5 * b[k] + 4 * c[k] - d[k]) * t * t + (3 * b[k] - a[k] - 3 * c[k] + d[k]) * t**3)
                    for k in (0, 1)
                )
            )
    return L + [p[-1]]


RIV = [(cat(p, 20), w) for p, w in C["RIVERS"]]
SHORE = cat(C["SHORE"], 16) if C["SHORE"] else []
ART, Q, BIG, HILLS = C["ART"], C["Q"], C["BIG"], C["HILLS"]


def inbig(p, m):
    for c, w, h, a in BIG.values():
        x, z = p[0] - c[0], p[1] - c[1]
        u = x * math.cos(a) + z * math.sin(a)
        v = -x * math.sin(a) + z * math.cos(a)
        if abs(u) < w / 2 + m and abs(v) < h / 2 + m:
            return True
    return False


def seg_d(p, a, b):
    dx, dy = b[0] - a[0], b[1] - a[1]
    L = dx * dx + dy * dy or 1e-9
    t = max(0, min(1, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / L))
    return math.hypot(p[0] - a[0] - t * dx, p[1] - a[1] - t * dy)


class Grid:
    C = 60

    def __init__(s):
        s.g = {}

    def add(s, a, b, tag):
        n = max(1, int(math.dist(a, b) // 25))
        keys = set()
        for i in range(n + 1):
            x = a[0] + (b[0] - a[0]) * i / n
            z = a[1] + (b[1] - a[1]) * i / n
            keys.add((int(x // s.C), int(z // s.C)))
        for k in keys:
            s.g.setdefault(k, []).append((a, b, tag))

    def near(s, p, r=60):
        k = int(math.ceil(r / s.C))
        i, j = int(p[0] // s.C), int(p[1] // s.C)
        for u in range(i - k, i + k + 1):
            for v in range(j - k, j + k + 1):
                yield from s.g.get((u, v), ())

    def dist(s, p, r=60, skip=None):
        best = (1e9, None)
        for a, b, t in s.near(p, r):
            if skip is not None and t == skip:
                continue
            d = seg_d(p, a, b)
            if d < best[0]:
                best = (d, (a, b, t))
        return best


W = Grid()
for p, w in RIV:
    for a, b in zip(p, p[1:]):
        W.add(a, b, w)
for a, b in zip(SHORE, SHORE[1:]):
    W.add(a, b, "sea")


def wet(p, m):
    if SHORE:
        near = min(SHORE, key=lambda q: abs(q[0] - p[0]))
        if p[1] > near[1] - 22:
            return True
    d, s = W.dist(p, 60)
    return s is not None and d < m + (s[2] / 2 if s[2] != "sea" else 20)


def quarter(p):
    best = (9, None)
    for k, q in Q.items():
        e = math.hypot((p[0] - q[1][0]) / q[2][0], (p[1] - q[1][1]) / q[2][1])
        if e < best[0]:
            best = (e, k)
    return best


roads = []
R = Grid()
FIELD = []


def simplify(pts, step):
    out = [pts[0]]
    acc = 0
    for a, b in zip(pts, pts[1:]):
        acc += math.dist(a, b)
        if acc >= step:
            out.append(b)
            acc = 0
    if out[-1] != pts[-1]:
        out.append(pts[-1])
    return out


def add(pts, cls, name=""):
    i = len(roads)
    roads.append((cls, pts, name))
    for a, b in zip(pts, pts[1:]):
        R.add(a, b, i)


for n, (c, p) in ART.items():
    q = p if n in C.get("STRAIGHT", ()) else cat(p, 6)
    add(simplify(q, C.get("STEP", 30)), c, n)
ARTN = len(roads)
rnd = random.Random(C["SEED"])


def field(p, wob):
    # doubled angles of the main roads, rivers and coast close by
    sx = sy = 0
    for g, s in ((R, 1.0), (W, 0.5)):
        for a, b, t in g.near(p, 180):
            if g is R and t >= ARTN:
                continue
            d = seg_d(p, a, b)
            w = s * math.dist(a, b) * math.exp(-d / 45)
            an = 2 * math.atan2(b[1] - a[1], b[0] - a[0])
            sx += w * math.cos(an)
            sy += w * math.sin(an)
    if "SLOPE" in C:
        # on a mountain, some streets stay level and the others climb
        (mx, mz), w = C["SLOPE"]
        an = 2 * (math.atan2(p[1] - mz, p[0] - mx) + math.pi / 2)
        sx += w * math.cos(an)
        sy += w * math.sin(an)
    an = math.atan2(sy, sx) / 2
    f = lambda x, z: math.sin(x / 71 + z / 53) + math.sin(x / 37 - z / 83 + 2) + math.sin(z / 41 + 1)
    return an + wob * 0.55 * f(*p)


def hill(p):
    return any(math.dist(p, m) < r + 15 for m, r in HILLS)


B0 = C["BOUNDS"]


def grow(start, turn, own, q, maxlen):
    wob = q[5]
    pts = [start]
    p = start
    L = 0
    h = turn
    step = 9
    ref = None
    while L < maxlen:
        an = field(p, wob)
        c = min(
            (an + k * math.pi / 2 for k in range(-4, 5)),
            key=lambda a: abs((a - h + math.pi) % (2 * math.pi) - math.pi),
        )
        d = (c - h + math.pi) % (2 * math.pi) - math.pi
        h += max(-0.28, min(0.28, d))
        n = (p[0] + step * math.cos(h), p[1] + step * math.sin(h))
        if not (B0[0] < n[0] < B0[1] and B0[2] < n[1] < B0[3]) or wet(n, 15) or inbig(n, 9) or hill(n):
            break
        e, k = quarter(n)
        if e > 1.12:
            break
        L += step
        if L > step * 2:
            dd, s = R.dist(n, 60, own)
            if dd < 16:
                a, b, t = s
                dx, dy = b[0] - a[0], b[1] - a[1]
                l = dx * dx + dy * dy or 1e-9
                u = max(0, min(1, ((n[0] - a[0]) * dx + (n[1] - a[1]) * dy) / l))
                j = (a[0] + u * dx, a[1] + u * dy)
                pts.append(j)
                return pts, L, True
        pts.append(n)
        p = n
    return pts, L, False


def clear(pts, own, gap):
    # no street runs beside another one closer than the gap
    bad = 0
    for p in pts[2:-2]:
        d, s = R.dist(p, 60, own)
        if d < gap:
            bad += 1
    return bad <= max(1, len(pts) // 8)


def fill():
    i = 0
    order = list(range(len(roads)))
    while i < len(order):
        idx = order[i]
        i += 1
        cls, pts, _ = roads[idx]
        acc = rnd.uniform(10, 40)
        for a, b in zip(pts, pts[1:]):
            l = math.dist(a, b)
            while acc < l:
                t = acc / l
                p = (a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]))
                e, k = quarter(p)
                q = Q[k]
                gap = q[3] if cls > 0 or roads[idx][2] == "x" else q[4]
                acc += gap * rnd.uniform(1 - q[5] * 0.8, 1 + q[5] * 0.8)
                if e > 1.0 or len(roads) > C.get("MOST", 520):
                    continue
                h = math.atan2(b[1] - a[1], b[0] - a[0])
                for side in (1, -1):
                    if rnd.random() < q[5] * 0.35:
                        continue
                    # no two junctions close to each other on one road
                    n, L, met = grow(p, h + side * math.pi / 2, idx, q, rnd.uniform(130, 300))
                    if L < 34 or (not met and L < 48):
                        continue
                    if not clear(n, idx, min(q[3], q[4]) * 0.62):
                        continue
                    add(simplify(n, 24 if q[5] > 0.15 else 40), 0, "x" if cls == 1 else "")
                    order.append(len(roads) - 1)
            acc -= l


for _ in range(C.get("FILLS", 1)):
    fill()
for p in C["FIXED"]:
    add(p, 0, "hill")
# buildings
houses = []
H = Grid()
KIND = dict(
    dense=((7, 11), (6, 9), 2, (158, 126, 96)),
    villa=((10, 14), (9, 12), 5, (172, 140, 108)),
    tall=((10, 16), (10, 14), 2, (140, 116, 100)),
    office=((24, 44), (14, 20), 16, (176, 168, 158)),
    big=((26, 50), (18, 26), 14, (150, 150, 156)),
    campus=((26, 42), (12, 16), 22, (180, 150, 110)),
    loose=((8, 12), (7, 10), 9, (158, 126, 96)),
    farm=((7, 10), (6, 8), 34, (158, 126, 96)),
    none=((8, 10), (7, 8), 70, (158, 126, 96)),
)

if "WALLS" in C:
    KIND = {k: v[:3] + (C["WALLS"].get(k, C["WALLS"][""]),) for k, v in KIND.items()}


def corners(c, h, w, d):
    u = (math.cos(h), math.sin(h))
    v = (-u[1], u[0])
    return [(c[0] + x * w / 2 * u[0] + y * d / 2 * v[0], c[1] + x * w / 2 * u[1] + y * d / 2 * v[1]) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))]


def place(p, h, w, dp, col, lim=None):
    cs = corners(p, h, w, dp)
    if any(wet(c, 8) or inbig(c, 2) for c in cs):
        return False
    for c in cs + [p]:
        d, s = R.dist(c, 60)
        if s is not None and d < (9 if roads[s[2]][0] == 2 else 6.5 if roads[s[2]][0] == 1 else 4.6):
            return False
    r = math.hypot(w, dp) / 2
    for k in H.near(p, 60):
        q = k[2]
        if math.dist(q[0], p) < (r + q[1]) * 0.8:
            return False
    houses.append((cs, col))
    H.add(p, p, (p, r))
    return True


for idx, (cls, pts, nm) in sorted(enumerate(roads), key=lambda e: -e[1][0]):
    back = {2: 10, 1: 7.5, 0: 5.6}[cls]
    for side in (1, -1):
        acc = 6
        for a, b in zip(pts, pts[1:]):
            l = math.dist(a, b)
            h = math.atan2(b[1] - a[1], b[0] - a[0])
            while acc < l:
                t = acc / l
                p = (a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]))
                e, k = quarter(p)
                kind = Q[k][6] if e < 1.1 else ("loose" if cls else "none")
                if nm == "hill":
                    kind = "dense"
                if e > 1.35 and nm != "hill":
                    kind = "none" if e > 1.8 else "farm"
                ws, ds, gap, col = KIND[kind]
                if kind in ("office", "big", "campus") and rnd.random() < 0.45:
                    ws, ds, gap, col = KIND["dense"]
                w, dp = rnd.uniform(*ws), rnd.uniform(*ds)
                o = (back + dp / 2 + rnd.uniform(0, 2)) * side
                c = (p[0] - math.sin(h) * o, p[1] + math.cos(h) * o)
                acc += w + gap * rnd.uniform(0.5, 1.5) if place(c, h, w, dp, col) else 5
            acc -= l
if __name__ == "__main__":
    L = [sum(math.dist(a, b) for a, b in zip(p, p[1:])) for c, p, n in roads]
    print(
        "streets",
        len(roads),
        "pieces",
        sum(len(p) - 1 for c, p, n in roads),
        "km main %.1f second %.1f lanes %.1f" % tuple(sum(l for l, r in zip(L, roads) if r[0] == k) / 1000 for k in (2, 1, 0)),
        "houses",
        len(houses),
    )
    # what the game reads: class (2 good main road, 1 second road, 0 lane), quarter, points
    json = __import__("json")
    out = [
        dict(
            cls=c,
            name=n,
            quarter=quarter(p[len(p) // 2])[1],
            points=[[round(x, 1), round(z, 1)] for x, z in p],
        )
        for c, p, n in roads
    ]
    open(TOWN + ".json", "w").write(json.dumps(out))
